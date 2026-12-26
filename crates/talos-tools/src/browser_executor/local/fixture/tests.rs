use super::*;
use crate::browser_executor::BrowserRequest;
use serde_json::{Value, json};
use talos_plugin::archive::BrowserReply;

fn token(i: u8) -> String {
    format!("{i:032x}")
}

fn reply(output: Value) -> BrowserReply {
    BrowserReply::Result(json!({"domain": BROWSER_EXECUTOR_V2,"output": output}).to_string())
}

fn tabs() -> Value {
    json!({"kind":"Tabs","entries":[{"tabRef":token(1),"origin":TOP}],"truncated":false})
}

fn tree() -> Value {
    let nodes: Vec<_> = (2..=4)
        .map(|i| {
            json!({"frameRef":token(i),"parentFrameRef":(i!=2).then(||token(2)),
        "origin":if i==4 {CHILD} else {TOP},"readiness":"Ready"})
        })
        .collect();
    json!({"kind":"Frames","entries":nodes,"truncated":false})
}

fn snapshot(i: u8) -> Value {
    json!({"kind":"Snapshot","snapshotRef":token(i),"nodes":[{"elementRef":token(i+1),
        "parentElementRef":null,"role":"button","name":"Increment","states":[]}],"truncated":false})
}

fn bootstrap() -> (Fixture, BrowserContext, BrowserCommand) {
    let mut f = Fixture::new().expect("closed schema");
    let mut ctx = BrowserContext::new();
    let query = BrowserCommand::TabList {};
    let result = f.project(&query, reply(tabs()), &mut ctx).expect("tabs");
    let BrowserOutput::Tabs { entries, .. } = result else {
        panic!("tabs")
    };
    let public = entries[0].tab_ref.clone();
    assert_ne!(public.0, token(1));
    assert!(
        ctx.prepare_invocation(
            BrowserRequest::parse_raw(
                &json!({"operation":"frame-tree","protocolVersion":2,"tabRef":public}).to_string()
            )
            .expect("request")
        )
        .is_ok()
    );
    let frames = BrowserCommand::FrameTree { tab_ref: public };
    assert!(f.command(&frames).is_some());
    (f, ctx, frames)
}

#[test]
fn only_the_selected_frame_advances_and_a_new_snapshot_consumes_the_previous_tuple() {
    let (mut f, mut ctx, frames) = bootstrap();
    let BrowserCommand::FrameTree { tab_ref } = &frames else {
        panic!("frame-tree")
    };
    let output = f.project(&frames, reply(tree()), &mut ctx).expect("tree");
    let BrowserOutput::Frames { entries, .. } = output else {
        panic!("frames")
    };
    let repeated = f
        .project(&frames, reply(tree()), &mut ctx)
        .expect("same tree");
    assert_eq!(
        serde_json::to_value(&repeated).expect("json")["entries"],
        json!(entries)
    );
    let snap = |index: usize| BrowserCommand::Snapshot {
        tab_ref: tab_ref.clone(),
        frame_ref: entries[index].frame_ref.clone(),
    };
    let request = |index: usize, output: BrowserOutput| {
        let BrowserOutput::Snapshot {
            snapshot_ref,
            nodes,
            ..
        } = output
        else {
            panic!("snapshot")
        };
        BrowserCommand::Click {
            tab_ref: tab_ref.clone(),
            frame_ref: entries[index].frame_ref.clone(),
            snapshot_ref,
            element_ref: nodes[0].element_ref.clone(),
        }
    };
    let sibling = request(
        1,
        f.project(&snap(1), reply(snapshot(5)), &mut ctx)
            .expect("sibling"),
    );
    let first = request(
        2,
        f.project(&snap(2), reply(snapshot(7)), &mut ctx)
            .expect("third"),
    );
    assert!(f.command(&first).is_some());
    let current = request(
        2,
        f.project(&snap(2), reply(snapshot(9)), &mut ctx)
            .expect("new"),
    );
    assert!(f.command(&first).is_none());
    let normalized = serde_json::to_value(f.command(&current).expect("click")).expect("json");
    assert_eq!(
        normalized,
        json!({"operation":"click","tabRef":token(1),"frameRef":token(4),"snapshotRef":token(9),"elementRef":token(10)})
    );
    f.project(
        &current,
        reply(json!({"kind":"Ack","operation":"click","status":"ok"})),
        &mut ctx,
    )
    .expect("clicked");
    assert!(f.command(&current).is_none());
    assert!(f.command(&sibling).is_some());
    for (i, entry) in entries.iter().enumerate() {
        let read = BrowserCommand::Read {
            tab_ref: tab_ref.clone(),
            frame_ref: entry.frame_ref.clone(),
        };
        let expected = usize::from(i == 2);
        for n in 0..=2 {
            let response =
                reply(json!({"kind":"Read","text":format!("Counter: {n}"),"truncated":false}));
            assert_eq!(
                f.project(&read, response, &mut ctx).is_some(),
                n == expected
            );
        }
    }
}

