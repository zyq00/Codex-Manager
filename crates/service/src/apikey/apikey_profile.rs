pub(crate) const CLIENT_CODEX: &str = "codex";
pub(crate) const PROTOCOL_OPENAI_COMPAT: &str = "openai_compat";
pub(crate) const PROTOCOL_ANTHROPIC_NATIVE: &str = "anthropic_native";
pub(crate) const PROTOCOL_GEMINI_NATIVE: &str = "gemini_native";
pub(crate) const AUTH_BEARER: &str = "authorization_bearer";
pub(crate) const AUTH_X_API_KEY: &str = "x_api_key";
pub(crate) const ROTATION_ACCOUNT: &str = "account_rotation";
pub(crate) const ROTATION_AGGREGATE_API: &str = "aggregate_api_rotation";
pub(crate) const ROTATION_ACCOUNT_AGGREGATE_API: &str = "account_aggregate_api_rotation";
pub(crate) const ROTATION_HYBRID_PREFER_ACCOUNT: &str = "hybrid_prefer_account_rotation";
pub(crate) const ROTATION_HYBRID_PREFER_AGGREGATE_API: &str =
    "hybrid_prefer_aggregate_api_rotation";
pub(crate) const ROTATION_HYBRID_BALANCED: &str = "hybrid_balanced_rotation";

fn normalize_key(value: &str) -> String {
    value.trim().to_ascii_lowercase().replace('-', "_")
}

pub(crate) fn is_anthropic_request_path(path: &str) -> bool {
    path == "/v1/messages" || path.starts_with("/v1/messages/") || path.starts_with("/v1/messages?")
}

fn normalized_request_path(path: &str) -> &str {
    path.split('?').next().unwrap_or(path)
}

fn is_gemini_internal_generate_content_request_path(path: &str) -> bool {
    matches!(
        normalized_request_path(path),
        "/v1internal:generateContent" | "/v1internal:streamGenerateContent"
    )
}

pub(crate) fn is_gemini_generate_content_request_path(path: &str) -> bool {
    let normalized = normalized_request_path(path);
    if is_gemini_internal_generate_content_request_path(normalized) {
        return true;
    }
    ["/v1/models/", "/v1beta/models/", "/v1alpha/models/"]
        .iter()
        .any(|prefix| {
            normalized.starts_with(prefix)
                && (normalized.contains(":generateContent")
                    || normalized.contains(":streamGenerateContent"))
        })
}

pub(crate) fn is_gemini_count_tokens_request_path(path: &str) -> bool {
    let normalized = normalized_request_path(path);
    if normalized == "/v1internal:countTokens" {
        return true;
    }
    ["/v1/models/", "/v1beta/models/", "/v1alpha/models/"]
        .iter()
        .any(|prefix| normalized.starts_with(prefix) && normalized.contains(":countTokens"))
}

pub(crate) fn is_gemini_request_path(path: &str) -> bool {
    is_gemini_generate_content_request_path(path) || is_gemini_count_tokens_request_path(path)
}

pub(crate) fn resolve_gateway_protocol_type(protocol_type: &str, path: &str) -> &'static str {
    match normalize_key(protocol_type).as_str() {
        _ if is_gemini_request_path(path) => PROTOCOL_GEMINI_NATIVE,
        _ if is_anthropic_request_path(path) => PROTOCOL_ANTHROPIC_NATIVE,
        _ => PROTOCOL_OPENAI_COMPAT,
    }
}

pub(crate) fn normalize_protocol_type(value: Option<String>) -> Result<String, String> {
    match value {
        Some(raw) => match normalize_key(&raw).as_str() {
            "openai" | "openai_compat" => Ok(PROTOCOL_OPENAI_COMPAT.to_string()),
            "anthropic" | "anthropic_native" => Ok(PROTOCOL_ANTHROPIC_NATIVE.to_string()),
            "gemini" | "gemini_native" => Ok(PROTOCOL_GEMINI_NATIVE.to_string()),
            other => Err(format!("unsupported protocol type: {other}")),
        },
        None => Ok(PROTOCOL_OPENAI_COMPAT.to_string()),
    }
}

