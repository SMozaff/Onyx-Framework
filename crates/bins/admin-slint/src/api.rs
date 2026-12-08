use std::fmt::{self, Display, Formatter};

/// Display wrapper so existing URL format strings resolve the API origin at
/// runtime instead of embedding a production Worker URL in the binary.
#[derive(Clone, Copy)]
pub(crate) struct ApiBase;

impl Display for ApiBase {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&api_origin())
    }
}

pub(crate) const API_BASE: ApiBase = ApiBase;

pub(crate) fn api_origin() -> String {
    resolve_api_origin(
        std::env::var("ONYX_API_ORIGIN").ok().as_deref(),
        option_env!("ONYX_API_ORIGIN"),
    )
}

fn resolve_api_origin(runtime: Option<&str>, build: Option<&str>) -> String {
    runtime
        .filter(|origin| !origin.trim().is_empty())
        .or_else(|| build.filter(|origin| !origin.trim().is_empty()))
        .unwrap_or("https://onyx-framework.soheil-mozaffari.workers.dev")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::resolve_api_origin;

    #[test]
    fn runtime_api_origin_overrides_build_default() {
        assert_eq!(
            resolve_api_origin(Some("https://test.example"), Some("https://build.example")),
            "https://test.example"
        );
    }

    #[test]
    fn blank_runtime_api_origin_uses_build_default() {
        assert_eq!(
            resolve_api_origin(Some("  "), Some("https://build.example")),
            "https://build.example"
        );
    }

    #[test]
    fn missing_overrides_use_production_default_for_normal_builds() {
        assert_eq!(
            resolve_api_origin(None, None),
            "https://onyx-framework.soheil-mozaffari.workers.dev"
        );
    }
}
