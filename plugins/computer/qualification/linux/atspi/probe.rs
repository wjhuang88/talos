#[cfg(target_os = "linux")]
use std::{error::Error, time::Duration};
#[cfg(target_os = "linux")]
use zbus::{Connection, Proxy, connection::Builder, names::UniqueName, zvariant::ObjectPath};

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("Linux AT-SPI qualification requires Linux");
    std::process::exit(1);
}

#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn Error>> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(qualify())
}

#[cfg(target_os = "linux")]
async fn qualify() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [destination, window, path, value] = args.as_slice() else {
        return Err("expected fixture owner, window, element, value".into());
    };
    let owner = UniqueName::try_from(destination.as_str())?;
    let window = ObjectPath::try_from(window.as_str())?;
    let element = ObjectPath::try_from(path.as_str())?;
    let result = tokio::time::timeout(Duration::from_secs(3), async {
        let session = Connection::session().await?;
        let bus = Proxy::new(&session, "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus").await?;
        let address: String = bus.call("GetAddress", &()).await?;
        let conn = Builder::address(address.as_str())?.build().await?;
        let revoke_at = std::env::var("FIXTURE_REVOKE_AT")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(usize::MAX);
        let checks = std::cell::Cell::new(0);
        let authorized = || {
            checks.set(checks.get() + 1);
            if checks.get() == 2 && std::env::var_os("FIXTURE_PAUSE_BEFORE_WRITE").is_some() {
                use std::io::{BufRead, Write};
                println!("parent-checked");
                if std::io::stdout().flush().is_err() {
                    return false;
                }
                return matches!(std::io::stdin().lock().lines().next(), Some(Ok(line)) if line == "resume");
            }
            checks.get() < revoke_at
        };
        let receipt = talos_computer_helper::atspi::set_value(
            &conn,
            owner,
            &window,
            &element,
            value,
            tokio::time::Instant::now() + Duration::from_secs(2),
            authorized,
        )
        .await;
        println!("{receipt:?}");
        Ok::<_, zbus::Error>(receipt == talos_computer_helper::atspi::SetValueReceipt::Accepted)
    })
    .await??;
    result.then_some(()).ok_or("write refused".into())
}
