use rmcp::schemars;
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct TagInfoParams {
    /// Tag name (required)
    pub name: String,
    /// Return occurrence count only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<bool>,
    /// Include file list and count
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verbose: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListTagsParams {
    /// Filter by file name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Filter by file path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Return tag count only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<bool>,
    /// Include tag counts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counts: Option<bool>,
    /// Sort by count (default: name)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// Output format: json, tsv, or csv
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// Show tags for active file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}
