//! Enumeration rooted at the accessibility registry on a trusted bus.
use super::*;
use zbus::names::OwnedUniqueName;

const ROOT: &str = "/org/a11y/atspi/accessible/root";
const ACCESSIBLE: &str = "org.a11y.atspi.Accessible";

/// Private native coordinates for a top-level accessibility object.
pub(super) struct NativeWindow {
    pub(super) owner: OwnedUniqueName,
    pub(super) path: OwnedObjectPath,
}

async fn child_count(proxy: &Proxy<'_>, remaining: usize) -> zbus::Result<usize> {
    let count: i32 = proxy.get_property("ChildCount").await?;
    usize::try_from(count)
        .ok()
        .filter(|n| *n <= remaining)
        .ok_or_else(|| zbus::Error::Failure("inventory exceeds limit".into()))
}

async fn accessible<'a>(
    connection: &'a Connection,
    owner: &'a str,
    path: &'a str,
) -> zbus::Result<Proxy<'a>> {
    zbus::proxy::Builder::new(connection)
        .destination(owner)?
        .path(path)?
        .interface(ACCESSIBLE)?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

async fn discover(
    connection: &Connection,
    qualified_owner: &OwnedUniqueName,
    authorized: &impl Fn() -> bool,
) -> zbus::Result<Vec<NativeWindow>> {
    let check = || {
        authorized()
            .then_some(())
            .ok_or_else(|| zbus::Error::Failure("inventory authorization expired".into()))
    };
    let registry = accessible(connection, "org.a11y.atspi.Registry", ROOT).await?;
    let mut windows = Vec::new();
    let mut remaining = 165;
    check()?;
    for index in 0..child_count(&registry, 165).await? {
        check()?;
        let (owner, root): (OwnedUniqueName, OwnedObjectPath) =
            registry.call("GetChildAtIndex", &(index as i32,)).await?;
        if &owner != qualified_owner {
            continue;
        }
        let app = accessible(connection, owner.as_str(), root.as_str()).await?;
        check()?;
        let count = child_count(&app, remaining).await?;
        remaining -= count;
        for child in 0..count {
            check()?;
            let (dest, path): (OwnedUniqueName, OwnedObjectPath) =
                app.call("GetChildAtIndex", &(child as i32,)).await?;
            if dest != owner {
                continue;
            }
            let window = accessible(connection, owner.as_str(), path.as_str()).await?;
            check()?;
            let (parent_owner, parent_path): (String, OwnedObjectPath) =
                window.get_property("Parent").await?;
            check()?;
            let role: String = window.call("GetRoleName", &()).await?;
            if parent_owner == owner.as_str() && parent_path == root && role == "window" {
                windows.push(NativeWindow {
                    owner: owner.clone(),
                    path,
                });
            }
        }
    }
    Ok(windows)
}

/// A semantic snapshot, including its identity when no editable controls are present.
pub struct EditableObservation {
    /// Identity of the inventoried window and this observation.
    pub observation: ObservationRef,
    /// Editable descendants bound to this observation.
    pub elements: Vec<ElementRef>,
}

impl EditableObservation {
    /// Encode the host's semantic observation receipt without exposing native locators.
    pub fn domain_receipt(&self) -> serde_json::Value {
        serde_json::json!({"semantic_observed": {
            "observation": self.observation,
            "elements": self.elements.iter().map(|reference| reference.element).collect::<Vec<_>>(),
        }})
    }
}

/// A session inventory bound to one authorized accessibility connection.
pub struct WindowInventory {
    connection: Connection,
    qualified_owner: OwnedUniqueName,
    session: uuid::Uuid,
    windows: std::collections::HashMap<uuid::Uuid, NativeWindow>,
    elements: std::collections::HashMap<uuid::Uuid, ObservedElement>,
    expires: Instant,
}

impl WindowInventory {
    /// Construct an empty inventory without querying the desktop.
    /// The trusted caller must independently qualify this application instance on
    /// this connection for stable element identity across reparenting and destruction.
    pub fn new(
        connection: Connection,
        session: uuid::Uuid,
        qualified_owner: OwnedUniqueName,
    ) -> Self {
        Self {
            connection,
            qualified_owner,
            session,
            windows: Default::default(),
            elements: Default::default(),
            expires: Instant::now(),
        }
    }

