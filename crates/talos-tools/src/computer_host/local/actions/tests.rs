use super::*;
use proptest::prelude::*;
use serde_json::json;
use talos_core::computer::{ElementRef, WindowRef};
use uuid::Uuid;

fn window() -> WindowRef {
    WindowRef {
        session: Uuid::from_u128(1),
        window: Uuid::from_u128(2),
    }
}

fn observation() -> ObservationRef {
    ObservationRef {
        window: window(),
        observation: Uuid::from_u128(3),
    }
}

fn button() -> serde_json::Value {
    json!({"element":Uuid::from_u128(4),"role":"button","name":"待办","state":"enabled","actions":["invoke_element"]})
}

fn semantic(elements: serde_json::Value) -> String {
    json!({"semantic_observed":{"observation":observation(),"elements":elements}}).to_string()
}

fn caps() -> Vec<Cap> {
    vec![
        Cap::Capabilities,
        Cap::OpenSession,
        Cap::ListWindows,
        Cap::ObserveSemantic,
        Cap::InvokeElement,
        Cap::SetValue,
        Cap::CloseSession,
    ]
}

fn ready(scope: Scope, vision: bool) -> Actions {
    let target = if vision {
        ComputerPackageTarget::WindowsActions
    } else {
        ComputerPackageTarget::UnixActions
    };
    let actions = Actions::new(scope, target);
    let mut capabilities = caps();
    if vision {
        capabilities.extend([
            Cap::Observe,
            Cap::Click,
            Cap::Scroll,
            Cap::TypeText,
            Cap::PressKey,
        ]);
    }
    for (op, result) in [
        (Op::Capabilities {}, Success::Capabilities(capabilities)),
        (Op::OpenSession {}, Success::SessionOpened(window().session)),
        (
            Op::ListWindows {
                session: window().session,
            },
            Success::Windows(vec![window()]),
        ),
    ] {
        actions
            .accept(
                &op,
                &serde_json::to_string(&result).expect("serialize"),
                Instant::now(),
            )
            .expect("receipt");
    }
    if vision {
        actions.allow_vision();
    }
    actions
}

fn invoke() -> Op {
    Op::InvokeElement(ElementRef {
        observation: observation(),
        element: Uuid::from_u128(4),
    })
}

#[test]
fn extended_capabilities_never_relax_the_legacy_protocol() {
    let text = json!({"capabilities":caps()}).to_string();
    assert!(super::super::receipt(&Op::Capabilities {}, &text).is_err());
    assert!(
        super::super::receipt(&Op::ObserveSemantic(window()), &semantic(json!([button()])))
            .is_err()
    );
    for other in [
        Cap::ListApplications,
        Cap::FocusWindow,
        Cap::Click,
        Cap::SetValue,
    ] {
        let mut invalid = caps();
        invalid.push(other);
        assert!(
            Actions::new(Scope::Act, ComputerPackageTarget::WindowsActions)
                .accept(
                    &Op::Capabilities {},
                    &json!({"capabilities":invalid}).to_string(),
                    Instant::now()
                )
                .is_err()
        );
    }
}

#[test]
fn unix_profile_requires_exact_order_and_never_accepts_pixels() {
    let extended = [
        Cap::Observe,
        Cap::Click,
        Cap::Scroll,
        Cap::TypeText,
        Cap::PressKey,
    ];
    assert!(valid_capabilities(
        &caps(),
        ComputerPackageTarget::WindowsActions
    ));
    for legacy in [
        ComputerPackageTarget::Host,
        ComputerPackageTarget::StaticMusl,
    ] {
        assert!(!valid_capabilities(&caps(), legacy));
    }
    let mut extra = caps();
    extra.extend(extended);
    let mut reordered = caps();
    reordered.swap(4, 5);
    let mut legacy = caps();
    legacy.remove(4);
    for invalid in [extra, reordered, legacy] {
        let actions = Actions::new(Scope::Act, ComputerPackageTarget::UnixActions);
        let result = json!({"capabilities":invalid});
        assert!(
            actions
                .accept(&Op::Capabilities {}, &result.to_string(), Instant::now())
                .is_err()
        );
        assert!(!actions.permits(&Op::OpenSession {}));
    }

    let actions = ready(Scope::Act, false);
    actions.allow_vision();
    assert!(!actions.can_capture());
    assert!(!actions.permits(&Op::Observe(window())));
    assert!(
        actions
            .accept(&Op::Observe(window()), &visual(), Instant::now())
            .is_err()
    );
    assert!(
        actions
            .accept(&Op::ObserveSemantic(window()), &visual(), Instant::now())
            .is_err()
    );
    assert!(
        actions
            .available()
            .iter()
            .all(|cap| !extended.contains(cap))
    );
    assert!(!actions.permits(&scroll(0, 1)));
}

