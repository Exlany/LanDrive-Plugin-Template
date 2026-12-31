use landrive_example_shared_service::{RUN, processor};
use landrive_plugin_sdk::{
    PluginError,
    context::{HostError, InvocationContext},
};
use landrive_plugin_testkit::{
    ContractError, ProcessorTestkit,
    host::{AiFixture, AiFixtureResponse, HostFixture, HostFixtureLimits},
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
    .map(|(name, bytes)| (name.into(), bytes.to_vec()))
    .collect();
    ProcessorTestkit::new(
        include_bytes!("../landrive.plugin.json"),
        &schemas,
        processor().unwrap(),
    )
    .unwrap()
}
fn host() -> HostFixture {
    let host = HostFixture::new(
        vec![],
        HostFixtureLimits {
            host_calls: 6,
            ..HostFixtureLimits::default()
        },
    )
    .unwrap();
    host.configure_ai(AiFixture::parse(include_bytes!("../fixtures/ai.json")).unwrap())
        .unwrap();
    host
}
#[test]
fn completed_shared_task_is_an_unpublished_envelope_with_no_retained_guest_views() {
    let host = host();
    let output = harness()
        .invoke_with_context(
            &InvocationContext::from_host(&host),
            RUN,
            include_bytes!("../fixtures/input.json"),
            b"{}",
        )
        .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output).unwrap(),
        serde_json::from_slice::<serde_json::Value>(include_bytes!("../fixtures/expected.json"))
            .unwrap()
    );
    assert_eq!(host.candidate_snapshot().unwrap(), output);
    assert_eq!(host.retained_resources(), 0);
    assert_eq!(host.ai_operation_count(), 1);
}
#[test]
fn pending_and_unknown_keep_the_original_reference_and_never_resubmit() {
    for pending in [true, false] {
        let mut fixture = AiFixture::parse(include_bytes!("../fixtures/ai.json")).unwrap();
        if pending {
            fixture.pending_polls = 1;
        } else {
            fixture.response = AiFixtureResponse::ResultUnknown;
        }
        let host = HostFixture::new(vec![], HostFixtureLimits::default()).unwrap();
        host.configure_ai(fixture).unwrap();
        let output = harness()
            .invoke_with_context(
                &InvocationContext::from_host(&host),
                RUN,
                include_bytes!("../fixtures/input.json"),
                b"{}",
            )
            .unwrap();
        let value: serde_json::Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(
            value["state"],
            if pending { "pending" } else { "result_unknown" }
        );
        assert_eq!(value["operation_id"], "fixture-ai-1");
        assert!(value.get("value").is_none());
        assert_eq!(host.ai_operation_count(), 1);
        assert_eq!(host.retained_resources(), 0);
    }
}
#[test]
fn missing_configuration_and_unauthorized_connection_remain_distinct() {
    let empty = HostFixture::new(vec![], HostFixtureLimits::default()).unwrap();
    assert!(
        matches!(harness().invoke_with_context(&InvocationContext::from_host(&empty), RUN, include_bytes!("../fixtures/input.json"), b"{}"), Err(ContractError::Processor(PluginError::Domain(code))) if code == "not_configured")
    );
    assert!(matches!(
        harness().invoke_with_context(
            &InvocationContext::from_host(&host()),
            RUN,
            br#"{"value":"synthetic","connection":"other"}"#,
            b"{}"
        ),
        Err(ContractError::Processor(PluginError::Host(
            HostError::PermissionDenied
        )))
    ));
}