pub(crate) fn profile_from_protocol(
    protocol_type: &str,
) -> Result<(String, String, String), String> {
    let protocol = normalize_protocol_type(Some(protocol_type.to_string()))?;
    let auth_scheme = if protocol == PROTOCOL_ANTHROPIC_NATIVE {
        AUTH_X_API_KEY.to_string()
    } else {
        AUTH_BEARER.to_string()
    };
    Ok((CLIENT_CODEX.to_string(), protocol, auth_scheme))
}

pub(crate) fn normalize_rotation_strategy(value: Option<String>) -> Result<String, String> {
    match value {
        Some(raw) => match normalize_key(&raw).as_str() {
            "account" | "account_rotation" | "account_rotate" | "账号轮转" => {
                Ok(ROTATION_ACCOUNT.to_string())
            }
            "aggregateapi"
            | "aggregate_api"
            | "aggregate_api_rotation"
            | "aggregateapirotation"
            | "聚合api"
            | "聚合api轮转" => Ok(ROTATION_AGGREGATE_API.to_string()),
            "accountaggregateapi"
            | "account_aggregate_api"
            | "account_aggregate_api_rotation"
            | "账号聚合api轮转"
            | "账号+聚合api轮转" => Ok(ROTATION_ACCOUNT_AGGREGATE_API.to_string()),
            "hybrid_prefer_account"
            | "hybrid_prefer_account_rotation"
            | "混合_优先账号池"
            | "混合_优先账号轮转"
            | "混合-优先账号池"
            | "混合-优先账号轮转" => Ok(ROTATION_HYBRID_PREFER_ACCOUNT.to_string()),
            "hybrid_prefer_aggregate_api"
            | "hybrid_prefer_aggregate_api_rotation"
            | "混合_优先api聚合"
            | "混合_优先聚合api"
            | "混合-优先api聚合"
            | "混合-优先聚合api" => Ok(ROTATION_HYBRID_PREFER_AGGREGATE_API.to_string()),
            "hybrid_balanced"
            | "hybrid_balanced_rotation"
            | "混合_均衡模式"
            | "混合-均衡模式" => Ok(ROTATION_HYBRID_BALANCED.to_string()),
            other => Err(format!("unsupported rotation strategy: {other}")),
        },
        None => Ok(ROTATION_ACCOUNT.to_string()),
    }
}

pub(crate) fn normalize_upstream_base_url(value: Option<String>) -> Result<Option<String>, String> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let trimmed = raw.trim().trim_end_matches('/').to_string();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let parsed =
        reqwest::Url::parse(trimmed.as_str()).map_err(|_| "invalid upstreamBaseUrl".to_string())?;
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err("invalid upstreamBaseUrl scheme".to_string());
    }
    Ok(Some(trimmed))
}

pub(crate) fn normalize_static_headers_json(
    value: Option<String>,
) -> Result<Option<String>, String> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let parsed: serde_json::Value = serde_json::from_str(trimmed)
        .map_err(|_| "invalid staticHeadersJson: must be a JSON object".to_string())?;
    let obj = parsed
        .as_object()
        .ok_or_else(|| "invalid staticHeadersJson: must be a JSON object".to_string())?;
    for (name, value) in obj {
        if name.trim().is_empty() {
            return Err("invalid staticHeadersJson: header name is empty".to_string());
        }
        if !value.is_string() {
            return Err(format!(
                "invalid staticHeadersJson: header {name} value must be string"
            ));
        }
    }
    Ok(Some(trimmed.to_string()))
}

#[cfg(test)]
mod tests {
    use super::{
        is_anthropic_request_path, is_gemini_count_tokens_request_path,
        is_gemini_generate_content_request_path, normalize_protocol_type,
        normalize_rotation_strategy, resolve_gateway_protocol_type, PROTOCOL_ANTHROPIC_NATIVE,
        PROTOCOL_GEMINI_NATIVE, PROTOCOL_OPENAI_COMPAT, ROTATION_ACCOUNT,
        ROTATION_AGGREGATE_API, ROTATION_HYBRID_BALANCED, ROTATION_HYBRID_PREFER_ACCOUNT,
        ROTATION_HYBRID_PREFER_AGGREGATE_API,
    };

