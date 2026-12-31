//! Pure example: computes a candidate title; never renames a file.
use landrive_plugin_sdk::{
    Capability, CapabilityHandler, DomainError, JsonLimits, PluginError, invoke_json,
};
use serde::{Deserialize, Serialize};

#[derive(Debug)]
pub struct NormalizeTitle;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub title: String,
}
#[derive(Debug, PartialEq, Serialize)]
pub struct Response {
    pub title: String,
}
#[derive(Debug, PartialEq)]
pub enum NormalizeError {
    Empty,
    TooLong,
}
impl DomainError for NormalizeError {
    fn code(&self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::TooLong => "too_long",
        }
    }
}
impl Capability for NormalizeTitle {
    const ID: &'static str = "org.example.title.normalize@1";
    type Request = Request;
    type Response = Response;
    type Error = NormalizeError;
}
pub struct TitleNormalizer;
impl CapabilityHandler<NormalizeTitle> for TitleNormalizer {
    fn invoke(&self, request: Request) -> Result<Response, NormalizeError> {
        if request.title.len() > 1024 {
            return Err(NormalizeError::TooLong);
        }
        let title = request.title.trim();
        if title.is_empty() {
            return Err(NormalizeError::Empty);
        }
        Ok(Response {
            title: title.to_owned(),
        })
    }
}

/// Used by native contract tests and the generated guest export alike.
///
/// # Errors
/// Returns stable boundary/domain codes; no logging or persistent side effects.
pub fn process(capability: &str, request: &[u8], config: &[u8]) -> Result<Vec<u8>, PluginError> {
    invoke_json::<NormalizeTitle, _>(
        &TitleNormalizer,
        capability,
        request,
        config,
        JsonLimits {
            max_input_bytes: 4096,
            max_output_bytes: 4096,
        },
    )
}

#[cfg(feature = "component")]
landrive_plugin_sdk::export_processor!(crate::process);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalizes_the_same_fixture_as_native_and_guest_entrypoints() {
        let output = process(
            NormalizeTitle::ID,
            include_bytes!("../fixtures/input.json"),
            b"{}",
        )
        .unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&output).unwrap(),
            serde_json::from_slice::<serde_json::Value>(include_bytes!(
                "../fixtures/expected.json"
            ))
            .unwrap()
        );
        assert_eq!(
            TitleNormalizer.invoke(Request {
                title: "  片名：第二章  ".into()
            }),
            Ok(Response {
                title: "片名：第二章".into()
            })
        );
    }
    #[test]
    fn preserves_domain_failure_and_utf8_byte_budget() {
        for (title, code) in [(" \n ".to_owned(), "empty"), ("字".repeat(342), "too_long")] {
            let input = serde_json::to_vec(&serde_json::json!({"title": title})).unwrap();
            assert_eq!(
                process(NormalizeTitle::ID, &input, b"{}"),
                Err(PluginError::Domain(code.into()))
            );
        }
    }
    #[test]
    fn refuses_ambiguous_input_config_and_wrong_capability() {
        assert_eq!(
            process(NormalizeTitle::ID, br#"["a"]"#, b"{}"),
            Err(PluginError::InvalidInput)
        );
        assert_eq!(
            process(NormalizeTitle::ID, br#"{"title":"a","title":"b"}"#, b"{}"),
            Err(PluginError::InvalidInput)
        );
        assert_eq!(
            process(
                NormalizeTitle::ID,
                br#"{"title":"a"}"#,
                br#"{"network":true}"#
            ),
            Err(PluginError::InvalidConfig)
        );
        assert_eq!(
            process("org.example.other@1", b"{}", b"{}"),
            Err(PluginError::UnsupportedCapability)
        );
    }
}
