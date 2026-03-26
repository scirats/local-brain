use rmcp::schemars;
use serde::Deserialize;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListTemplatesParams {
    /// Return template count only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<bool>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ReadTemplateParams {
    /// Template name (required)
    pub name: String,
    /// Resolve template variables
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolve: Option<bool>,
    /// Title for variable resolution
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}
