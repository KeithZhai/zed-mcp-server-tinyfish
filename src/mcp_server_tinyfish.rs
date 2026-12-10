use schemars::JsonSchema;
use serde::Deserialize;

use zed::settings::ContextServerSettings;
use zed_extension_api::{
    self as zed, serde_json, Command, ContextServerConfiguration, ContextServerId, Project, Result,
};

const MCP_REMOTE_PACKAGE: &str = "mcp-remote";
const MCP_REMOTE_VERSION: &str = "latest";
const MCP_URL: &str = "https://agent.tinyfish.ai/mcp";
const API_KEY_ENV: &str = "TINYFISH_API_KEY";

struct TinyFishModelContextExtension;

#[derive(Debug, Default, Deserialize, JsonSchema)]
struct TinyFishContextServerSettings {
    /// Optional TinyFish API key from https://agent.tinyfish.ai/api-keys.
    /// Leave it empty to sign in with your TinyFish account in the browser (OAuth).
    #[serde(default)]
    tinyfish_api_key: Option<String>,
}

impl zed::Extension for TinyFishModelContextExtension {
    fn new() -> Self {
        Self
    }

    fn context_server_command(
        &mut self,
        _context_server_id: &ContextServerId,
        project: &Project,
    ) -> Result<Command> {
        let version = zed::npm_package_installed_version(MCP_REMOTE_PACKAGE)?;
        if version.is_none() {
            zed::npm_install_package(MCP_REMOTE_PACKAGE, MCP_REMOTE_VERSION)?;
        }

        let settings = ContextServerSettings::for_project("mcp-server-tinyfish", project)?;
        let settings: TinyFishContextServerSettings = settings
            .settings
            .map(|v| serde_json::from_value(v).map_err(|e| e.to_string()))
            .transpose()?
            .unwrap_or_default();

        let command = if cfg!(target_os = "windows") {
            "node_modules/.bin/mcp-remote.cmd".to_string()
        } else {
            let path = "node_modules/.bin/mcp-remote";
            zed::make_file_executable(path)?;
            path.to_string()
        };

        let (args, env) = remote_args(settings.tinyfish_api_key);
        Ok(Command { command, args, env })
    }

    fn context_server_configuration(
        &mut self,
        _context_server_id: &ContextServerId,
        _project: &Project,
    ) -> Result<Option<ContextServerConfiguration>> {
        let installation_instructions =
            include_str!("../configuration/installation_instructions.md").to_string();
        let default_settings = include_str!("../configuration/default_settings.jsonc").to_string();
        let settings_schema =
            serde_json::to_string(&schemars::schema_for!(TinyFishContextServerSettings))
                .map_err(|e| e.to_string())?;

        Ok(Some(ContextServerConfiguration {
            installation_instructions,
            default_settings,
            settings_schema,
        }))
    }
}

/// Arguments and environment for `mcp-remote`.
///
/// With a key, it is sent in the `X-API-Key` header. The key goes through an
/// environment variable that mcp-remote expands, so it never appears in the
/// process arguments. Without a key, mcp-remote runs TinyFish's OAuth sign-in.
fn remote_args(api_key: Option<String>) -> (Vec<String>, Vec<(String, String)>) {
    let mut args = vec![MCP_URL.to_string()];
    let mut env = Vec::new();
    if let Some(key) = api_key.map(|k| k.trim().to_string()).filter(|k| !k.is_empty()) {
        args.push("--header".to_string());
        args.push(format!("X-API-Key:${{{API_KEY_ENV}}}"));
        env.push((API_KEY_ENV.to_string(), key));
    }
    (args, env)
}

zed::register_extension!(TinyFishModelContextExtension);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_key_it_uses_oauth() {
        let (args, env) = remote_args(None);
        assert_eq!(args, vec![MCP_URL.to_string()]);
        assert!(env.is_empty());
        let (args, env) = remote_args(Some("   ".to_string()));
        assert_eq!(args, vec![MCP_URL.to_string()]);
        assert!(env.is_empty());
    }

    #[test]
    fn a_key_is_sent_in_the_header_through_the_environment() {
        let (args, env) = remote_args(Some(" sk-tinyfish-abc ".to_string()));
        assert_eq!(
            args,
            vec![
                MCP_URL.to_string(),
                "--header".to_string(),
                "X-API-Key:${TINYFISH_API_KEY}".to_string(),
            ]
        );
        assert!(!args.iter().any(|a| a.contains("sk-tinyfish-abc")));
        assert_eq!(
            env,
            vec![("TINYFISH_API_KEY".to_string(), "sk-tinyfish-abc".to_string())]
        );
    }
}