#[test]
fn eligible_controls_are_unique_current_and_consumed() {
    let actions = ready(Scope::Act, false);
    let op = Op::ObserveSemantic(window());
    let reply = semantic(
        json!([button(),{"element":Uuid::from_u128(5),"role":"edit","name":"","state":"enabled","actions":["set_value"]}]),
    );
    let (output, _) = actions.accept(&op, &reply, Instant::now()).expect("valid");
    let projected = actions.project(&output.result).expect("safe reply");
    assert!(projected.contains("待办"));
    assert!(!projected.contains("set_value"));
    assert!(actions.permits(&invoke()));
    assert!(!actions.permits(&Op::Observe(window())));
    assert!(actions.consume(&invoke()).is_some());
    assert!(!actions.permits(&invoke()));
    assert!(actions.consume(&invoke()).is_none());
    assert!(actions.accept(&op, &reply, Instant::now()).is_err());
}

#[test]
fn read_only_hides_actions_and_rejects_duplicate_or_ambiguous_controls() {
    let op = Op::ObserveSemantic(window());
    let actions = ready(Scope::Inspect, false);
    let (output, _) = actions
        .accept(&op, &semantic(json!([button()])), Instant::now())
        .expect("observe");
    assert!(
        !actions
            .project(&output.result)
            .expect("projection")
            .contains("invoke_element")
    );
    assert!(!actions.permits(&invoke()));
    let mut second = button();
    second["element"] = json!(Uuid::from_u128(5));
    for text in [
        semantic(json!([button(), button()])),
        semantic(json!([button(), second])),
        semantic(json!([button()])).replace("\"role\":", "\"role\":\"button\",\"role\":"),
        semantic(json!([button()])).replace("\"name\":", "\"extra\":true,\"name\":"),
        semantic(json!([button()])).replace("button", "edit"),
        semantic(json!([button()])).replace("enabled", "disabled"),
        semantic(json!([button()])).replace("invoke_element", "set_value"),
        semantic(json!([button()])).replace("待办", "\\u202e"),
    ] {
        assert!(
            ready(Scope::Act, false)
                .accept(&op, &text, Instant::now())
                .is_err()
        );
    }
}

#[tokio::test(start_paused = true)]
async fn pixels_require_disclosure_freshness_and_valid_coordinates() {
    let op = Op::Observe(window());
    let payload = json!({"observed":{"observation":observation(),"elements":[],"width":120,"height":60,"scale_milli":1500,"png_bytes":256}});
    assert!(
        ready(Scope::Act, false)
            .accept(&op, &payload.to_string(), Instant::now())
            .is_err()
    );
    for (field, value) in [
        ("width", 2049),
        ("height", 0),
        ("scale_milli", 0),
        ("png_bytes", 2 * 1024 * 1024 + 1),
    ] {
        let mut bad = payload.clone();
        bad["observed"][field] = json!(value);
        assert!(
            ready(Scope::Act, true)
                .accept(&op, &bad.to_string(), Instant::now())
                .is_err()
        );
    }
    let actions = ready(Scope::Act, true);
    let (output, len) = actions
        .accept(&op, &payload.to_string(), Instant::now())
        .expect("metadata");
    assert_eq!(len, Some(256));
    let projection = actions.project(&output.result).expect("project");
    assert!(projection.contains("1500") && !projection.contains("png_bytes"));
    let click = |x| Op::Click {
        target: InputTarget::Pixel {
            observation: observation(),
            x,
            y: 59,
        },
    };
    assert!(actions.permits(&click(119)));
    assert!(!actions.permits(&click(120)));
    tokio::time::advance(Duration::from_secs(31)).await;
    assert!(!actions.permits(&click(119)));
}

