use super::tests::admit;
use super::*;

#[tokio::test]
async fn retained_anchored_plan_reviews_exact_result_and_checks_freshness() {
    for scenario in [
        "allow",
        "changed_before",
        "changed_after",
        "invalidated",
        "oversized",
        "bad_anchor",
        "overlap",
    ] {
        let root = tempfile::tempdir().expect("root");
        let path = root.path().join("file.txt");
        let original = "before\nafter\n";
        std::fs::write(&path, original).expect("write");
        let (read, _, edit, _) =
            crate::file_tools::snapshot_aware_file_tools(root.path().to_owned());
        let result = read.execute(serde_json::json!({"path":"file.txt"})).await;
        assert!(!result.is_error, "{}", result.content);
        let mut lines = result.content.lines();
        let snapshot = lines
            .next()
            .expect("snapshot")
            .strip_prefix("[snapshot:")
            .and_then(|s| s.strip_suffix(']'))
            .expect("id");
        let target = lines
            .next()
            .expect("line")
            .split_once('|')
            .expect("anchor")
            .0;
        let content = if scenario == "oversized" {
            "x".repeat(talos_core::tool::MAX_FILE_MUTATION_REVIEW_BYTES + 1)
        } else {
            "changed".into()
        };
        let operation = serde_json::json!({"op":"replace","target":if scenario == "bad_anchor" { "1:zz" } else { target },"content":content});
        let operations = if scenario == "overlap" {
            vec![operation.clone(), operation]
        } else {
            vec![operation]
        };
        let input = serde_json::json!({"path":"file.txt","snapshot_id":snapshot,"retain_backup":true,"operations":operations});
        let prepared = prepare(&edit, &input, ToolProvenance::Native)
            .expect("prepare")
            .expect("plan");
        assert!(prepared.prepared_file_mutation_evidence().is_none());
        if scenario == "changed_before" {
            std::fs::write(&path, "concurrent update").expect("change");
        }
        let proof = admit(root.path(), prepared.as_ref(), &input);
        let stage = prepared.execute_stage(proof).await;
        if matches!(
            scenario,
            "changed_before" | "oversized" | "bad_anchor" | "overlap"
        ) {
            let PreparedNormalStage::Complete(output) = stage else {
                panic!("capture must refuse")
            };
            assert!(output.result.is_error, "{scenario}");
            assert_eq!(
                std::fs::read_to_string(&path).expect("preserved"),
                if scenario == "changed_before" {
                    "concurrent update"
                } else {
                    original
                }
            );
            continue;
        }
        let PreparedNormalStage::Continue(prepared) = stage else {
            panic!("capture")
        };
        let evidence = prepared
            .prepared_file_mutation_evidence()
            .expect("evidence");
        assert_eq!(evidence.description().before, original);
        assert_eq!(
            evidence.description().after.as_deref(),
            Some("changed\nafter\n")
        );
        if scenario == "changed_after" {
            std::fs::write(&path, "concurrent update").expect("change");
        }
        if scenario == "invalidated" {
            edit.snapshots
                .as_ref()
                .expect("registry")
                .invalidate_path(&path.canonicalize().expect("path"))
                .expect("invalidate");
        }
        let proof = admit(root.path(), prepared.as_ref(), &input);
        let (stage, changed) =
            talos_core::tool::observe_file_mutation(prepared.execute_stage(proof)).await;
        let PreparedNormalStage::Complete(output) = stage else {
            panic!("execution")
        };
        assert_eq!(
            changed, !output.result.is_error,
            "actual prepared mutation evidence"
        );
        if scenario != "allow" {
            assert!(output.result.is_error, "{scenario}");
            assert_eq!(
                std::fs::read_to_string(&path).expect("preserved"),
                if scenario == "changed_after" {
                    "concurrent update"
                } else {
                    original
                }
            );
            continue;
        }
        assert!(!output.result.is_error, "{}", output.result.content);
        assert!(output.result.content.contains("- 1 | before"));
        assert!(output.result.content.contains("+ 1 | changed"));
        assert_eq!(
            std::fs::read_to_string(&path).expect("edited"),
            "changed\nafter\n"
        );
        let id = output
            .result
            .content
            .lines()
            .find_map(|line| line.strip_prefix("recovery_id: "))
            .expect("receipt");
        let result = edit
            .execute(serde_json::json!({"path":"file.txt","recovery_id":id}))
            .await;
        assert!(!result.is_error, "{}", result.content);
        assert_eq!(std::fs::read_to_string(&path).expect("restored"), original);
    }
}

#[tokio::test]
async fn direct_and_prepared_disjoint_deletion_preserve_original_and_result_locations() {
    for retained in [false, true] {
        let root = tempfile::tempdir().expect("root");
        let path = root.path().join("file.txt");
        let before = "head\r\nremove\r\n中文\r\nlast";
        let after = "head\r\n中文\r\n尾行";
        std::fs::write(&path, before).expect("write");
        let (read, _, edit, _) =
            crate::file_tools::snapshot_aware_file_tools(root.path().to_owned());
        let read_result = read.execute(serde_json::json!({"path":"file.txt"})).await;
        assert!(!read_result.is_error, "{}", read_result.content);
        let mut lines = read_result.content.lines();
        let snapshot = lines
            .next()
            .expect("snapshot")
            .strip_prefix("[snapshot:")
            .and_then(|s| s.strip_suffix(']'))
            .expect("id");
        let refs: Vec<_> = lines
            .filter_map(|line| line.split_once('|').map(|(anchor, _)| anchor))
            .collect();
        let input = serde_json::json!({"path":"file.txt", "snapshot_id":snapshot,
        "retain_backup":retained, "operations":[
            {"op":"delete", "start":refs[1]},
            {"op":"replace", "target":refs[3], "content":"尾行"}
        ]});
        let result = if retained {
            let prepared = prepare(&edit, &input, ToolProvenance::Native)
                .expect("prepare")
                .expect("plan");
            let proof = admit(root.path(), prepared.as_ref(), &input);
            let PreparedNormalStage::Continue(prepared) = prepared.execute_stage(proof).await
            else {
                panic!("capture");
            };
            let evidence = prepared
                .prepared_file_mutation_evidence()
                .expect("evidence");
            assert_eq!(evidence.description().before, before);
            assert_eq!(evidence.description().after.as_deref(), Some(after));
            assert_eq!(
                std::fs::read_to_string(&path).expect("before commit"),
                before
            );
            let proof = admit(root.path(), prepared.as_ref(), &input);
            let PreparedNormalStage::Complete(output) = prepared.execute_stage(proof).await else {
                panic!("commit");
            };
            output.result
        } else {
            edit.execute(input).await
        };
        assert!(!result.is_error, "{}", result.content);
        for expected in ["- 2 | remove", "+ (empty)", "- 4 | last", "+ 3 | 尾行"] {
            assert!(
                result.content.lines().any(|row| row == expected),
                "{}",
                result.content
            );
        }
        assert_eq!(std::fs::read_to_string(path).expect("read result"), after);
    }
}
