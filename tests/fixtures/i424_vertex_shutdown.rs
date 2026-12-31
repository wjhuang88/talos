//! Exercise retained model clones without allowing ADC discovery on the developer machine.

pub(super) fn isolated() -> bool {
    const CHILD: &str = "TALOS_I424_SHUTDOWN_CHILD";
    let exe = std::env::current_exe().expect("test binary");
    if std::env::var_os(CHILD).is_some() {
        assert_eq!(
            std::env::var_os("GOOGLE_APPLICATION_CREDENTIALS"),
            Some(exe.join("absent.json").into_os_string())
        );
        return true;
    }
    let output = std::process::Command::new(&exe)
        .arg("vertex_owner_closes_before_exit")
        .env(CHILD, "1")
        .env_remove("TALOS_DESKTOP_PROVIDER_FAILURE")
        .env("GOOGLE_APPLICATION_CREDENTIALS", exe.join("absent.json"))
        .output()
        .expect("isolated host");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
    false
}

pub(super) fn config() -> talos_config::Config {
    talos_config::Config {
        provider: "fixture-vertex".into(),
        model: "fixture-model".into(),
        providers: std::collections::HashMap::from([(
            "fixture-vertex".into(),
            talos_config::ProviderConfig {
                protocol: talos_config::ProviderProtocol::GoogleGemini,
                gemini: Some(talos_config::GeminiTransportConfig::Vertex {
                    project: "fixture-project".into(),
                    location: "global".into(),
                    allow_metadata: false,
                }),
                ..Default::default()
            },
        )]),
        ..Default::default()
    }
}

pub(super) async fn assert_closed(model: std::sync::Arc<dyn talos_core::provider::LanguageModel>) {
    let result = model
        .stream(&[talos_core::message::Message::User {
            content: "probe".into(),
        }])
        .await;
    assert!(
        matches!(result,Err(talos_core::provider::ProviderError::AuthenticationFailed(message)) if message=="Vertex profile closed")
    );
}
