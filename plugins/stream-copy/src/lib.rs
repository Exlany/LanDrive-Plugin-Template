//! Copies assigned bytes into one host-owned candidate, without paths or WASI.
use landrive_plugin_sdk::{
    Capability, ContextualCapabilityHandler, DomainError, EmptyConfig, HandlerError, JsonLimits,
    PluginError, Processor, ProcessorBuildError, ProcessorBuilder,
    context::{HostError, InvocationContext},
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub const COPY: &str = "org.example.stream-copy.copy@1";
#[derive(Debug)]
pub struct CopyStream;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub chunk_bytes: usize,
}
#[derive(Debug, Serialize)]
pub struct Response {
    pub byte_length: u64,
    pub sha256: String,
}
#[derive(Debug)]
pub struct CopyError;
impl DomainError for CopyError {
    fn code(&self) -> &'static str {
        "invalid_chunk"
    }
}
impl Capability for CopyStream {
    const ID: &'static str = COPY;
    type Request = Request;
    type Response = Response;
    type Error = CopyError;
}
pub struct Copier;
impl ContextualCapabilityHandler<CopyStream> for Copier {
    type Config = EmptyConfig;
    fn invoke_contextual(
        &self,
        context: &InvocationContext<'_>,
        request: Request,
        _: EmptyConfig,
    ) -> Result<Response, HandlerError<CopyError>> {
        if !(1..=65536).contains(&request.chunk_bytes) {
            return Err(HandlerError::Domain(CopyError));
        }
        context.status()?;
        let mut input = context.input("main")?;
        let mut output = context.output()?;
        loop {
            let bytes = input.read(request.chunk_bytes)?;
            if bytes.is_empty() {
                break;
            }
            output.append(&bytes)?;
        }
        let candidate = output.finish()?;
        let description = candidate.description();
        Ok(Response {
            byte_length: description.byte_length,
            sha256: description.sha256.clone(),
        })
    }
}
/// # Errors
/// Returns an authoring error for inconsistent IDs or limits.
pub fn processor() -> Result<Processor, ProcessorBuildError> {
    ProcessorBuilder::new()
        .contextual_capability::<CopyStream, _>(
            Copier,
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
landrive_plugin_sdk::export_managed_processor!(crate::process);
