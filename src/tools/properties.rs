use rmcp::schemars;
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListPropertiesParams {
    /// Show properties for file name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Show properties for file path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Get specific property count
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Return property count only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<bool>,
    /// Sort by count (default: name)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// Include occurrence counts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counts: Option<bool>,
    /// Output format: yaml, json, or tsv
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// Show properties for active file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ReadPropertyParams {
    /// Property name (required)
    pub name: String,
    /// File name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// File path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

