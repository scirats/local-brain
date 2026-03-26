use std::sync::Arc;
use tokio::sync::Mutex;

use rmcp::{
    ErrorData as McpError, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    schemars, tool, tool_handler, tool_router,
};

use crate::cli::ObsidianCli;
use crate::helpers::{ArgsBuilder, success, to_result};
use crate::tools::{files::*, links::*, properties::*, search::*, tags::*, templates::*};

#[derive(Clone)]
pub struct Brain {
    cli: Arc<Mutex<ObsidianCli>>,
    tool_router: ToolRouter<Self>,
}

#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct ReadFilesParams {
    /// List of file paths to read (e.g. ["folder/note.md", "other.md"])
    pub paths: Vec<String>,
}

#[tool_router]
impl Brain {
    pub fn new(cli: ObsidianCli) -> Self {
        Self {
            cli: Arc::new(Mutex::new(cli)),
            tool_router: Self::tool_router(),
        }
    }

    // ── Files ────────────────────────────────────────────────────────────

    #[tool(
        name = "read_file",
        description = "Read a note's full content by name or path"
    )]
    async fn read_file(
        &self,
        Parameters(p): Parameters<FileTargetParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new().opt("file", &p.file).opt("path", &p.path);
        let r = self.cli.lock().await.exec("read", &ab.args_refs()).await;
        Ok(to_result(r))
    }

    #[tool(
        name = "read_files",
        description = "Read multiple notes at once. Returns all contents concatenated with file headers."
    )]
    async fn read_files(
        &self,
        Parameters(p): Parameters<ReadFilesParams>,
    ) -> Result<CallToolResult, McpError> {
        let cli = self.cli.lock().await;
        let mut output = String::new();
        for path in &p.paths {
            let args = [("path", path.as_str())];
            match cli.exec("read", &args).await {
                Ok(content) => {
                    output.push_str(&format!("── {} ──\n{}\n\n", path, content));
                }
                Err(e) => {
                    output.push_str(&format!("── {} ──\nError: {}\n\n", path, e));
                }
            }
        }
        Ok(success(output))
    }

    #[tool(
        name = "list_files",
        description = "List files in the vault, optionally filtered by folder or extension"
    )]
    async fn list_files(
        &self,
        Parameters(p): Parameters<ListFilesParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new()
            .opt("folder", &p.folder)
            .opt("ext", &p.ext)
            .flag("total", &p.total);
        let r = self
            .cli
            .lock()
            .await
            .exec_flags("files", &ab.args_refs(), &ab.flags_refs())
            .await;
        Ok(to_result(r))
    }

    #[tool(name = "list_folders", description = "List folders in the vault")]
    async fn list_folders(
        &self,
        Parameters(p): Parameters<ListFoldersParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new()
            .opt("folder", &p.folder)
            .flag("total", &p.total);
        let r = self
            .cli
            .lock()
            .await
            .exec_flags("folders", &ab.args_refs(), &ab.flags_refs())
            .await;
        Ok(to_result(r))
    }

    // ── Search ───────────────────────────────────────────────────────────

    #[tool(
        name = "search",
        description = "Search the vault for text. Returns matching file paths."
    )]
    async fn search_vault(
        &self,
        Parameters(p): Parameters<SearchParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new()
            .required("query", &p.query)
            .opt("path", &p.path)
            .opt_u32("limit", &p.limit)
            .flag("total", &p.total)
            .flag("case", &p.case_sensitive)
            .opt("format", &p.format);
        let r = self
            .cli
            .lock()
            .await
            .exec_flags("search", &ab.args_refs(), &ab.flags_refs())
            .await;
        Ok(to_result(r))
    }

    #[tool(
        name = "search_with_context",
        description = "Search the vault and return matching lines with surrounding context"
    )]
    async fn search_with_context(
        &self,
        Parameters(p): Parameters<SearchParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new()
            .required("query", &p.query)
            .opt("path", &p.path)
            .opt_u32("limit", &p.limit)
            .flag("case", &p.case_sensitive)
            .opt("format", &p.format);
        let r = self
            .cli
            .lock()
            .await
            .exec_flags("search:context", &ab.args_refs(), &ab.flags_refs())
            .await;
        Ok(to_result(r))
    }

    // ── Tags ─────────────────────────────────────────────────────────────

    #[tool(
        name = "tag_info",
        description = "Get tag info: which files use it and how many times"
    )]
    async fn tag_info(
        &self,
        Parameters(p): Parameters<TagInfoParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new()
            .required("name", &p.name)
            .flag("total", &p.total)
            .flag("verbose", &p.verbose);
        let r = self
            .cli
            .lock()
            .await
            .exec_flags("tag", &ab.args_refs(), &ab.flags_refs())
            .await;
        Ok(to_result(r))
    }

    #[tool(
        name = "list_tags",
        description = "List all tags in the vault with optional counts"
    )]
    async fn list_tags(
        &self,
        Parameters(p): Parameters<ListTagsParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new()
            .opt("file", &p.file)
            .opt("path", &p.path)
            .flag("total", &p.total)
            .flag("counts", &p.counts)
            .opt("sort", &p.sort)
            .opt("format", &p.format)
            .flag("active", &p.active);
        let r = self
            .cli
            .lock()
            .await
            .exec_flags("tags", &ab.args_refs(), &ab.flags_refs())
            .await;
        Ok(to_result(r))
    }

    // ── Properties ───────────────────────────────────────────────────────

    #[tool(
        name = "list_properties",
        description = "List properties (frontmatter keys) in the vault"
    )]
    async fn list_properties(
        &self,
        Parameters(p): Parameters<ListPropertiesParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new()
            .opt("file", &p.file)
            .opt("path", &p.path)
            .opt("name", &p.name)
            .flag("total", &p.total)
            .opt("sort", &p.sort)
            .flag("counts", &p.counts)
            .opt("format", &p.format)
            .flag("active", &p.active);
        let r = self
            .cli
            .lock()
            .await
            .exec_flags("properties", &ab.args_refs(), &ab.flags_refs())
            .await;
        Ok(to_result(r))
    }

    #[tool(
        name = "read_property",
        description = "Read a specific frontmatter property value from a file"
    )]
    async fn read_property(
        &self,
        Parameters(p): Parameters<ReadPropertyParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new()
            .required("name", &p.name)
            .opt("file", &p.file)
            .opt("path", &p.path);
        let r = self
            .cli
            .lock()
            .await
            .exec("property:read", &ab.args_refs())
            .await;
        Ok(to_result(r))
    }

    // ── Links ────────────────────────────────────────────────────────────

    #[tool(
        name = "list_links",
        description = "List outgoing links from a note (what it references)"
    )]
    async fn list_links(
        &self,
        Parameters(p): Parameters<ListLinksParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new()
            .opt("file", &p.file)
            .opt("path", &p.path)
            .flag("total", &p.total);
        let r = self
            .cli
            .lock()
            .await
            .exec_flags("links", &ab.args_refs(), &ab.flags_refs())
            .await;
        Ok(to_result(r))
    }

    #[tool(
        name = "list_backlinks",
        description = "List backlinks to a note (what references it)"
    )]
    async fn list_backlinks(
        &self,
        Parameters(p): Parameters<BacklinksParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new()
            .opt("file", &p.file)
            .opt("path", &p.path)
            .flag("counts", &p.counts)
            .flag("total", &p.total)
            .opt("format", &p.format);
        let r = self
            .cli
            .lock()
            .await
            .exec_flags("backlinks", &ab.args_refs(), &ab.flags_refs())
            .await;
        Ok(to_result(r))
    }

    // ── Templates ────────────────────────────────────────────────────────

    #[tool(name = "list_templates", description = "List available templates")]
    async fn list_templates(
        &self,
        Parameters(p): Parameters<ListTemplatesParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new().flag("total", &p.total);
        let r = self
            .cli
            .lock()
            .await
            .exec_flags("templates", &ab.args_refs(), &ab.flags_refs())
            .await;
        Ok(to_result(r))
    }

    #[tool(name = "read_template", description = "Read template content")]
    async fn read_template(
        &self,
        Parameters(p): Parameters<ReadTemplateParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new()
            .required("name", &p.name)
            .flag("resolve", &p.resolve)
            .opt("title", &p.title);
        let r = self
            .cli
            .lock()
            .await
            .exec_flags("template:read", &ab.args_refs(), &ab.flags_refs())
            .await;
        Ok(to_result(r))
    }

    // ── Outline ──────────────────────────────────────────────────────────

    #[tool(
        name = "outline",
        description = "Show headings structure of a note — useful to understand its content before reading"
    )]
    async fn outline(
        &self,
        Parameters(p): Parameters<OutlineParams>,
    ) -> Result<CallToolResult, McpError> {
        let ab = ArgsBuilder::new()
            .opt("file", &p.file)
            .opt("path", &p.path)
            .opt("format", &p.format)
            .flag("total", &p.total);
        let r = self
            .cli
            .lock()
            .await
            .exec_flags("outline", &ab.args_refs(), &ab.flags_refs())
            .await;
        Ok(to_result(r))
    }
}

// -- ServerHandler ---------------------------------------------------------

#[tool_handler]
impl ServerHandler for Brain {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("brain", env!("CARGO_PKG_VERSION")))
            .with_instructions(
                "This vault is the user's brain — their central knowledge base. It contains \
                 skills, patterns, conventions, tools, documentation, preferences, and everything \
                 the user knows. It is the FIRST and PRIMARY source of truth for ALL tasks.\n\n\
                 MANDATORY WORKFLOW — follow this for EVERY task, no exceptions:\n\
                 1. ALWAYS search this vault FIRST before doing anything else. Use 'search' and \
                    'search_with_context' with keywords related to the task. Use 'list_tags' and \
                    'list_folders' to discover relevant categories.\n\
                 2. Read the matching notes with 'read_file' or 'read_files'.\n\
                 3. IF the vault fully covers what you need → apply it exactly as documented.\n\
                 4. IF the vault partially covers it → use it as the base and complement with \
                    your own knowledge. The vault content takes priority over defaults.\n\
                 5. ONLY IF the vault has nothing relevant → proceed with your own knowledge.\n\n\
                 This vault is READ-ONLY. Never suggest modifying it."
                    .to_string(),
            )
    }
}