#[test]
fn shape_aliases_private_ref_reuse_and_changed_documents_are_rejected() {
    let mut f = Fixture::new().expect("schema");
    let mut ctx = BrowserContext::new();
    let op = BrowserCommand::TabList {};
    let serialized = json!({"domain":BROWSER_EXECUTOR_V2,"output":tabs()}).to_string();
    for bad in [
        json!([BROWSER_EXECUTOR_V2,tabs()]).to_string(),
        serialized.replace(BROWSER_EXECUTOR_V2,"v1"),
        serialized.replace(r#""origin":"#,r#""or\u0069gin":"copy","origin":"#),
        serialized.replace(r#""kind":"#,r#""kind":"Tabs","kind":"#),
        serialized.replace(r#""truncated":false"#,r#""truncated":true"#),
        serialized.replace(&token(1),&token(0)),serialized.replace(&token(1),"abc"),
        serialized.replace(&token(1),&"A".repeat(32)), serialized.replace(TOP,CHILD),
        serialized.replacen('{',r#"{"note":"x","#,1),
        json!({"domain":BROWSER_EXECUTOR_V2,"output":{"kind":"Tabs","entries":[[token(1),TOP]],"truncated":false}}).to_string()
    ] {
        assert!(f.project(&op,BrowserReply::Result(bad),&mut ctx).is_none());
    }
    assert!(
        f.project(&op, BrowserReply::Error(serialized), &mut ctx)
            .is_none()
    );
    for (key, value) in [
        ("origin", json!(TOP)),
        ("readiness", json!("Pending")),
        ("frameRef", json!(token(1))),
        ("frameRef", json!(token(3))),
        ("parentFrameRef", json!(token(3))),
    ] {
        let (mut f, mut ctx, frames) = bootstrap();
        let mut changed = tree();
        changed["entries"][2][key] = value;
        assert!(f.project(&frames, reply(changed), &mut ctx).is_none());
    }
    let (mut f, mut ctx, frames) = bootstrap();
    f.project(&frames, reply(tree()), &mut ctx).expect("frames");
    let mut changed = tree();
    changed["entries"][1]["frameRef"] = json!(token(20));
    assert!(f.project(&frames, reply(changed), &mut ctx).is_none());
}

#[test]
fn failure_requires_the_error_envelope_exact_operation_and_honest_outcome() {
    let mut f = Fixture::new().expect("schema");
    let mut ctx = BrowserContext::new();
    let op = BrowserCommand::TabList {};
    let bad = json!({"kind":"Failure","operation":"tab-list","code":"ContextUnavailable","outcome":"notExecuted"});
    let BrowserReply::Result(payload) = reply(bad) else {
        unreachable!()
    };
    assert!(
        f.project(&op, BrowserReply::Result(payload.clone()), &mut ctx)
            .is_none()
    );
    for changed in [
        payload.replace("tab-list", "read"),
        payload.replace("notExecuted", "unknown"),
        payload.replace("ContextUnavailable", "IndeterminateExecution"),
    ] {
        assert!(
            f.project(&op, BrowserReply::Error(changed), &mut ctx)
                .is_none()
        );
    }
    assert!(matches!(
        f.project(&op, BrowserReply::Error(payload), &mut ctx),
        Some(BrowserOutput::Failure { .. })
    ));
}

#[test]
fn wire_parents_and_failure_operation_are_required_but_nullable() {
    let schema = schemars::schema_for!(Response).to_value();
    let validator = jsonschema::validator_for(&schema).expect("schema");
    for (mut value, array, key) in [
        (tree(), "entries", "parentFrameRef"),
        (snapshot(5), "nodes", "parentElementRef"),
    ] {
        assert!(validator.is_valid(&json!({"domain": BROWSER_EXECUTOR_V2,"output":value})));
        value[array][0].as_object_mut().expect("entry").remove(key);
        assert!(!validator.is_valid(&json!({"domain": BROWSER_EXECUTOR_V2,"output":value})));
    }
    let mut failure = json!({
        "domain": BROWSER_EXECUTOR_V2,
        "output": {"kind":"Failure","code":"InvalidRequest","operation":null,"outcome":"notExecuted"}
    });
    assert!(validator.is_valid(&failure));
    assert!(serde_json::from_value::<Response>(failure.clone()).is_ok());
    failure["output"]
        .as_object_mut()
        .expect("failure")
        .remove("operation");
    assert!(!validator.is_valid(&failure));
    assert!(serde_json::from_value::<Response>(failure).is_err());
}

#[test]
fn invalid_or_retired_snapshot_and_page_data_cannot_be_published() {
    let (mut f, mut context, tree_command) = bootstrap();
    let BrowserCommand::FrameTree { tab_ref } = &tree_command else {
        unreachable!()
    };
    let BrowserOutput::Frames { entries, .. } = f
        .project(&tree_command, reply(tree()), &mut context)
        .expect("frames")
    else {
        unreachable!()
    };
    let frame_ref = entries[1].frame_ref.clone();
    let command = BrowserCommand::Snapshot {
        tab_ref: tab_ref.clone(),
        frame_ref: frame_ref.clone(),
    };
    for (key, value) in [
        ("parentElementRef", json!(token(8))),
        ("role", json!("link")),
        ("name", json!("secret")),
        ("states", json!(["disabled"])),
    ] {
        let mut bad = snapshot(5);
        bad["nodes"][0][key] = value;
        assert!(f.project(&command, reply(bad), &mut context).is_none());
    }
    for bad in [
        json!({"kind":"Snapshot","nodes":[],"snapshotRef":token(5),"truncated":false}),
        json!({"kind":"Read","text":"Counter: 0","truncated":false}),
        json!({"kind":"Ack","operation":"click","status":"ok"}),
    ] {
        assert!(f.project(&command, reply(bad), &mut context).is_none());
    }
    for i in [5, 7] {
        f.project(&command, reply(snapshot(i)), &mut context)
            .expect("fresh capture");
    }
    for i in [1, 2, 4, 5, 6, 7] {
        assert!(
            f.project(&command, reply(snapshot(i)), &mut context)
                .is_none()
        );
    }
    let read = BrowserCommand::Read {
        tab_ref: tab_ref.clone(),
        frame_ref,
    };
    for text in [
        "Counter: 00",
        "Counter: -1",
        "Counter: 33",
        "Counter: 0\n",
        "Counter: 0 secret",
        "secret",
    ] {
        assert!(
            f.project(
                &read,
                reply(json!({"kind":"Read","text":text,"truncated":false})),
                &mut context
            )
            .is_none()
        );
    }
    let raw = BrowserReply::Result(" ".repeat(16 * 1024 + 1));
    assert!(f.project(&read, raw, &mut context).is_none());
}
