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
            checks.get() < revoke_at
        };
        use talos_computer_helper::{
            WindowRef,
            atspi::{ObservationRef, ObservedElement, SetValueReceipt},
        };
        use uuid::Uuid;
        let observation = ObservationRef {
            window: WindowRef {
                session: Uuid::from_u128(1),
                window: Uuid::from_u128(2),
            },
            observation: Uuid::from_u128(3),
        };
        let expires = tokio::time::Instant::now() + Duration::from_secs(2);
        let bound = ObservedElement::bind(
            &conn,
            observation,
            owner.into(),
            window.into(),
            element.into(),
            expires,
        )
        .await;
        let receipt = if let Some(bound) = bound {
            let mut requested = bound.reference();
            let mut deadline = expires;
            match std::env::var("FIXTURE_MISMATCH").as_deref() {
                Ok("session") => requested.observation.window.session = Uuid::nil(),
                Ok("window") => requested.observation.window.window = Uuid::nil(),
                Ok("observation") => requested.observation.observation = Uuid::nil(),
                Ok("element") => requested.element = Uuid::nil(),
                Ok("deadline") => deadline = tokio::time::Instant::now(),
                Ok(_) => return Err(zbus::Error::Failure("unknown fixture case".into())),
                Err(_) => {}
            }
            bound.replace(requested, value, deadline, authorized).await
        } else {
            SetValueReceipt::Refused
        };
        println!("{receipt:?}");
        Ok::<_, zbus::Error>(receipt == talos_computer_helper::atspi::SetValueReceipt::Accepted)
    })
    .await??;
    result.then_some(()).ok_or("write refused".into())
}