    /// Invalidate prior references, discover top-level windows and issue fresh tokens.
    pub async fn refresh(
        &mut self,
        deadline: Instant,
        authorized: impl Fn() -> bool,
    ) -> Option<Vec<crate::WindowRef>> {
        self.windows.clear();
        self.elements.clear();
        if !authorized() || Instant::now() >= deadline {
            return None;
        }
        let windows = timeout_at(
            deadline,
            discover(&self.connection, &self.qualified_owner, &authorized),
        )
        .await
        .ok()?
        .ok()?;
        let mut unique = HashSet::new();
        let mut next = std::collections::HashMap::new();
        let mut refs = Vec::new();
        for w in windows {
            if !unique.insert((w.owner.clone(), w.path.clone())) {
                return None;
            }
            let token = super::new_token()?;
            if next.insert(token, w).is_some() {
                return None;
            }
            refs.push(crate::WindowRef {
                session: self.session,
                window: token,
            });
        }
        if !authorized() || Instant::now() >= deadline {
            return None;
        }
        self.expires = deadline;
        self.windows = next;
        Some(refs)
    }

    /// Check that this inventory still holds the window reference.
    pub fn contains(&self, window: crate::WindowRef) -> bool {
        window.session == self.session
            && Instant::now() < self.expires
            && self.windows.contains_key(&window.window)
    }

    /// Discover editable descendants of an inventoried window. A new observation
    /// invalidates previously issued control references.
    pub async fn observe_editable(
        &mut self,
        window: crate::WindowRef,
        deadline: Instant,
        authorized: impl Fn() -> bool,
    ) -> Option<EditableObservation> {
        self.elements.clear();
        if !self.contains(window) || !authorized() {
            return None;
        }
        let deadline = deadline.min(self.expires);
        let native = self.windows.get(&window.window)?;
        let observation = ObservationRef {
            window,
            observation: super::new_token()?,
        };
        let scan = async {
            let mut stack = vec![native.path.clone()];
            let mut visited = HashSet::new();
            let mut bindings = std::collections::HashMap::new();
            let mut refs = Vec::new();
            let mut remaining = 256;
            while let Some(path) = stack.pop() {
                if !authorized() || Instant::now() >= deadline || !visited.insert(path.clone()) {
                    return None;
                }
                let proxy = accessible(&self.connection, native.owner.as_str(), path.as_str())
                    .await
                    .ok()?;
                let interfaces: Vec<String> = proxy.call("GetInterfaces", &()).await.ok()?;
                if path != native.path
                    && interfaces
                        .iter()
                        .any(|i| i == "org.a11y.atspi.EditableText")
                {
                    if !authorized() {
                        return None;
                    }
                    let bound = ObservedElement::bind(
                        &self.connection,
                        observation,
                        native.owner.clone(),
                        native.path.clone(),
                        path.clone(),
                        deadline,
                        &authorized,
                    )
                    .await?;
                    let reference = bound.reference();
                    if bindings.insert(reference.element, bound).is_some() {
                        return None;
                    }
                    refs.push(reference);
                }
                if !authorized() {
                    return None;
                }
                let count = child_count(&proxy, remaining).await.ok()?;
                remaining -= count;
                for index in 0..count {
                    if !authorized() {
                        return None;
                    }
                    let (owner, child): (OwnedUniqueName, OwnedObjectPath) =
                        proxy.call("GetChildAtIndex", &(index as i32,)).await.ok()?;
                    if owner != native.owner {
                        return None;
                    }
                    stack.push(child);
                }
            }
            Some((refs, bindings))
        };
        let (refs, bindings) = timeout_at(deadline, scan).await.ok()??;
        if !authorized() || Instant::now() >= deadline {
            return None;
        }
        self.elements = bindings;
        Some(EditableObservation {
            observation,
            elements: refs,
        })
    }

    /// Check a previously observed editable target without contacting the desktop.
    /// Dispatch still revalidates ancestry and authorization against the original bus.
    pub fn contains_editable(&self, target: ElementRef) -> bool {
        self.contains(target.observation.window)
            && self
                .elements
                .get(&target.element)
                .is_some_and(|bound| bound.reference() == target && Instant::now() < bound.expires)
    }

    /// Consume one control reference and use the original bus under live authorization.
    pub async fn replace(
        &mut self,
        target: ElementRef,
        value: &str,
        deadline: Instant,
        authorized: impl Fn() -> bool,
    ) -> SetValueReceipt {
        if !self.contains_editable(target) {
            return SetValueReceipt::Refused;
        }
        let Some(bound) = self.elements.remove(&target.element) else {
            return SetValueReceipt::Refused;
        };
        bound.replace(target, value, deadline, authorized).await
    }
}
