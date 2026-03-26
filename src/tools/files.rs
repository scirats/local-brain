use rmcp::schemars;
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct FileTargetParams {
    /// File name (resolves like wikilinks)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Exact file path (e.g. folder/note.md)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListFilesParams {
    /// Filter by folder
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// Filter by extension
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ext: Option<String>,
    /// Return file count only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListFoldersParams {
    /// Filter by parent folder
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// Return folder count only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct OutlineParams {
    /// File name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// File path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Output format: tree, md, or json
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// Return heading count only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<bool>,
}
