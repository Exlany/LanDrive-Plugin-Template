use landrive_example_persistence_reference::{
    QUERY, RUN, cache_definition, processor, record_definition,
};
use landrive_plugin_sdk::{
    context::{HostError, InvocationContext},
    persistence::{
        PersistenceBinding, PersistenceCallError, PersistenceNamespaceId, PersistenceOperationId,
        QueryFilter, RecordCommand, RecordExecuteResult, RecordKey, RecordOperation, RecordQuery,
        RecordQueryCursor, RecordRead, RecordRevision, RecordStatus, RecordTerminal, RecordValue,
    },
};
use landrive_plugin_testkit::{
    ContractError, ProcessorTestkit,
    host::{HostFixture, HostFixtureLimits, PersistenceFixture},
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
        (
            "schemas/query-input.json",
            include_bytes!("../schemas/query-input.json").as_slice(),
        ),
        (
            "schemas/query-output.json",
            include_bytes!("../schemas/query-output.json").as_slice(),
        ),
    ]
    .into_iter()
    .map(|(path, body)| (path.into(), body.to_vec()))
    .collect();
    ProcessorTestkit::new(
        include_bytes!("../landrive.plugin.json"),
        &schemas,
        processor().unwrap(),
    )
    .unwrap()
}
fn command(id: u8, operations: Vec<RecordOperation>) -> RecordCommand {
    RecordCommand {
        operation_id: PersistenceOperationId::from_bytes([id; 16]).unwrap(),
        operations,
    }
}
fn key(value: &str) -> RecordKey {
    RecordKey::parse(value).unwrap()
}
fn value(text: &str) -> RecordValue {
    RecordValue::parse(serde_json::to_vec(&serde_json::json!({"text":text})).unwrap()).unwrap()
}
fn create(id: u8, text: &str) -> RecordCommand {
    command(
        id,
        vec![RecordOperation::CreateAbsent {
            key: key("note"),
            value: value(text),
        }],
    )
}
fn owner(command: RecordCommand) -> PersistenceFixture {
    let manifest: serde_json::Value =
        serde_json::from_slice(include_bytes!("../landrive.plugin.json")).unwrap();
    let declaration = serde_json::from_value(
        manifest["data_definitions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|value| value["definition"] == record_definition().definition)
            .unwrap()
            .clone(),
    )
    .unwrap();
    PersistenceFixture::new(
        PersistenceBinding {
            namespace: PersistenceNamespaceId::from_bytes([2; 16]).unwrap(),
            definition: "reference.record".into(),
            schema_major: 1,
            schema_revision: 1,
        },
        Some(cache_definition()),
        Some(command),
        declaration,
    )
    .unwrap()
}
fn host(owner: &PersistenceFixture) -> HostFixture {
    let host = HostFixture::new(vec![], HostFixtureLimits::default()).unwrap();
    host.configure_persistence(owner.clone()).unwrap();
    host
}
fn invoke(
    host: &HostFixture,
    command: &RecordCommand,
    observe_only: bool,
) -> Result<serde_json::Value, ContractError> {
    let cache_input =
        landrive_plugin_sdk::persistence::CacheValue::new(b"synthetic".to_vec()).unwrap();
    let input = serde_json::to_vec(&serde_json::json!({"command":command,"cache_input":cache_input,"observe_only":observe_only})).unwrap();
    let output =
        harness().invoke_with_context(&InvocationContext::from_host(host), RUN, &input, b"{}")?;
    Ok(serde_json::from_slice(&output).unwrap())
}

fn invoke_query(host: &HostFixture, cursor: Option<RecordQueryCursor>) -> serde_json::Value {
    let query = RecordQuery {
        filter: QueryFilter::All { terms: vec![] },
        projection: vec!["text".into()],
        order: vec![],
        index: None,
        limit: 1,
        cursor,
    };
    let input = serde_json::to_vec(
        &serde_json::json!({"query_json":serde_json::to_string(&query).unwrap()}),
    )
    .unwrap();
    let output = harness()
        .invoke_with_context(&InvocationContext::from_host(host), QUERY, &input, b"{}")
        .unwrap();
    serde_json::from_slice(&output).unwrap()
}

#[test]
fn query_capability_keeps_live_keyset_across_writes_without_executing_saved_commands() {
    let first = create(1, "one");
    let owner = owner(first.clone());
    for (id, name, text) in [(1, "note", "one"), (2, "second", "two")] {
        let command = command(
            id,
            vec![RecordOperation::CreateAbsent {
                key: key(name),
                value: value(text),
            }],
        );
        let selected = owner.for_command(command.clone()).unwrap();
        let host = host(&selected);
        let context = InvocationContext::from_host(&host);
        let persistence = context.persistence().unwrap();
        let records = persistence.records(&record_definition()).unwrap();
        assert!(matches!(
            records.execute(&command).unwrap(),
            RecordExecuteResult::Observed { .. }
        ));
    }
    let query_host = host(&owner);
    let first_page = invoke_query(&query_host, None);
    assert_eq!(first_page["rows"][0]["key"], "note");
    let cursor: RecordQueryCursor =
        serde_json::from_str(first_page["cursor_json"].as_str().unwrap()).unwrap();
    let later = command(
        3,
        vec![RecordOperation::CreateAbsent {
            key: key("z-last"),
            value: value("three"),
        }],
    );
    let later_owner = owner.for_command(later.clone()).unwrap();
    let later_host = host(&later_owner);
    let later_context = InvocationContext::from_host(&later_host);
    let later_persistence = later_context.persistence().unwrap();
    let later_records = later_persistence.records(&record_definition()).unwrap();
    assert!(matches!(
        later_records.execute(&later).unwrap(),
        RecordExecuteResult::Observed { .. }
    ));
    let second_page = invoke_query(&query_host, Some(cursor));
    assert_eq!(second_page["rows"][0]["key"], "second");
    let cursor: RecordQueryCursor =
        serde_json::from_str(second_page["cursor_json"].as_str().unwrap()).unwrap();
    let third_page = invoke_query(&query_host, Some(cursor));
    assert_eq!(third_page["rows"][0]["key"], "z-last");
    assert_eq!(third_page["cursor_json"], "");
    assert_eq!(owner.execute_calls().unwrap(), 3);
    assert_eq!(owner.accepted_operations().unwrap(), 3);
}
fn execute(owner: &PersistenceFixture, command: &RecordCommand) -> RecordExecuteResult {
    let selected = owner.for_command(command.clone()).unwrap();
    let host = host(&selected);
    let context = InvocationContext::from_host(&host);
    context
        .persistence()
        .unwrap()
        .records(&record_definition())
        .unwrap()
        .execute(command)
        .unwrap()
}

#[test]
fn native_reference_and_component_entry_share_the_original_command_and_contract() {
    let command = create(1, "synthetic");
    let owner = owner(command.clone());
    let host = host(&owner);
    let result = invoke(&host, &command, false).unwrap();
    assert_eq!(
        result,
        serde_json::from_slice::<serde_json::Value>(include_bytes!("../fixtures/expected.json"))
            .unwrap()
    );
    assert_eq!(owner.execute_calls().unwrap(), 1);
    assert_eq!(owner.accepted_operations().unwrap(), 1);
    assert_eq!(host.retained_resources(), 0);
    assert!(host.candidate_snapshot().is_none());
}

#[test]
fn lost_execute_reply_is_observed_after_drop_without_a_second_execute_or_new_id() {
    let command = create(1, "synthetic");
    let owner = owner(command.clone());
    owner.lose_next_execute_response().unwrap();
    {
        let host = host(&owner);
        let result = invoke(&host, &command, false).unwrap();
        assert_eq!(result["state"], "outcome_unknown");
        assert_eq!(result["operation_id"], command.operation_id.to_hex());
        assert_eq!(host.retained_resources(), 0);
    }
    let reopened = host(&owner);
    let result = invoke(&reopened, &command, true).unwrap();
    assert_eq!(result["state"], "committed");
    assert_eq!(result["operation_id"], command.operation_id.to_hex());
    assert_eq!(result["cache_state"], "not_checked");
    assert_eq!(owner.execute_calls().unwrap(), 1);
    assert_eq!(owner.accepted_operations().unwrap(), 1);
}

#[test]
fn successful_not_observed_lookup_never_dispatches_or_writes_cache() {
    let command = create(1, "synthetic");
    let owner = owner(command.clone());
    let result = invoke(&host(&owner), &command, true).unwrap();
    assert_eq!(result["state"], "not_observed");
    assert_eq!(result["cache_state"], "not_checked");
    assert_eq!(owner.execute_calls().unwrap(), 0);
    assert_eq!(owner.accepted_operations().unwrap(), 0);
}

#[test]
fn ordinary_failed_cache_write_is_not_treated_as_a_proven_miss_or_record_commit() {
    let command = create(1, "synthetic");
    let owner = owner(command.clone());
    owner.lose_next_cache_response().unwrap();
    let failed = host(&owner);
    assert!(matches!(
        invoke(&failed, &command, false),
        Err(ContractError::Processor(
            landrive_plugin_sdk::PluginError::Host(HostError::Unavailable)
        ))
    ));
    assert_eq!(owner.execute_calls().unwrap(), 0);
    assert_eq!(failed.retained_resources(), 0);
    let result = invoke(&host(&owner), &command, false).unwrap();
    assert_eq!(result["cache_state"], "hit");
    assert_eq!(result["state"], "committed");
    assert_eq!(owner.execute_calls().unwrap(), 1);
}

#[test]
fn changed_command_is_rejected_and_invalid_duplicate_keys_never_reach_execute() {
    let saved = create(1, "original");
    let owner = owner(saved.clone());
    let changed = create(1, "changed");
    let result = invoke(&host(&owner), &changed, false).unwrap();
    assert_eq!(result["state"], "attempt_rejected");
    assert_eq!(result["rejection"], "operation_intent_mismatch");
    assert_eq!(owner.accepted_operations().unwrap(), 0);
    let duplicate = command(
        2,
        vec![
            RecordOperation::CreateAbsent {
                key: key("note"),
                value: value("a"),
            },
            RecordOperation::CheckAbsent { key: key("note") },
        ],
    );
    assert!(invoke(&host(&owner), &duplicate, false).is_err());
    assert_eq!(owner.execute_calls().unwrap(), 1);
}

#[test]
fn atomic_conflict_keeps_all_values_and_old_conflict_survives_later_absence() {
    let first = create(1, "first");
    let owner = owner(first.clone());
    assert!(matches!(
        execute(&owner, &first),
        RecordExecuteResult::Observed { .. }
    ));
    let conflict = command(
        2,
        vec![
            RecordOperation::CreateAbsent {
                key: key("other"),
                value: value("must not appear"),
            },
            RecordOperation::CheckAbsent { key: key("note") },
        ],
    );
    let outcome = execute(&owner, &conflict);
    assert!(
        matches!(outcome, RecordExecuteResult::Observed { receipt } if matches!(receipt.terminal, RecordTerminal::Conflict {}))
    );
    let inspect = host(&owner);
    let context = InvocationContext::from_host(&inspect);
    let persistence = context.persistence().unwrap();
    let records = persistence.records(&record_definition()).unwrap();
    assert!(matches!(
        records.read(&key("other")).unwrap(),
        RecordRead::Absent {}
    ));
    drop(records);
    let deletion = command(
        3,
        vec![RecordOperation::DeleteExact {
            key: key("note"),
            revision: RecordRevision::new(1).unwrap(),
        }],
    );
    execute(&owner, &deletion);
    assert!(
        matches!(execute(&owner, &conflict), RecordExecuteResult::Observed { receipt } if matches!(receipt.terminal, RecordTerminal::Conflict {}))
    );
    assert_eq!(owner.accepted_operations().unwrap(), 3);
}

#[test]
fn tombstones_keep_revision_fences_and_replay_never_reapplies_an_old_create() {
    let first = create(1, "first");
    let owner = owner(first.clone());
    execute(&owner, &first);
    let deletion = command(
        2,
        vec![RecordOperation::DeleteExact {
            key: key("note"),
            revision: RecordRevision::new(1).unwrap(),
        }],
    );
    execute(&owner, &deletion);
    let recreated = create(3, "later");
    let result = execute(&owner, &recreated);
    assert!(
        matches!(result, RecordExecuteResult::Observed { receipt } if matches!(&receipt.terminal, RecordTerminal::Committed { revisions } if revisions[0].revision.get() == 3))
    );
    execute(&owner, &first);
    let inspect = host(&owner);
    let context = InvocationContext::from_host(&inspect);
    let persistence = context.persistence().unwrap();
    let records = persistence.records(&record_definition()).unwrap();
    assert!(
        matches!(records.read(&key("note")).unwrap(), RecordRead::Present { value: stored, revision } if stored == value("later") && revision.get() == 3)
    );
    assert_eq!(owner.accepted_operations().unwrap(), 3);
}

#[test]
fn current_revocation_and_shared_view_limits_are_preserved_without_rollback_on_drop() {
    let command = create(1, "retained");
    let owner = owner(command.clone());
    let fixture_host = host(&owner);
    let context = InvocationContext::from_host(&fixture_host);
    let persistence = context.persistence().unwrap();
    let mut views = Vec::new();
    for _ in 0..8 {
        views.push(persistence.cache(&cache_definition()).unwrap());
    }
    assert!(matches!(
        persistence.cache(&cache_definition()),
        Err(PersistenceCallError::ResourceExhausted)
    ));
    drop(views);
    assert_eq!(fixture_host.retained_resources(), 0);
    let records = persistence.records(&record_definition()).unwrap();
    records.execute(&command).unwrap();
    fixture_host.revoke();
    assert!(matches!(
        records.read(&key("note")),
        Err(PersistenceCallError::PermissionDenied)
    ));
    drop(records);
    assert_eq!(fixture_host.retained_resources(), 0);
    let reopened = host(&owner);
    let context = InvocationContext::from_host(&reopened);
    let persistence = context.persistence().unwrap();
    let records = persistence.records(&record_definition()).unwrap();
    assert!(matches!(
        records.status(&command).unwrap(),
        RecordStatus::Observed { .. }
    ));
    assert!(matches!(
        records.read(&key("note")).unwrap(),
        RecordRead::Present { .. }
    ));
    assert_eq!(owner.execute_calls().unwrap(), 1);
}

#[test]
fn exhausted_reply_budget_keeps_committed_data_and_requires_original_status() {
    let command = create(1, "committed before reply exhaustion");
    let owner = owner(command.clone());
    let limited = HostFixture::new(
        vec![],
        HostFixtureLimits {
            output_bytes: 256,
            ..HostFixtureLimits::default()
        },
    )
    .unwrap();
    limited.configure_persistence(owner.clone()).unwrap();
    assert!(matches!(
        invoke(&limited, &command, false),
        Err(ContractError::Processor(
            landrive_plugin_sdk::PluginError::Host(HostError::ResourceExhausted)
        ))
    ));
    assert_eq!(owner.execute_calls().unwrap(), 1);
    assert_eq!(owner.accepted_operations().unwrap(), 1);
    assert_eq!(limited.retained_resources(), 0);
    let result = invoke(&host(&owner), &command, true).unwrap();
    assert_eq!(result["state"], "committed");
    assert_eq!(owner.execute_calls().unwrap(), 1);
}
