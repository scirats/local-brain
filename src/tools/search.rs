use rmcp::schemars;
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SearchParams {
    /// Search query (required)
    pub query: String,
    /// Limit to folder
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Max files to return
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Return match count only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<bool>,
    /// Case sensitive search
    #[serde(rename = "case", skip_serializing_if = "Option::is_none")]
    pub case_sensitive: Option<bool>,
    /// Output format: text or json
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}
