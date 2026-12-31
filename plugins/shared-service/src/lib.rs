//! One observation of an explicitly configured shared task. No provider, key,
//! endpoint, local model, worker or external-I/O wait is created by this guest.
use landrive_plugin_sdk::{
    Capability, ContextualCapabilityHandler, DomainError, EmptyConfig, HandlerError, JsonLimits,
    PluginError, Processor, ProcessorBuildError, ProcessorBuilder,
    ai::{AiBindingOutcome, AiExecution, AiPoll, AiSelection},
    context::{HostError, InvocationContext, MAX_STREAM_CHUNK_BYTES},
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub const RUN: &str = "org.example.shared-service.run@1";
pub const TASK: &str = "org.example.shared-task@1";
#[derive(Debug)]
pub struct RunSharedTask;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub value: String,
    #[serde(default)]
    pub connection: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
}
#[derive(Debug, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Response {
    Completed {
        operation_id: String,
        value: String,
        execution: &'static str,
        config_revision: u64,
    },
    Pending {
        operation_id: String,
    },
    ResultUnknown {
        operation_id: String,
    },
}
#[derive(Debug)]
pub enum Error {
    NotConfigured,
    UnsupportedTask,
    Rejected,
}
impl DomainError for Error {
    fn code(&self) -> &'static str {
        match self {
            Self::NotConfigured => "not_configured",
            Self::UnsupportedTask => "unsupported_task",
            Self::Rejected => "rejected",
        }
    }
}
impl Capability for RunSharedTask {
    const ID: &'static str = RUN;
    type Request = Request;
    type Response = Response;
    type Error = Error;
}
struct SharedTask;
#[derive(Debug, Serialize)]
struct TaskRequest {
    value: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TaskResponse {
    value: String,
}
impl Capability for SharedTask {
    const ID: &'static str = TASK;
    type Request = TaskRequest;
    type Response = TaskResponse;
    type Error = ();
}
pub struct Client;
impl ContextualCapabilityHandler<RunSharedTask> for Client {
    type Config = EmptyConfig;
    fn invoke_contextual(
        &self,
        context: &InvocationContext<'_>,
        request: Request,
        _: EmptyConfig,
    ) -> Result<Response, HandlerError<Error>> {
        let client = context.ai()?;
        let binding = match client.bind::<SharedTask>(&AiSelection {
            connection: request.connection,
            model: request.model,
        })? {
            AiBindingOutcome::Ready(binding) => binding,
            AiBindingOutcome::NotConfigured => {
                return Err(HandlerError::Domain(Error::NotConfigured));
            }
            AiBindingOutcome::UnsupportedTask => {
                return Err(HandlerError::Domain(Error::UnsupportedTask));
            }
        };
        let mut task = binding.submit(&TaskRequest {
            value: request.value,
        })?;
        let operation_id = task.operation_id().to_owned();
        let response = match task.poll_once()? {
            AiPoll::Completed(result) => Response::Completed {
                operation_id,
                value: result.value,
                execution: match binding.info().execution {
                    AiExecution::Local => "local",
                    AiExecution::Remote => "remote",
                },
                config_revision: binding.info().config_revision,
            },
            AiPoll::Pending => Response::Pending { operation_id },
            AiPoll::ResultUnknown => Response::ResultUnknown { operation_id },
            AiPoll::Domain(_) => return Err(HandlerError::Domain(Error::Rejected)),
        };
        // Envelope candidate only. Pending/unknown is never a completed result.
        let bytes = serde_json::to_vec(&response).map_err(|_| HostError::ProtocolViolation)?;
        let mut output = context.output()?;
        for chunk in bytes.chunks(MAX_STREAM_CHUNK_BYTES) {
            output.append(chunk)?;
        }
        output.finish()?;
        Ok(response)
    }
}
/// # Errors
/// Rejects inconsistent authoring IDs/limits before any invocation.
pub fn processor() -> Result<Processor, ProcessorBuildError> {
    ProcessorBuilder::new()
        .contextual_capability::<RunSharedTask, _>(
            Client,
            JsonLimits {
                max_input_bytes: 4096,
                max_output_bytes: 4096,
            },
        )?
        .build()
}
/// # Errors
/// Preserves strict JSON, declared domain and original host failures.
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
landrive_plugin_sdk::export_managed_processor!(crate::process);
