use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::fs;

use crate::paths::{normalize_user_path, PathError};

pub const DEFAULT_COMFY_URL: &str = "http://127.0.0.1:8188";

#[derive(Debug, Error)]
pub enum SettingsError {
    #[error("Settings JSON could not be serialized or parsed.")]
    Json(#[from] serde_json::Error),
    #[error("Settings file could not be read or written.")]
    Io(#[from] std::io::Error),
    #[error("A configured path is invalid.")]
    Path(#[from] PathError),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComfyUiSettings {
    pub root_path: String,
    pub server_url: String,
    pub input_path: String,
    pub output_path: String,
    pub auto_start: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PromptEnhancerConfig {
    pub enabled: bool,
    pub provider: String,
    pub model: Option<String>,
    pub mode: String,
    pub secret_present: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UiConfig {
    pub active_view: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppConfig {
    pub schema_version: u8,
    pub language: String,
    pub appearance: String,
    pub prompt_enhancer: PromptEnhancerConfig,
    pub engine_profiles: Vec<serde_json::Value>,
    pub comfy_ui: ComfyUiSettings,
    pub ui: UiConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            language: "ja".to_owned(),
            appearance: "system".to_owned(),
            prompt_enhancer: PromptEnhancerConfig {
                enabled: false,
                provider: "openrouter".to_owned(),
                model: None,
                mode: "enhance".to_owned(),
                secret_present: false,
            },
            engine_profiles: Vec::new(),
            comfy_ui: ComfyUiSettings {
                root_path: String::new(),
                server_url: DEFAULT_COMFY_URL.to_owned(),
                input_path: String::new(),
                output_path: String::new(),
                auto_start: false,
            },
            ui: UiConfig {
                active_view: "home".to_owned(),
            },
        }
    }
}

pub async fn load_config_from_path(path: &Path) -> Result<AppConfig, SettingsError> {
    if !path.exists() {
        return Ok(AppConfig::default());
    }

    let content = fs::read_to_string(path).await?;
    let mut config: AppConfig = serde_json::from_str(&content)?;
    normalize_config_paths(&mut config)?;
    Ok(config)
}

pub async fn save_config_to_path(
    path: &Path,
    mut config: AppConfig,
) -> Result<AppConfig, SettingsError> {
    normalize_config_paths(&mut config)?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).await?;
    }

    let serialized = serde_json::to_string_pretty(&config)?;
    fs::write(path, serialized).await?;
    Ok(config)
}

fn normalize_config_paths(config: &mut AppConfig) -> Result<(), SettingsError> {
    config.comfy_ui.root_path = normalize_user_path(&config.comfy_ui.root_path)?;
    config.comfy_ui.input_path = normalize_user_path(&config.comfy_ui.input_path)?;
    config.comfy_ui.output_path = normalize_user_path(&config.comfy_ui.output_path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    #[tokio::test]
    async fn loads_default_when_missing() {
        let dir = tempdir().unwrap();
        let config = load_config_from_path(&dir.path().join("settings.json"))
            .await
            .unwrap();

        assert_eq!(config.comfy_ui.server_url, DEFAULT_COMFY_URL);
        assert!(!serde_json::to_string(&config).unwrap().contains("API_KEY"));
    }

    #[tokio::test]
    async fn saves_and_loads_config_without_secrets() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut config = AppConfig::default();
        config.comfy_ui.root_path = "C:\\ComfyUI\\.".to_owned();
        config.prompt_enhancer.secret_present = true;

        let saved = save_config_to_path(&path, config).await.unwrap();
        let content = fs::read_to_string(&path).await.unwrap();
        let loaded = load_config_from_path(&path).await.unwrap();

        assert_eq!(saved, loaded);
        assert!(content.contains("secret_present"));
        assert!(!content.contains("sk-or-v1"));
        assert!(!content.contains("gsk_"));
    }
}
