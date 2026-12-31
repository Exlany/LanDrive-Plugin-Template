use landrive_example_text_tools::{NORMALIZE, UPPERCASE, processor};
use landrive_plugin_testkit::{ContractError, ProcessorTestkit};
use std::collections::BTreeMap;

fn schemas() -> BTreeMap<String, Vec<u8>> {
    [
        (
            "schemas/input.json",
            include_bytes!("../schemas/input.json").as_slice(),
        ),
        (
            "schemas/output.json",
            include_bytes!("../schemas/output.json").as_slice(),
        ),
        (
            "schemas/config.json",
            include_bytes!("../schemas/config.json").as_slice(),
        ),
    ]
    .into_iter()
    .map(|(name, bytes)| (name.into(), bytes.to_vec()))
    .collect()
}
fn harness() -> ProcessorTestkit {
    ProcessorTestkit::new(
        include_bytes!("../landrive.plugin.json"),
        &schemas(),
        processor().unwrap(),
    )
    .unwrap()
}
fn title(kit: &ProcessorTestkit, capability: &str, config: &[u8]) -> String {
    let output = kit
        .invoke(capability, br#"{"title":"  first   chapter  "}"#, config)
        .unwrap();
    serde_json::from_slice::<serde_json::Value>(&output).unwrap()["title"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn exact_routes_and_typed_config_share_the_real_manifest() {
    let kit = harness();
    assert_eq!(title(&kit, NORMALIZE, b"{}"), "first   chapter");
    assert_eq!(
        title(&kit, NORMALIZE, br#"{"collapse_whitespace":true}"#),
        "first chapter"
    );
    assert_eq!(
        title(&kit, UPPERCASE, br#"{"collapse_whitespace":true}"#),
        "FIRST CHAPTER"
    );
    assert_eq!(title(&kit, NORMALIZE, b"{}"), "first   chapter");
    assert_eq!(
        kit.feature_key(NORMALIZE).unwrap().feature_id().as_str(),
        "normalize"
    );
    assert_eq!(
        kit.feature_key(UPPERCASE).unwrap().feature_id().as_str(),
        "uppercase"
    );
    assert!(
        kit.invoke("org.example.text-tools.normalize@2", b"bad", b"bad")
            .is_err()
    );
}

#[test]
fn project_fixture_uses_the_same_default_route_as_the_component_entrypoint() {
    let output = harness()
        .invoke(NORMALIZE, include_bytes!("../fixtures/input.json"), b"{}")
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output).unwrap(),
        serde_json::from_slice::<serde_json::Value>(include_bytes!("../fixtures/expected.json"))
            .unwrap()
    );
}

#[test]
fn invalid_config_never_becomes_a_domain_failure_or_candidate() {
    let kit = harness();
    for config in [
        br#"{"collapse_whitespace":"PRIVATE"}"#.as_slice(),
        br#"{"collapse_whitespace":true,"collapse_whitespace":false}"#,
        br#"{"network":true}"#,
        b"[]",
    ] {
        assert!(matches!(
            kit.invoke(NORMALIZE, br#"{"title":"text"}"#, config),
            Err(ContractError::Contract(_))
        ));
    }
    assert!(matches!(
        kit.invoke(NORMALIZE, br#"{"title":" "}"#, b"{}"),
        Err(ContractError::Processor(_))
    ));
}

#[test]
fn full_dispatcher_coverage_rejects_extra_missing_and_wrong_feature_bindings() {
    let mut manifest: serde_json::Value =
        serde_json::from_slice(include_bytes!("../landrive.plugin.json")).unwrap();
    manifest["provides"].as_array_mut().unwrap().pop();
    manifest["features"].as_array_mut().unwrap().pop();
    assert!(matches!(
        ProcessorTestkit::new(
            &serde_json::to_vec(&manifest).unwrap(),
            &schemas(),
            processor().unwrap()
        ),
        Err(ContractError::Coverage)
    ));
    let mut manifest: serde_json::Value =
        serde_json::from_slice(include_bytes!("../landrive.plugin.json")).unwrap();
    let mut third = manifest["provides"][0].clone();
    third["id"] = "org.example.text-tools.missing@1".into();
    manifest["provides"].as_array_mut().unwrap().push(third);
    assert!(matches!(
        ProcessorTestkit::new(
            &serde_json::to_vec(&manifest).unwrap(),
            &schemas(),
            processor().unwrap()
        ),
        Err(ContractError::Coverage)
    ));
    manifest["provides"][0]["feature_id"] = "undeclared".into();
    assert!(matches!(
        ProcessorTestkit::new(
            &serde_json::to_vec(&manifest).unwrap(),
            &schemas(),
            processor().unwrap()
        ),
        Err(ContractError::Contract(_))
    ));
}

#[test]
fn each_selected_capability_keeps_its_own_output_and_domain_contract() {
    let mut manifest: serde_json::Value =
        serde_json::from_slice(include_bytes!("../landrive.plugin.json")).unwrap();
    manifest["provides"][1]["output_schema"] = "schemas/upper.json".into();
    manifest["provides"][1]["error_codes"] = serde_json::json!([]);
    let mut files = schemas();
    files.insert("schemas/upper.json".into(), br#"{"type":"object","properties":{"title":{"type":"string","maxLength":32,"enum":["APPROVED"]}},"required":["title"],"additionalProperties":false}"#.to_vec());
    let kit = ProcessorTestkit::new(
        &serde_json::to_vec(&manifest).unwrap(),
        &files,
        processor().unwrap(),
    )
    .unwrap();
    assert!(kit.invoke(NORMALIZE, br#"{"title":"text"}"#, b"{}").is_ok());
    assert!(matches!(
        kit.invoke(UPPERCASE, br#"{"title":"text"}"#, b"{}"),
        Err(ContractError::Contract(_))
    ));
    assert!(matches!(
        kit.invoke(UPPERCASE, br#"{"title":" "}"#, b"{}"),
        Err(ContractError::Contract(_))
    ));
    assert!(matches!(
        kit.invoke(NORMALIZE, br#"{"title":" "}"#, b"{}"),
        Err(ContractError::Processor(_))
    ));
}
