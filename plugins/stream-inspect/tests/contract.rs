use landrive_example_stream_inspect::{OBSERVE, processor};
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
fn invoke(host: &HostFixture, request: &[u8]) -> Result<Vec<u8>, ContractError> {
    harness().invoke_with_context(&InvocationContext::from_host(host), OBSERVE, request, b"{}")
}
#[test]
fn observes_chunked_and_empty_input_without_a_candidate() {
    for input in [b"abc\n".as_slice(), b"".as_slice()] {
        let host = HostFixture::new(input.to_vec(), HostFixtureLimits::default()).unwrap();
        let output = invoke(&host, br#"{"chunk_bytes":1}"#).unwrap();
        let expected = serde_json::json!({"byte_length": input.len(), "blake3_256": blake3::hash(input).to_hex().to_string()});
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&output).unwrap(),
            expected
        );
        if !input.is_empty() {
            assert_eq!(
                expected,
                serde_json::from_slice::<serde_json::Value>(include_bytes!(
                    "../fixtures/expected.json"
                ))
                .unwrap()
            );
        }
        assert!(host.candidate_snapshot().is_none());
        assert_eq!(host.retained_resources(), 0);
    }
}
#[test]
fn missing_context_is_rejected() {
    assert!(matches!(
        harness().invoke(OBSERVE, br#"{"chunk_bytes":3}"#, b"{}"),
        Err(ContractError::Processor(PluginError::Host(
            HostError::Unsupported
        )))
    ));
}
#[test]
fn cancellation_source_change_and_budget_exhaustion_return_no_observation() {
    for expected in [
        HostError::Cancelled,
        HostError::InputChanged,
        HostError::ResourceExhausted,
    ] {
        let limits = HostFixtureLimits {
            host_calls: if matches!(expected, HostError::ResourceExhausted) {
                4
            } else {
                128
            },
            ..HostFixtureLimits::default()
        };
        let host = HostFixture::new(b"abc\n".to_vec(), limits).unwrap();
        match expected {
            HostError::Cancelled => host.cancel(),
            HostError::InputChanged => host.change_input(),
            _ => (),
        }
        assert!(
            matches!(invoke(&host, br#"{"chunk_bytes":1}"#), Err(ContractError::Processor(PluginError::Host(actual))) if actual == expected)
        );
        assert!(host.candidate_snapshot().is_none());
        assert_eq!(host.retained_resources(), 0);
    }
}
#[test]
fn invalid_chunks_and_oversized_input_are_rejected() {
    for request in [
        br#"{"chunk_bytes":0}"#.as_slice(),
        br#"{"chunk_bytes":65537}"#.as_slice(),
    ] {
        let host = HostFixture::new(vec![], HostFixtureLimits::default()).unwrap();
        assert!(
            matches!(invoke(&host, request), Err(ContractError::Processor(PluginError::Domain(code))) if code == "invalid_chunk")
        );
        assert!(host.candidate_snapshot().is_none());
    }
    let host = HostFixture::new(vec![0; 1024 * 1024 + 1], HostFixtureLimits::default()).unwrap();
    assert!(matches!(
        invoke(&host, br#"{"chunk_bytes":65536}"#),
        Err(ContractError::Processor(PluginError::Host(
            HostError::ResourceExhausted
        )))
    ));
    assert!(host.candidate_snapshot().is_none());
    assert_eq!(host.retained_resources(), 0);
}