proptest! {
    #[test]
    fn invalid_labels_never_admit_invocation(name in ".{0,16}\\x00.{0,16}") {
        let mut control=button();
        control["name"]=json!(name);
        let actions=ready(Scope::Act,false);
        prop_assert!(actions.accept(&Op::ObserveSemantic(window()),&semantic(json!([control])),Instant::now()).is_err());
        prop_assert!(!actions.permits(&invoke()));
    }
}

fn visual() -> String {
    json!({"observed":{"observation":observation(),"elements":[],"width":120,"height":60,"scale_milli":1500,"png_bytes":256}}).to_string()
}

fn scroll(horizontal: i16, vertical: i16) -> Op {
    Op::Scroll {
        target: InputTarget::Pixel {
            observation: observation(),
            x: 1,
            y: 1,
        },
        horizontal,
        vertical,
    }
}

#[test]
fn schema_tracks_negotiation_grants_and_one_consumable_snapshot() {
    use super::super::ComputerTasks;
    let inspect = |actions: &Actions, images: bool, expected: &[&str]| {
        let schema = ComputerTasks::action_schema(Some(actions), images);
        let validator = jsonschema::validator_for(&schema).expect("schema with no dangling refs");
        assert!(validator.is_valid(&json!({"application":"App","intent":"act"})));
        assert_eq!(
            validator.is_valid(&json!({"application":"App","intent":"act_with_vision"})),
            images && actions.target == ComputerPackageTarget::WindowsActions
        );
        let ops = schema["$defs"]["ComputerOperation"]["oneOf"]
            .as_array()
            .expect("operations");
        let keys: HashSet<_> = ops
            .iter()
            .flat_map(|op| {
                op["properties"]
                    .as_object()
                    .expect("keys")
                    .keys()
                    .map(String::as_str)
            })
            .collect();
        assert_eq!(keys, expected.iter().copied().collect());
        for (key, op) in [
            ("scroll", scroll(0, -1)),
            ("invoke_element", invoke()),
            ("observe", Op::Observe(window())),
        ] {
            let request = json!({"version":"talos.computer.executor/v1","operation":op});
            assert_eq!(validator.is_valid(&request), keys.contains(key), "{key}");
        }
    };
    let controls = ready(Scope::Act, false);
    controls
        .accept(
            &Op::ObserveSemantic(window()),
            &semantic(json!([button()])),
            Instant::now(),
        )
        .expect("semantic");
    inspect(
        &controls,
        true,
        &[
            "list_windows",
            "close_session",
            "observe_semantic",
            "invoke_element",
        ],
    );
    let actions = ready(Scope::Act, true);
    inspect(
        &actions,
        true,
        &[
            "list_windows",
            "close_session",
            "observe_semantic",
            "observe",
        ],
    );
    actions
        .accept(&Op::Observe(window()), &visual(), Instant::now())
        .expect("visual");
    inspect(
        &actions,
        true,
        &[
            "list_windows",
            "close_session",
            "observe_semantic",
            "observe",
            "scroll",
            "click",
            "press_key",
            "type_text",
        ],
    );
    inspect(
        &actions,
        false,
        &["list_windows", "close_session", "observe_semantic"],
    );
    assert!(actions.consume(&scroll(0, 1)).is_some());
    inspect(
        &actions,
        true,
        &[
            "list_windows",
            "close_session",
            "observe_semantic",
            "observe",
        ],
    );
}

#[test]
fn control_and_image_grants_do_not_cross_scopes_or_inventories() {
    let key = Op::PressKey {
        observation: observation(),
        key: talos_core::computer::ComputerKey::Right,
    };
    let insert = |s: &str| Op::TypeText {
        observation: observation(),
        text: s.into(),
    };
    for scope in [Scope::Inspect, Scope::Replace, Scope::Act] {
        let actions = ready(scope, true);
        actions
            .accept(&Op::Observe(window()), &visual(), Instant::now())
            .expect("visual");
        for op in [&key, &insert("中文✓"), &scroll(-3, 0), &scroll(0, 1)] {
            assert_eq!(actions.review(op).is_some(), scope == Scope::Act);
        }
        for op in [
            insert("a\n"),
            insert("bad\u{202e}value"),
            insert(""),
            insert(&"x".repeat(4097)),
            scroll(0, 0),
            scroll(1, -1),
            scroll(0, 4),
            scroll(i16::MIN, 0),
            invoke(),
        ] {
            assert!(!actions.permits(&op));
        }
        assert!(actions.current_image(&observation()));
        actions.withdraw_vision();
        assert!(!actions.permits(&key));
        assert!(!actions.current_image(&observation()));
        assert!(actions.permits(&Op::ObserveSemantic(window())));
        actions.allow_vision();
        assert!(!actions.permits(&key));
        actions
            .accept(
                &Op::ListWindows {
                    session: window().session,
                },
                &json!({"windows":[window()]}).to_string(),
                Instant::now(),
            )
            .expect("inventory");
        assert!(!actions.permits(&Op::Observe(window())));
    }
}

