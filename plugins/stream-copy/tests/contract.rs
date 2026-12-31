use landrive_example_stream_copy::{COPY, processor};
use landrive_plugin_sdk::{
    PluginError,
    context::{HostError, InvocationContext},
};
use landrive_plugin_testkit::{
    ContractError, ProcessorTestkit,
    host::{HostFixture, HostFixtureLimits},
};
use std::collections::BTreeMap;

fn harness() -> ProcessorTestkit {
    let schemas: BTreeMap<_, _> = [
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
    .map(|(name, body)| (name.into(), body.to_vec()))
    .collect();
    ProcessorTestkit::new(
        include_bytes!("../landrive.plugin.json"),
        &schemas,
        processor().unwrap(),
    )
    .unwrap()
}
#[test]
fn native_and_component_entry_share_the_same_managed_contract() {
    let host = HostFixture::new(
        b"abc\n".to_vec(),
        HostFixtureLimits {
            host_calls: 9,
            ..HostFixtureLimits::default()
        },
    )
    .unwrap();
    let context = InvocationContext::from_host(&host);
    let output = harness()
        .invoke_with_context(&context, COPY, br#"{"chunk_bytes":3}"#, b"{}")
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output).unwrap(),
        serde_json::from_slice::<serde_json::Value>(include_bytes!("../fixtures/expected.json"))
            .unwrap()
    );
    assert_eq!(host.candidate_snapshot().unwrap(), b"abc\n");
    assert_eq!(host.retained_resources(), 0);
}
#[test]
fn absent_context_and_cancelled_original_invocation_cannot_run() {
    let kit = harness();
    assert!(matches!(
        kit.invoke(COPY, br#"{"chunk_bytes":3}"#, b"{}"),
        Err(ContractError::Processor(PluginError::Host(
            HostError::Unsupported
        )))
    ));
    let host = HostFixture::new(vec![], HostFixtureLimits::default()).unwrap();
    host.cancel();
    assert!(matches!(
        kit.invoke_with_context(
            &InvocationContext::from_host(&host),
            COPY,
            br#"{"chunk_bytes":3}"#,
            b"{}"
        ),
        Err(ContractError::Processor(PluginError::Host(
            HostError::Cancelled
        )))
    ));
    assert!(host.candidate_snapshot().is_none());
}
#[test]
fn original_cumulative_host_budget_does_not_reset_for_each_chunk() {
    let host = HostFixture::new(
        b"abc\n".to_vec(),
        HostFixtureLimits {
            host_calls: 4,
            ..HostFixtureLimits::default()
        },
    )
    .unwrap();
    assert!(matches!(
        harness().invoke_with_context(
            &InvocationContext::from_host(&host),
            COPY,
            br#"{"chunk_bytes":1}"#,
            b"{}"
        ),
        Err(ContractError::Processor(PluginError::Host(
            HostError::ResourceExhausted
        )))
    ));
    assert_eq!(host.retained_resources(), 0);
    assert!(host.candidate_snapshot().is_none());
}
#[test]
fn domain_failure_produces_no_candidate() {
    let host = HostFixture::new(vec![], HostFixtureLimits::default()).unwrap();
    assert!(
        matches!(harness().invoke_with_context(&InvocationContext::from_host(&host), COPY, br#"{"chunk_bytes":0}"#, b"{}"), Err(ContractError::Processor(PluginError::Domain(code))) if code == "invalid_chunk")
    );
    assert!(host.candidate_snapshot().is_none());
}
