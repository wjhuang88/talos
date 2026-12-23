//! The single qualified Linux release. No latest lookup, alternate origin,
//! publisher inference, automatic update or authorization to execute.
use super::transport::Client;
use anyhow::{Context, Result, ensure};
use std::{
    fs::File,
    io::{ErrorKind, Write},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    time::Duration,
};
use talos_plugin::archive::read_computer_package;
use tokio_util::sync::CancellationToken;

pub(super) const BASE: &str =
    "https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-computer-v0.1.0/";
pub(super) const ASSET: &str = "talos-computer-0.1.0-x86_64-unknown-linux-gnu.tbnd";
pub(crate) const SHA256: &str = "398a8cf50d447df3942d0489f644a71a9d92b066f18bcfc9ddc8b2472b7fb687";
pub(super) const SIZE: usize = 1_423_576;

pub(crate) fn source() -> String {
    format!("{BASE}{ASSET}\n{SIZE} bytes")
}

// The caller first checks the private Computer directory with Reconciliation.
// A broken link or an invalid copy must never trigger a new download.
pub(super) fn cached(root: &Path) -> Result<Option<PathBuf>> {
    let path = root.join(ASSET);
    let meta = match path.symlink_metadata() {
        Ok(m) => m,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    ensure!(
        meta.is_file()
            && meta.nlink() == 1
            && meta.mode() & 0o077 == 0
            && meta.uid() == root.metadata()?.uid()
            && meta.len() == SIZE as u64,
        "invalid Computer cache file"
    );
    read_computer_package(&path, SHA256, || false)?;
    Ok(Some(path))
}

pub(crate) async fn lookup(root: PathBuf) -> Result<Option<PathBuf>> {
    tokio::task::spawn_blocking(move || cached(&root)).await?
}

pub(crate) async fn acquire(root: &Path, stop: CancellationToken) -> Result<PathBuf> {
    download(root, Client::default(), stop).await
}

pub(super) async fn download(
    root: &Path,
    client: Client,
    stop: CancellationToken,
) -> Result<PathBuf> {
    let path = root.join(ASSET);
    ensure!(
        path.symlink_metadata()
            .is_err_and(|e| e.kind() == ErrorKind::NotFound),
        "Computer cache entry changed"
    );
    let bytes = tokio::select! {
        biased;
        _ = stop.cancelled() => anyhow::bail!("cancelled"),
        data = tokio::time::timeout(Duration::from_secs(35), client.computer_asset()) =>
            data.context("Computer download expired")??,
    };
    let dir = root.to_owned();
    let cancel = stop.clone().drop_guard();
    let result = tokio::task::spawn_blocking(move || {
        let mut tmp = tempfile::Builder::new().suffix(".tbnd").tempfile_in(&dir)?;
        tmp.write_all(&bytes)?;
        tmp.as_file().sync_all()?;
        read_computer_package(tmp.path(), SHA256, || stop.is_cancelled())?;
        ensure!(!stop.is_cancelled(), "cancelled");
        tmp.persist_noclobber(&path)?;
        File::open(dir)?.sync_all()?;
        Ok(path)
    })
    .await?;
    cancel.disarm();
    result
}
