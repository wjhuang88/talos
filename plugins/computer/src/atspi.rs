//! Passive queries on a caller-supplied Linux accessibility connection.
use std::collections::HashSet;
use tokio::time::{Instant, timeout_at};
use zbus::{
    Connection, Proxy,
    names::UniqueName,
    proxy::CacheProperties,
    zvariant::{ObjectPath, OwnedObjectPath},
};

const MAX_TEXT_BYTES: usize = 16 * 1024;

/// Check whether an observed element currently descends from a window on the same
/// unique bus owner. Callers supply trusted inventory coordinates on the original
/// connection. This query alone does not authorize an operation.
pub async fn is_descendant(
    connection: &Connection,
    owner: UniqueName<'_>,
    window: &ObjectPath<'_>,
    element: &ObjectPath<'_>,
    deadline: Instant,
) -> bool {
    timeout_at(deadline, async {
        let mut current = OwnedObjectPath::from(element.clone());
        let mut seen = HashSet::new();
        for _ in 0..64 {
            if Instant::now() >= deadline || !seen.insert(current.clone()) {
                break;
            }
            let proxy: Proxy = zbus::proxy::Builder::new(connection)
                .destination(owner.clone())?
                .path(current.as_ref())?
                .interface("org.a11y.atspi.Accessible")?
                .cache_properties(CacheProperties::No)
                .build()
                .await?;
            let (parent_owner, parent): (String, OwnedObjectPath) =
                proxy.get_property("Parent").await?;
            if parent_owner != owner.as_str() || seen.contains(&parent) {
                break;
            }
            if parent.as_str() == window.as_str() {
                return Ok::<_, zbus::Error>(Instant::now() < deadline);
            }
            current = parent;
        }
        Ok(false)
    })
    .await
    .is_ok_and(|result| matches!(result, Ok(true)))
}

/// Receipt for one authorized text replacement attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetValueReceipt {
    /// No mutation request was issued.
    Refused,
    /// The application replied that it accepted the replacement.
    Accepted,
    /// The application returned false.
    Declined,
    /// Delivery may have occurred. The caller must not replay the request.
    Indeterminate,
}

/// Attempt a single replacement using coordinates resolved by trusted inventory.
/// The caller must bind the original connection, session, observation, window
/// and element, and supply a live authorization check for this operation.
/// A positive reply establishes application acceptance only.
pub async fn set_value(
    connection: &Connection,
    owner: UniqueName<'_>,
    window: &ObjectPath<'_>,
    element: &ObjectPath<'_>,
    value: &str,
    deadline: Instant,
    authorized: impl Fn() -> bool,
) -> SetValueReceipt {
    if value.len() > MAX_TEXT_BYTES
        || !authorized()
        || !is_descendant(connection, owner.clone(), window, element, deadline).await
    {
        return SetValueReceipt::Refused;
    }
    let prepare = async {
        let proxy: Proxy = zbus::proxy::Builder::new(connection)
            .destination(owner)?
            .path(element.clone())?
            .interface("org.a11y.atspi.EditableText")?
            .cache_properties(CacheProperties::No)
            .build()
            .await?;
        Ok::<_, zbus::Error>(proxy)
    };
    let Ok(Ok(proxy)) = timeout_at(deadline, prepare).await else {
        return SetValueReceipt::Refused;
    };
    if Instant::now() >= deadline || !authorized() {
        return SetValueReceipt::Refused;
    }
    let body = (value,);
    let call = proxy.call::<_, _, bool>("SetTextContents", &body);
    let reply = timeout_at(deadline, call).await;
    if Instant::now() >= deadline || !authorized() {
        return SetValueReceipt::Indeterminate;
    }
    match reply {
        Ok(Ok(true)) => SetValueReceipt::Accepted,
        Ok(Ok(false)) => SetValueReceipt::Declined,
        _ => SetValueReceipt::Indeterminate,
    }
}