#[test]
fn replacement_requires_its_own_scope_and_eligible_edit() {
    let edit = json!({"element":Uuid::from_u128(4),"role":"edit","name":"","state":"enabled","actions":["set_value"]});
    for scope in [Scope::Inspect, Scope::Act, Scope::Replace] {
        let actions = ready(scope, false);
        actions
            .accept(
                &Op::ObserveSemantic(window()),
                &semantic(json!([edit])),
                Instant::now(),
            )
            .expect("edit");
        let overwrite = Op::SetValue {
            target: ElementRef {
                observation: observation(),
                element: Uuid::from_u128(4),
            },
            value: "entire".into(),
        };
        assert_eq!(actions.permits(&overwrite), scope == Scope::Replace);
        assert!(!actions.permits(&invoke()));
    }
}

#[test]
fn mismatched_receipts_do_not_admit_images_or_partial_capabilities() {
    for extra in [
        vec![Cap::Observe],
        vec![Cap::Observe, Cap::Click],
        vec![
            Cap::Observe,
            Cap::Click,
            Cap::Scroll,
            Cap::PressKey,
            Cap::TypeText,
        ],
    ] {
        let mut list = caps();
        list.extend(extra);
        assert!(!valid_capabilities(
            &list,
            ComputerPackageTarget::WindowsActions
        ));
    }
    for bad in [
        visual().replace("scale_milli", "scale"),
        visual().replace("\"width\":120", "\"width\":120,\"width\":120"),
        visual().replace(
            "\"elements\":[]",
            &format!("\"elements\":[\"{}\"]", Uuid::from_u128(12)),
        ),
        visual().replace(
            &window().window.to_string(),
            &Uuid::from_u128(7).to_string(),
        ),
        semantic(json!([])),
    ] {
        let actions = ready(Scope::Act, true);
        assert!(
            actions
                .accept(&Op::Observe(window()), &bad, Instant::now())
                .is_err()
        );
        assert!(!actions.permits(&scroll(0, 1)));
    }
}

#[test]
fn full_routes_require_exact_receipt_and_consume_each_visual_target_once() {
    use ComputerPackageTarget::*;
    use talos_core::computer::ComputerRequest;
    // Producer fixture from talos-plugins 1dc92d0f, no device required.
    let frames: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("visual.json")).expect("frames");
    let full: Vec<Cap> =
        serde_json::from_value(frames[0]["result"]["capabilities"].clone()).expect("receipt");
    for target in [WindowsVisual, MacVisual, X11Visual, WaylandVisual] {
        for i in 0..full.len() {
            let mut broken = full.clone();
            broken.remove(i);
            assert!(!valid_capabilities(&broken, target));
            let mut broken = full.clone();
            broken.swap(i, (i + 1) % full.len());
            assert!(!valid_capabilities(&broken, target));
        }
        assert!(!valid_capabilities(&caps(), target));
        assert!(!valid_capabilities(&full[..9], target));
        let actions = Actions::new(Scope::Act, target);
        for frame in &frames {
            let op = ComputerRequest::parse(frame["request"].to_string().as_bytes())
                .expect("v1")
                .into_operation();
            assert!(actions.permits(&op));
            if effect(&op) {
                assert!(actions.review(&op).is_some());
                assert!(actions.consume(&op).is_some());
                assert!(!actions.permits(&op));
            }
            actions
                .accept(&op, &frame["result"].to_string(), Instant::now())
                .expect("matched result");
            if matches!(op, Op::ListWindows { .. }) {
                assert!(!actions.available().contains(&Cap::Observe));
                actions.allow_vision();
            }
        }
    }
}
