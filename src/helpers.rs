use rmcp::model::{CallToolResult, Content};

pub fn success(output: String) -> CallToolResult {
    CallToolResult::success(vec![Content::text(output)])
}

pub fn error(msg: String) -> CallToolResult {
    CallToolResult::error(vec![Content::text(msg)])
}

pub fn to_result(result: Result<String, String>) -> CallToolResult {
    match result {
        Ok(output) => success(output),
        Err(e) => error(e),
    }
}

pub struct ArgsBuilder {
    args: Vec<(String, String)>,
    flags: Vec<String>,
}

impl ArgsBuilder {
    pub fn new() -> Self {
        Self {
            args: Vec::new(),
            flags: Vec::new(),
        }
    }

    pub fn opt(mut self, key: &str, value: &Option<String>) -> Self {
        if let Some(v) = value {
            self.args.push((key.to_string(), v.clone()));
        }
        self
    }

    pub fn opt_u32(mut self, key: &str, value: &Option<u32>) -> Self {
        if let Some(v) = value {
            self.args.push((key.to_string(), v.to_string()));
        }
        self
    }

    pub fn required(mut self, key: &str, value: &str) -> Self {
        self.args.push((key.to_string(), value.to_string()));
        self
    }

    pub fn flag(mut self, name: &str, value: &Option<bool>) -> Self {
        if value.unwrap_or(false) {
            self.flags.push(name.to_string());
        }
        self
    }

    pub fn args_refs(&self) -> Vec<(&str, &str)> {
        self.args
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect()
    }

    pub fn flags_refs(&self) -> Vec<&str> {
        self.flags.iter().map(|f| f.as_str()).collect()
    }
}
