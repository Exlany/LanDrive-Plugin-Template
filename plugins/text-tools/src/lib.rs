//! Two typed capabilities, one immutable dispatcher and ordinary configuration.
use landrive_plugin_sdk::{
    Capability, ConfiguredCapabilityHandler, DomainError, JsonLimits, PluginError, Processor,
    ProcessorBuildError, ProcessorBuilder,
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub const NORMALIZE: &str = "org.example.text-tools.normalize@1";
pub const UPPERCASE: &str = "org.example.text-tools.uppercase@1";
const LIMITS: JsonLimits = JsonLimits {
    max_input_bytes: 4096,
    max_output_bytes: 4096,
};

#[derive(Debug)]
pub struct NormalizeTitle;
#[derive(Debug)]
pub struct UppercaseTitle;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub title: String,
}
#[derive(Debug, PartialEq, Serialize)]
pub struct Response {
    pub title: String,
}
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextConfig {
    #[serde(default)]
    pub collapse_whitespace: bool,
}
#[derive(Debug, PartialEq)]
pub enum TextError {
    Empty,
    TooLong,
}
impl DomainError for TextError {
    fn code(&self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::TooLong => "too_long",
        }
    }
}
impl Capability for NormalizeTitle {
    const ID: &'static str = NORMALIZE;
    type Request = Request;
    type Response = Response;
    type Error = TextError;
}
impl Capability for UppercaseTitle {
    const ID: &'static str = UPPERCASE;
    type Request = Request;
    type Response = Response;
    type Error = TextError;
}
pub struct TextTools;
impl ConfiguredCapabilityHandler<NormalizeTitle> for TextTools {
    type Config = TextConfig;
    fn invoke_configured(
        &self,
        request: Request,
        config: TextConfig,
    ) -> Result<Response, TextError> {
        transform(request, config, false)
    }
}
impl ConfiguredCapabilityHandler<UppercaseTitle> for TextTools {
    type Config = TextConfig;
    fn invoke_configured(
        &self,
        request: Request,
        config: TextConfig,
    ) -> Result<Response, TextError> {
        transform(request, config, true)
    }
}
fn transform(request: Request, config: TextConfig, uppercase: bool) -> Result<Response, TextError> {
    if request.title.len() > 1024 {
        return Err(TextError::TooLong);
    }
    let title = request.title.trim();
    if title.is_empty() {
        return Err(TextError::Empty);
    }
    let title = if config.collapse_whitespace {
        title.split_whitespace().collect::<Vec<_>>().join(" ")
    } else {
        title.to_owned()
    };
    Ok(Response {
        title: if uppercase {
            title.to_uppercase()
        } else {
            title
        },
    })
}

/// Builds all declared handlers. TestKit checks the full manifest coverage.
///
/// # Errors
/// Returns an authoring error if IDs, limits or registrations are inconsistent.
pub fn processor() -> Result<Processor, ProcessorBuildError> {
    ProcessorBuilder::new()
        .configured_capability::<NormalizeTitle, _>(TextTools, LIMITS)?
        .configured_capability::<UppercaseTitle, _>(TextTools, LIMITS)?
        .build()
}

/// The same borrowed JSON entrypoint serves native tests and component exports.
///
/// # Errors
/// Returns only stable boundary/domain failures, without source text.
pub fn process(capability: &str, request: &[u8], config: &[u8]) -> Result<Vec<u8>, PluginError> {
    static PROCESSOR: OnceLock<Result<Processor, ProcessorBuildError>> = OnceLock::new();
    PROCESSOR
        .get_or_init(processor)
        .as_ref()
        .map_err(|_| PluginError::Failed)?
        .invoke(capability, request, config)
}

#[cfg(feature = "component")]
landrive_plugin_sdk::export_processor!(crate::process);
