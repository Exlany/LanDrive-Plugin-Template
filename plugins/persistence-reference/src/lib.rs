//! A reference consumer of the original host's persistence owner. It never
//! chooses a namespace, creates an operation ID, retries or publishes Files.
use landrive_plugin_sdk::{
    Capability, ContextualCapabilityHandler, EmptyConfig, HandlerError, JsonLimits, PluginError,
    Processor, ProcessorBuildError, ProcessorBuilder,
    context::{HostError, InvocationContext},
    persistence::{
        AttemptRejection, CacheValue, DefinitionReference, MAX_PERSISTENCE_FRAME_BYTES,
        RecordCommand, RecordExecuteResult, RecordKey, RecordQuery, RecordQueryRow, RecordStatus,
        RecordTerminal,
    },
};
use serde::{Deserialize, Serialize};
use std::{convert::Infallible, sync::OnceLock};

/// Exact reference capability; the selected feature is `run`.
pub const RUN: &str = "org.example.persistence-reference.run@1";
/// A read-only consumer of the same typed declaration and record owner.
pub const QUERY: &str = "org.example.persistence-reference.query@1";

/// The shared query is encoded once with its complete closed neutral codec.
/// This string envelope keeps the example's public JSON schema finite while
/// supporting the full bounded AST and opaque live-keyset continuation.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QueryRequest {
    /// A complete `RecordQuery` JSON frame, not SQL or authority.
    pub query_json: String,
}
impl std::fmt::Debug for QueryRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("QueryRequest(..)")
    }
}
/// Guest observation only, after the SDK correlates the original typed page.
#[derive(Serialize)]
pub struct QueryResponse {
    /// Current projected rows; values keep the canonical record codec.
    pub rows: Vec<RecordQueryRow>,
    /// Empty when finished; otherwise the original opaque live-keyset cursor.
    pub cursor_json: String,
    /// Actual bounded live rows considered by the original owner.
    pub examined: u32,
}
impl std::fmt::Debug for QueryResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("QueryResponse(..)")
    }
}
/// Read-only query capability; it shares the existing `run` feature.
#[derive(Debug)]
pub struct PersistenceQuery;
impl Capability for PersistenceQuery {
    const ID: &'static str = QUERY;
    type Request = QueryRequest;
    type Response = QueryResponse;
    type Error = Infallible;
}
/// Caller-saved original command and explicitly rebuildable synthetic input.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Preserved complete command; this guest never replaces its ID or values.
    pub command: RecordCommand,
    /// Explicit synthetic bytes, encoded by the canonical bounded value codec.
    pub cache_input: CacheValue,
    /// Performs a current-authorized status lookup, with no execute or cache write.
    pub observe_only: bool,
}
impl std::fmt::Debug for Request {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Request").finish_non_exhaustive()
    }
}
/// Guest observation only; the original owner separately resolves real receipts.
#[derive(Debug, Serialize)]
pub struct Response {
    /// Unchanged original operation reference.
    pub operation_id: String,
    /// One exact observation; unknown and not-observed never mean safe retry.
    pub state: &'static str,
    /// `not_checked`, `hit` or `stored` for the rebuildable cache only.
    pub cache_state: &'static str,
    /// Empty outside an explicit pre-admission attempt rejection.
    pub rejection: &'static str,
}
/// Reference persistence contract, independent of a native/guest implementation.
#[derive(Debug)]
pub struct PersistenceReference;
impl Capability for PersistenceReference {
    const ID: &'static str = RUN;
    type Request = Request;
    type Response = Response;
    type Error = Infallible;
}
/// Returns the exact fixed record definition, not a namespace or grant.
pub fn record_definition() -> DefinitionReference {
    DefinitionReference {
        definition: "reference.record".into(),
        schema_major: 1,
        schema_revision: 1,
    }
}
/// Returns the exact distinct rebuildable cache definition.
pub fn cache_definition() -> DefinitionReference {
    DefinitionReference {
        definition: "reference.cache".into(),
        schema_major: 1,
        schema_revision: 1,
    }
}
struct Reference;
struct QueryReference;
impl ContextualCapabilityHandler<PersistenceQuery> for QueryReference {
    type Config = EmptyConfig;
    fn invoke_contextual(
        &self,
        context: &InvocationContext<'_>,
        request: QueryRequest,
        _: EmptyConfig,
    ) -> Result<QueryResponse, HandlerError<Infallible>> {
        let query = RecordQuery::decode(request.query_json.as_bytes())
            .map_err(|_| HostError::InvalidRequest)?;
        let persistence = context.persistence()?;
        let records = persistence
            .records(&record_definition())
            .map_err(HostError::from)?;
        let page = records.query(&query).map_err(HostError::from)?;
        let cursor_json = match page.next_cursor {
            Some(cursor) => {
                serde_json::to_string(&cursor).map_err(|_| HostError::ProtocolViolation)?
            }
            None => String::new(),
        };
        if cursor_json.len() > MAX_PERSISTENCE_FRAME_BYTES {
            return Err(HostError::ResourceExhausted.into());
        }
        Ok(QueryResponse {
            rows: page.rows,
            cursor_json,
            examined: page.examined,
        })
    }
}
impl ContextualCapabilityHandler<PersistenceReference> for Reference {
    type Config = EmptyConfig;
    fn invoke_contextual(
        &self,
        context: &InvocationContext<'_>,
        request: Request,
        _: EmptyConfig,
    ) -> Result<Response, HandlerError<Infallible>> {
        request
            .command
            .validate_p1()
            .map_err(|_| HostError::InvalidRequest)?;
        let persistence = context.persistence()?;
        let records = persistence
            .records(&record_definition())
            .map_err(HostError::from)?;
        let mut response = Response {
            operation_id: request.command.operation_id.to_hex(),
            state: "not_observed",
            cache_state: "not_checked",
            rejection: "",
        };
        if request.observe_only {
            response.state = match records.status(&request.command).map_err(HostError::from)? {
                RecordStatus::Observed { receipt } => terminal(&receipt.terminal),
                RecordStatus::NotObserved {} => "not_observed",
            };
            return Ok(response);
        }
        let digest = blake3::derive_key(
            "landrive.plugin-persistence.reference-cache.v1",
            request.cache_input.as_bytes(),
        );
        let key = RecordKey::parse(blake3::Hash::from(digest).to_hex().to_string())
            .map_err(|_| HostError::InvalidRequest)?;
        let expected = CacheValue::new(digest.to_vec()).map_err(|_| HostError::InvalidRequest)?;
        let cache = persistence
            .cache(&cache_definition())
            .map_err(HostError::from)?;
        if cache.get(&key).map_err(HostError::from)?.as_ref() == Some(&expected) {
            response.cache_state = "hit";
        } else {
            cache.put(&key, &expected).map_err(HostError::from)?;
            response.cache_state = "stored";
        }
        match records.execute(&request.command).map_err(HostError::from)? {
            RecordExecuteResult::Observed { receipt } => {
                #[cfg(all(target_arch = "wasm32", feature = "trap-after-commit"))]
                if matches!(&receipt.terminal, RecordTerminal::Committed { .. }) {
                    panic!("explicit persistence conformance trap after commit");
                }
                response.state = terminal(&receipt.terminal)
            }
            RecordExecuteResult::OutcomeUnknown { .. } => response.state = "outcome_unknown",
            RecordExecuteResult::AttemptRejectedBeforeAdmission { reason } => {
                response.state = "attempt_rejected";
                response.rejection = rejection(reason);
            }
        }
        Ok(response)
    }
}
fn terminal(value: &RecordTerminal) -> &'static str {
    match value {
        RecordTerminal::Committed { .. } => "committed",
        RecordTerminal::Conflict {} => "conflict",
    }
}
fn rejection(value: AttemptRejection) -> &'static str {
    match value {
        AttemptRejection::PermissionDenied => "permission_denied",
        AttemptRejection::InvalidCommand => "invalid_command",
        AttemptRejection::DefinitionChanged => "definition_changed",
        AttemptRejection::OperationIntentMismatch => "operation_intent_mismatch",
        AttemptRejection::ResourceExhausted => "resource_exhausted",
        AttemptRejection::Cancelled => "cancelled",
        AttemptRejection::DeadlineExceeded => "deadline_exceeded",
    }
}
/// Builds the same typed dispatcher consumed by the native and Wasm entrypoints.
/// # Errors
/// Rejects inconsistent registration or limits before invoking a handler.
pub fn processor() -> Result<Processor, ProcessorBuildError> {
    ProcessorBuilder::new()
        .contextual_capability::<PersistenceReference, _>(
            Reference,
            JsonLimits {
                max_input_bytes: 65536,
                max_output_bytes: 4096,
            },
        )?
        .contextual_capability::<PersistenceQuery, _>(
            QueryReference,
            JsonLimits {
                max_input_bytes: 65536,
                max_output_bytes: 65536,
            },
        )?
        .build()
}
/// Executes one explicit call; failure never undoes an admitted host command.
/// # Errors
/// Preserves strict input/config failures and original stable host failures.
pub fn process(
    context: &InvocationContext<'_>,
    capability: &str,
    request: &[u8],
    config: &[u8],
) -> Result<Vec<u8>, PluginError> {
    static PROCESSOR: OnceLock<Result<Processor, ProcessorBuildError>> = OnceLock::new();
    PROCESSOR
        .get_or_init(processor)
        .as_ref()
        .map_err(|_| HostError::ProtocolViolation)?
        .invoke_with_context(context, capability, request, config)
}
#[cfg(feature = "component")]
landrive_plugin_sdk::export_persistence_processor!(crate::process);
