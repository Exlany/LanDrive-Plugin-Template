//! Computes a bounded observation of an assigned input without creating a candidate.
use landrive_plugin_sdk::{
    Capability, ContextualCapabilityHandler, DomainError, EmptyConfig, HandlerError, JsonLimits,
    PluginError, Processor, ProcessorBuildError, ProcessorBuilder,
    context::{HostError, InvocationContext},
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub const OBSERVE: &str = "org.example.stream-inspect.observe@1";
const MAX_INPUT: u64 = 1024 * 1024;
#[derive(Debug)]
pub struct InspectStream;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub chunk_bytes: usize,
}
#[derive(Debug, Serialize)]
pub struct Response {
    pub byte_length: u64,
    pub blake3_256: String,
}
#[derive(Debug)]
pub struct InspectError;
impl DomainError for InspectError {
    fn code(&self) -> &'static str {
        "invalid_chunk"
    }
}
impl Capability for InspectStream {
    const ID: &'static str = OBSERVE;
    type Request = Request;
    type Response = Response;
    type Error = InspectError;
}
pub struct Inspector;
impl ContextualCapabilityHandler<InspectStream> for Inspector {
    type Config = EmptyConfig;
    fn invoke_contextual(
        &self,
        context: &InvocationContext<'_>,
        request: Request,
        _: EmptyConfig,
    ) -> Result<Response, HandlerError<InspectError>> {
        if !(1..=65536).contains(&request.chunk_bytes) {
            return Err(HandlerError::Domain(InspectError));
        }
        check_status(context)?;
        let mut input = context.input("main")?;
        let length = input.byte_length().ok_or(HostError::ProtocolViolation)?;
        if length > MAX_INPUT {
            return Err(HostError::ResourceExhausted.into());
        }
        let mut hasher = blake3::Hasher::new();
        let mut byte_length = 0u64;
        loop {
            let bytes = input.read(request.chunk_bytes)?;
            if bytes.is_empty() {
                break;
            }
            let chunk_length =
                u64::try_from(bytes.len()).map_err(|_| HostError::ProtocolViolation)?;
            byte_length = byte_length
                .checked_add(chunk_length)
                .ok_or(HostError::ProtocolViolation)?;
            if byte_length > length || byte_length > MAX_INPUT {
                return Err(HostError::ProtocolViolation.into());
            }
            hasher.update(&bytes);
        }
        if byte_length != length {
            return Err(HostError::ProtocolViolation.into());
        }
        check_status(context)?;
        Ok(Response {
            byte_length,
            blake3_256: hasher.finalize().to_hex().to_string(),
        })
    }
}
fn check_status(context: &InvocationContext<'_>) -> Result<(), HostError> {
    let status = context.status()?;
    if status.cancelled {
        return Err(HostError::Cancelled);
    }
    if status.remaining_milliseconds == 0 {
        return Err(HostError::DeadlineExceeded);
    }
    Ok(())
}
/// # Errors
/// Returns an authoring error for inconsistent IDs or limits.
pub fn processor() -> Result<Processor, ProcessorBuildError> {
    ProcessorBuilder::new()
        .contextual_capability::<InspectStream, _>(
            Inspector,
            JsonLimits {
                max_input_bytes: 4096,
                max_output_bytes: 4096,
            },
        )?
        .build()
}
/// # Errors
/// Returns strict JSON, domain or original host failure without source values.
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
landrive_plugin_sdk::export_observation_processor!(crate::process);
