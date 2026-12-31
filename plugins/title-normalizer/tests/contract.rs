use landrive_example_title_normalizer::{NormalizeTitle, TitleNormalizer};
use landrive_plugin_testkit::{ContractError, ContractTestkit};
use std::collections::BTreeMap;

fn harness() -> ContractTestkit<NormalizeTitle, TitleNormalizer> {
    harness_with_manifest(include_bytes!("../landrive.plugin.json"))
}
fn harness_with_manifest(manifest: &[u8]) -> ContractTestkit<NormalizeTitle, TitleNormalizer> {
    let files: BTreeMap<_, _> = [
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
    .map(|(path, bytes)| (path.into(), bytes.to_vec()))
    .collect();
    ContractTestkit::new(manifest, &files, TitleNormalizer).unwrap()
}

#[test]
fn real_manifest_and_schema_accept_the_real_processor_fixture() {
    let output = harness()
        .invoke(include_bytes!("../fixtures/input.json"), b"{}")
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output).unwrap(),
        serde_json::from_slice::<serde_json::Value>(include_bytes!("../fixtures/expected.json"))
            .unwrap()
    );
}
#[test]
fn contract_failures_remain_distinct_from_domain_failures() {
    let kit = harness();
    assert!(matches!(
        kit.invoke(br#"{"title":"a","title":"b"}"#, b"{}"),
        Err(ContractError::Contract(_))
    ));
    assert!(matches!(
        kit.invoke(br#"{"title":"ok"}"#, br#"{"network":true}"#),
        Err(ContractError::Contract(_))
    ));
    assert!(matches!(
        kit.invoke(br#"{"title":" "}"#, b"{}"),
        Err(ContractError::Processor(_))
    ));
}

#[test]
fn undeclared_domain_codes_are_a_contract_failure() {
    let mut manifest: serde_json::Value =
        serde_json::from_slice(include_bytes!("../landrive.plugin.json")).unwrap();
    manifest["provides"][0]["error_codes"] = serde_json::json!([]);
    let kit = harness_with_manifest(&serde_json::to_vec(&manifest).unwrap());
    assert!(matches!(
        kit.invoke(br#"{"title":" "}"#, b"{}"),
        Err(ContractError::Contract(_))
    ));
}

#[test]
fn selected_contract_keeps_its_feature_when_another_capability_precedes_it() {
    let mut manifest: serde_json::Value =
        serde_json::from_slice(include_bytes!("../landrive.plugin.json")).unwrap();
    let mut other = manifest["provides"][0].clone();
    other["id"] = format!("{}.other@1", manifest["plugin_id"].as_str().unwrap()).into();
    other["feature_id"] = "other".into();
    manifest["features"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"id":"other","display":{"en":"Other contract fixture"},"commercial":{"kind":"free"}}));
    manifest["provides"]
        .as_array_mut()
        .unwrap()
        .insert(0, other);
    let kit = harness_with_manifest(&serde_json::to_vec(&manifest).unwrap());
    let key = kit.feature_key();
    assert_eq!(
        key.plugin_id().as_str(),
        manifest["plugin_id"].as_str().unwrap()
    );
    assert_eq!(key.feature_id().as_str(), "normalize");
    assert!(
        kit.invoke(include_bytes!("../fixtures/input.json"), b"{}")
            .is_ok()
    );
}