    #[test]
    fn wildcard_protocol_routes_messages_path_to_anthropic() {
        assert!(is_anthropic_request_path("/v1/messages"));
        assert_eq!(
            resolve_gateway_protocol_type(PROTOCOL_OPENAI_COMPAT, "/v1/messages"),
            PROTOCOL_ANTHROPIC_NATIVE
        );
    }

    #[test]
    fn wildcard_protocol_routes_responses_path_to_openai() {
        assert_eq!(
            resolve_gateway_protocol_type(PROTOCOL_ANTHROPIC_NATIVE, "/v1/responses"),
            PROTOCOL_OPENAI_COMPAT
        );
    }

    #[test]
    fn wildcard_protocol_routes_gemini_generate_content_path_to_gemini() {
        assert!(is_gemini_generate_content_request_path(
            "/v1beta/models/gemini-2.5-pro:generateContent"
        ));
        assert_eq!(
            resolve_gateway_protocol_type(
                PROTOCOL_OPENAI_COMPAT,
                "/v1beta/models/gemini-2.5-pro:generateContent"
            ),
            PROTOCOL_GEMINI_NATIVE
        );
    }

    #[test]
    fn wildcard_protocol_routes_gemini_count_tokens_path_to_gemini() {
        assert!(is_gemini_count_tokens_request_path(
            "/v1beta/models/gemini-2.5-pro:countTokens?alt=json"
        ));
        assert_eq!(
            resolve_gateway_protocol_type(
                PROTOCOL_OPENAI_COMPAT,
                "/v1beta/models/gemini-2.5-pro:countTokens?alt=json"
            ),
            PROTOCOL_GEMINI_NATIVE
        );
    }

    #[test]
    fn wildcard_protocol_routes_gemini_cli_internal_generate_content_path_to_gemini() {
        assert!(is_gemini_generate_content_request_path(
            "/v1internal:streamGenerateContent?alt=sse"
        ));
        assert_eq!(
            resolve_gateway_protocol_type(
                PROTOCOL_OPENAI_COMPAT,
                "/v1internal:streamGenerateContent?alt=sse"
            ),
            PROTOCOL_GEMINI_NATIVE
        );
    }

    #[test]
    fn wildcard_protocol_routes_gemini_cli_internal_count_tokens_path_to_gemini() {
        assert!(is_gemini_count_tokens_request_path("/v1internal:countTokens"));
        assert_eq!(
            resolve_gateway_protocol_type(PROTOCOL_OPENAI_COMPAT, "/v1internal:countTokens"),
            PROTOCOL_GEMINI_NATIVE
        );
    }

    #[test]
    fn removed_azure_protocol_falls_back_to_wildcard_routing() {
        assert_eq!(
            resolve_gateway_protocol_type("azure_openai", "/v1/messages"),
            PROTOCOL_ANTHROPIC_NATIVE
        );
        assert_eq!(
            resolve_gateway_protocol_type("azure_openai", "/v1/responses"),
            PROTOCOL_OPENAI_COMPAT
        );
    }

    #[test]
    fn removed_azure_protocol_is_rejected_for_profile_configuration() {
        let err = normalize_protocol_type(Some("azure_openai".to_string()))
            .expect_err("azure profile protocol should be rejected");
        assert!(err.contains("unsupported protocol type: azure_openai"));
    }

    #[test]
    fn rotation_strategy_normalizes_hybrid_aliases() {
        assert_eq!(
            normalize_rotation_strategy(Some("account_rotation".to_string())).unwrap(),
            ROTATION_ACCOUNT
        );
        assert_eq!(
            normalize_rotation_strategy(Some("aggregate_api_rotation".to_string())).unwrap(),
            ROTATION_AGGREGATE_API
        );
        assert_eq!(
            normalize_rotation_strategy(Some("混合-优先账号池".to_string())).unwrap(),
            ROTATION_HYBRID_PREFER_ACCOUNT
        );
        assert_eq!(
            normalize_rotation_strategy(Some("混合-优先API聚合".to_string())).unwrap(),
            ROTATION_HYBRID_PREFER_AGGREGATE_API
        );
        assert_eq!(
            normalize_rotation_strategy(Some("混合-均衡模式".to_string())).unwrap(),
            ROTATION_HYBRID_BALANCED
        );
    }
}
