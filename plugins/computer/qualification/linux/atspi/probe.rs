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
    let conn = tokio::time::timeout(Duration::from_secs(3), fixture_connection()).await??;
    if let [mode, owner] = args.as_slice()
        && mode == "--registry"
    {
        return registry_replay(conn, UniqueName::try_from(owner.as_str())?.into()).await;
    }
    let [destination, window, path, value] = args.as_slice() else {
        return Err("expected fixture owner, window, element, value".into());
    };
    let owner = UniqueName::try_from(destination.as_str())?;
    let window = ObjectPath::try_from(window.as_str())?;
    let element = ObjectPath::try_from(path.as_str())?;
    let result = tokio::time::timeout(Duration::from_secs(3), async {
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
            || true,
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

#[cfg(target_os = "linux")]
async fn fixture_connection() -> zbus::Result<Connection> {
    let session = Connection::session().await?;
    let bus = Proxy::new(&session, "org.a11y.Bus", "/org/a11y/bus", "org.a11y.Bus").await?;
    let address: String = bus.call("GetAddress", &()).await?;
    let conn = Builder::address(address.as_str())?.build().await?;
    Ok(conn)
}

#[cfg(target_os = "linux")]
async fn registry_replay(
    conn: Connection,
    owner: zbus::names::OwnedUniqueName,
) -> Result<(), Box<dyn Error>> {
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(2);
    use talos_computer_helper::atspi::inventory::WindowInventory;
    let session = uuid::Uuid::from_u128(1);
    let probe_owner = conn.unique_name().ok_or("missing probe identity")?.clone();
    assert_ne!(probe_owner, owner);
    let mut probe_only = WindowInventory::new(conn.clone(), session, probe_owner);
    let unrelated = probe_only
        .refresh(deadline, || true)
        .await
        .ok_or("probe inventory")?;
    assert!(
        unrelated.is_empty(),
        "another qualified owner exposed GTK windows"
    );
    let mut inventory = WindowInventory::new(conn, session, owner);
    let first = inventory.refresh(deadline, || true).await.ok_or("first")?;
    assert_eq!(first.len(), 3);
    let mut old = None;
    let mut empty_count = 0;
    for window in &first {
        let snapshot = inventory
            .observe_editable(*window, deadline, || true)
            .await
            .ok_or("observe")?;
        assert!(snapshot.observation.window == *window);
        let receipt = snapshot.domain_receipt();
        assert_eq!(
            receipt["semantic_observed"]["observation"]["window"],
            serde_json::to_value(window)?
        );
        assert_eq!(
            receipt["semantic_observed"]["elements"]
                .as_array()
                .ok_or("missing semantic elements")?
                .len(),
            snapshot.elements.len()
        );
        if snapshot.elements.is_empty() {
            empty_count += 1;
            let next = inventory
                .observe_editable(*window, deadline, || true)
                .await
                .ok_or("repeat empty observation")?;
            assert!(next.elements.is_empty() && next.observation.window == *window);
            assert!(next.observation.observation != snapshot.observation.observation);
        } else {
            assert_eq!(snapshot.elements.len(), 1);
            old = Some(snapshot.elements[0]);
        }
    }
    assert_eq!(empty_count, 1);
    let second = inventory.refresh(deadline, || true).await.ok_or("second")?;
    assert_eq!(second.len(), 3);
    assert!(first.iter().all(|w| !inventory.contains(*w)));
    assert!(second.iter().all(|w| inventory.contains(*w)));
    use talos_computer_helper::atspi::SetValueReceipt::{Accepted, Refused};
    assert_eq!(
        inventory
            .replace(
                old.ok_or("missing editable control")?,
                "stale",
                deadline,
                || true
            )
            .await,
        Refused
    );
    let mut writes = 0;
    for window in &second {
        let refs = inventory
            .observe_editable(*window, deadline, || true)
            .await
            .ok_or("observe refreshed")?;
        assert!(refs.observation.window == *window);
        if refs.elements.is_empty() {
            continue;
        }
        assert_eq!(refs.elements.len(), 1);
        let target = refs.elements[0];
        assert!(target.observation == refs.observation);
        assert!(inventory.contains_editable(target));
        let mut stale = target;
        stale.observation.observation = uuid::Uuid::nil();
        assert!(!inventory.contains_editable(stale));
        assert_eq!(
            inventory.replace(stale, "stale", deadline, || true).await,
            Refused
        );
        assert!(inventory.contains_editable(target));
        assert_eq!(
            inventory
                .replace(
                    refs.elements[0],
                    &format!("registry-{writes}"),
                    deadline,
                    || { true }
                )
                .await,
            Accepted
        );
        assert_eq!(
            inventory
                .replace(refs.elements[0], "replayed", deadline, || true)
                .await,
            Refused
        );
        assert!(!inventory.contains_editable(target));
        writes += 1;
    }
    assert_eq!(writes, 2);
    let remaining = std::cell::Cell::new(3_usize);
    let revoke_during_scan = || {
        let allowed = remaining.get();
        remaining.set(allowed.saturating_sub(1));
        allowed > 0
    };
    assert!(
        inventory
            .refresh(deadline, revoke_during_scan)
            .await
            .is_none()
    );
    assert_eq!(remaining.get(), 0);
    assert!(inventory.refresh(deadline, || false).await.is_none());
    assert!(second.iter().all(|w| !inventory.contains(*w)));
    println!(
        "Two editable windows and a distinct empty snapshot, old tokens discarded, denied refresh invalidated all tokens."
    );
    Ok(())
}
