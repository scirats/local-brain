use rmcp::schemars;
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListLinksParams {
    /// File name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// File path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Return link count only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct BacklinksParams {
    /// Target file name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Target file path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Include link counts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counts: Option<bool>,
    /// Return backlink count only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<bool>,
    /// Output format: json, tsv, or csv
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
}
