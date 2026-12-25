//! Exact Linux Computer releases for this host. No latest lookup, alternate origin,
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

const MUSL: &str = "https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-computer-v0.1.0-linux-musl/";

/// One reviewed release attachment. Only the compiled host selects it.
#[derive(Clone, Copy)]
pub(crate) struct Release {
    pub(super) base: &'static str,
    pub(super) asset: &'static str,
    pub(super) size: usize,
    /// Whole-file digest displayed to the operator and checked during selection.
    pub(crate) sha256: &'static str,
}

/// Return the release for this binary, independent of the desktop or profile.
pub(crate) fn current() -> Option<Release> {
    for_target(talos_plugin::archive::computer_target()?)
}

fn for_target(target: &str) -> Option<Release> {
    Some(match target {
        "x86_64-unknown-linux-musl" => Release {
            base: MUSL,
            asset: "talos-computer-0.1.0-x86_64-unknown-linux-musl.tbnd",
            size: 1_437_663,
            sha256: "e4d28c5166ae1f2d69b3524f372c0b010b2e53fe54726f654a4d8ca56fe59a10",
        },
        "aarch64-unknown-linux-musl" => Release {
            base: MUSL,
            asset: "talos-computer-0.1.0-aarch64-unknown-linux-musl.tbnd",
            size: 1_426_755,
            sha256: "df370273d25a224475efe922c54a0c6be764c829284e871ee2a38a5d4f01a943",
        },
        // Keep the historical x64 GNU attachment on its original tag.
        "x86_64-unknown-linux-gnu" => Release {
            base: "https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-computer-v0.1.0/",
            asset: "talos-computer-0.1.0-x86_64-unknown-linux-gnu.tbnd",
            size: 1_423_576,
            sha256: "398a8cf50d447df3942d0489f644a71a9d92b066f18bcfc9ddc8b2472b7fb687",
        },
        _ => return None,
    })
}

impl Release {
    /// Display the exact URL and byte count before requesting consent.
    pub(crate) fn source(self) -> String {
        format!("{}{}\n{} bytes", self.base, self.asset, self.size)
    }

    // The caller first checks the private Computer directory with Reconciliation.
    // A broken link or an invalid copy must never trigger a new download.
    pub(super) fn cached(self, root: &Path) -> Result<Option<PathBuf>> {
        let path = root.join(self.asset);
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
                && meta.len() == self.size as u64,
            "invalid Computer cache file"
        );
        read_computer_package(&path, self.sha256, || false)?;
        Ok(Some(path))
    }

    /// Check the private cached copy offline, including the native package.
    pub(crate) async fn lookup(self, root: PathBuf) -> Result<Option<PathBuf>> {
        tokio::task::spawn_blocking(move || self.cached(&root)).await?
    }

    /// Download one confirmed attachment without replacing an existing file.
    pub(crate) async fn acquire(self, root: &Path, stop: CancellationToken) -> Result<PathBuf> {
        self.download(root, Client::default(), stop).await
    }

    pub(super) async fn download(
        self,
        root: &Path,
        client: Client,
        stop: CancellationToken,
    ) -> Result<PathBuf> {
        let path = root.join(self.asset);
        ensure!(
            path.symlink_metadata()
                .is_err_and(|e| e.kind() == ErrorKind::NotFound),
            "Computer cache entry changed"
        );
        let bytes = tokio::select! {
            biased;
            _ = stop.cancelled() => anyhow::bail!("cancelled"),
            data = tokio::time::timeout(Duration::from_secs(35), client.computer_asset(self)) =>
                data.context("Computer download expired")??,
        };
        let dir = root.to_owned();
        let cancel = stop.clone().drop_guard();
        let result = tokio::task::spawn_blocking(move || {
            let mut tmp = tempfile::Builder::new().suffix(".tbnd").tempfile_in(&dir)?;
            tmp.write_all(&bytes)?;
            tmp.as_file().sync_all()?;
            read_computer_package(tmp.path(), self.sha256, || stop.is_cancelled())?;
            ensure!(!stop.is_cancelled(), "cancelled");
            tmp.persist_noclobber(&path)?;
            File::open(dir)?.sync_all()?;
            Ok(path)
        })
        .await?;
        cancel.disarm();
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_exact_linux_targets_select_their_reviewed_release() {
        for (target, tag_suffix, size, sha256) in [
            (
                "x86_64-unknown-linux-musl",
                "-linux-musl",
                1_437_663,
                "e4d28c5166ae1f2d69b3524f372c0b010b2e53fe54726f654a4d8ca56fe59a10",
            ),
            (
                "aarch64-unknown-linux-musl",
                "-linux-musl",
                1_426_755,
                "df370273d25a224475efe922c54a0c6be764c829284e871ee2a38a5d4f01a943",
            ),
            (
                "x86_64-unknown-linux-gnu",
                "",
                1_423_576,
                "398a8cf50d447df3942d0489f644a71a9d92b066f18bcfc9ddc8b2472b7fb687",
            ),
        ] {
            let release = for_target(target).expect("reviewed release");
            assert_eq!(
                release.source(),
                format!(
                    "https://github.com/wjhuang88/talos-plugins/releases/download/bundle-talos-computer-v0.1.0{tag_suffix}/talos-computer-0.1.0-{target}.tbnd\n{size} bytes"
                )
            );
            assert_eq!(release.sha256, sha256);
        }
        for target in [
            "aarch64-unknown-linux-gnu",
            "x86_64-unknown-linux",
            "arm-unknown-linux-musleabi",
            "x86_64-apple-darwin",
            "aarch64-apple-darwin",
            "x86_64-pc-windows-msvc",
        ] {
            assert!(for_target(target).is_none(), "{target}");
        }
    }
}
