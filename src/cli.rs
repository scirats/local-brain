use std::process::Stdio;
use tokio::process::Command;

pub struct ObsidianCli {
    vault: String,
}

impl ObsidianCli {
    pub fn new(vault: String) -> Self {
        Self { vault }
    }

    pub async fn exec(&self, command: &str, args: &[(&str, &str)]) -> Result<String, String> {
        self.run(command, args, &[]).await
    }

    pub async fn exec_flags(
        &self,
        command: &str,
        args: &[(&str, &str)],
        flags: &[&str],
    ) -> Result<String, String> {
        self.run(command, args, flags).await
    }

    async fn run(
        &self,
        command: &str,
        args: &[(&str, &str)],
        flags: &[&str],
    ) -> Result<String, String> {
        let mut cmd = Command::new("obsidian");
        cmd.arg(command);
        cmd.arg(format!("vault={}", self.vault));

        for (key, value) in args {
            if value.is_empty() {
                cmd.arg(*key);
            } else {
                cmd.arg(format!("{key}={value}"));
            }
        }

        for flag in flags {
            cmd.arg(*flag);
        }

        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        let output = cmd
            .output()
            .await
            .map_err(|e| format!("Failed to execute obsidian CLI: {e}"))?;

        if output.status.success() {
            String::from_utf8(output.stdout).map_err(|e| format!("Invalid UTF-8 in output: {e}"))
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            Err(format!(
                "Command failed (exit {}): {stderr}{stdout}",
                output.status
            ))
        }
    }
}
