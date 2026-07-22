use std::path::Path;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::fs;

use crate::paths::{normalize_user_path, PathError};

pub const DEFAULT_COMFY_URL: &str = "http://127.0.0.1:8188";
pub const DEFAULT_ACE_STEP_URL: &str = "http://127.0.0.1:8001";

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
    #[serde(default)]
    pub diffusion_models_path: String,
    pub auto_start: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AceStepSettings {
    #[serde(default = "default_ace_step_server_url")]
    pub server_url: String,
    #[serde(default)]
    pub root_path: String,
}

impl Default for AceStepSettings {
    fn default() -> Self {
        Self {
            server_url: DEFAULT_ACE_STEP_URL.to_owned(),
            root_path: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ImageGenerationPreferences {
    pub project_id: String,
    pub model_source: String,
    pub diffusion_model: String,
    pub turbo_model: String,
    pub upscale_model: String,
    pub checkpoint: String,
    pub text_encoder: String,
    pub vae_model: String,
    pub prompt: String,
    pub negative_prompt: String,
    pub seed: i64,
    pub width: u32,
    pub height: u32,
    pub steps: u32,
    pub cfg: f64,
    pub sampler_name: String,
    pub scheduler: String,
}

impl Default for ImageGenerationPreferences {
    fn default() -> Self {
        Self {
            project_id: String::new(),
            model_source: "diffusion_model".to_owned(),
            diffusion_model: String::new(),
            turbo_model: String::new(),
            upscale_model: String::new(),
            checkpoint: String::new(),
            text_encoder: String::new(),
            vae_model: String::new(),
            prompt: "A calm creator studio desk, soft morning light, detailed illustration"
                .to_owned(),
            negative_prompt: "blurry, low quality, distorted".to_owned(),
            seed: -1,
            width: 1024,
            height: 1024,
            steps: 30,
            cfg: 4.0,
            sampler_name: "res_multistep".to_owned(),
            scheduler: "simple".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct VideoGenerationPreferences {
    pub project_id: String,
    pub mode: String,
    pub prompt: String,
    pub checkpoint: String,
    pub text_encoder: String,
    pub vae_model: String,
    pub lora_model: String,
    pub upscale_model: String,
    pub negative_prompt: String,
    pub source_image_path: String,
    pub source_audio_path: String,
    pub duration_seconds: u32,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub seed: i64,
    pub output_format: String,
    pub camera_intensity: String,
    pub motion_intensity: String,
    pub identity_preservation: String,
}

impl Default for VideoGenerationPreferences {
    fn default() -> Self {
        Self {
            project_id: String::new(),
            mode: "t2v".to_owned(),
            prompt: "A calm cinematic creator studio scene, slow camera push-in, soft practical lights, gentle motion.".to_owned(),
            checkpoint: String::new(),
            text_encoder: String::new(),
            vae_model: String::new(),
            lora_model: String::new(),
            upscale_model: String::new(),
            negative_prompt: "blurry, low quality, still frame, frames, watermark, overlay, titles, has blurbox, has subtitles, flickering, morphing, distorted face, unnatural movement".to_owned(),
            source_image_path: String::new(),
            source_audio_path: String::new(),
            duration_seconds: 5,
            width: 1920,
            height: 1080,
            fps: 24,
            seed: -1,
            output_format: "mp4".to_owned(),
            camera_intensity: "subtle".to_owned(),
            motion_intensity: "medium".to_owned(),
            identity_preservation: "standard".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct MusicGenerationPreferences {
    pub project_id: String,
    pub model: String,
    pub style_prompt: String,
    pub lyrics: String,
    pub instrumental: bool,
    pub duration_seconds: u32,
    pub language: String,
    pub seed: i64,
    pub quality_preset: String,
    pub candidate_count: u32,
    pub output_format: String,
}

impl Default for MusicGenerationPreferences {
    fn default() -> Self {
        Self {
            project_id: String::new(),
            model: String::new(),
            style_prompt:
                "Warm cinematic pop instrumental, gentle piano, soft synth pad, hopeful mood"
                    .to_owned(),
            lyrics: String::new(),
            instrumental: true,
            duration_seconds: 30,
            language: "auto".to_owned(),
            seed: -1,
            quality_preset: "draft".to_owned(),
            candidate_count: 1,
            output_format: "wav".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Model3dGenerationPreferences {
    pub project_id: String,
    pub model: String,
    pub source_image_path: String,
    pub quality_preset: String,
    pub simplification: String,
    pub seed: i64,
    pub output_format: String,
}

impl Default for Model3dGenerationPreferences {
    fn default() -> Self {
        Self {
            project_id: String::new(),
            model: String::new(),
            source_image_path: String::new(),
            quality_preset: "standard".to_owned(),
            simplification: "medium".to_owned(),
            seed: -1,
            output_format: "glb".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct GenerationPreferences {
    pub image: ImageGenerationPreferences,
    pub video: VideoGenerationPreferences,
    pub music: MusicGenerationPreferences,
    pub model3d: Model3dGenerationPreferences,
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppConfig {
    pub schema_version: u8,
    pub language: String,
    pub appearance: String,
    pub prompt_enhancer: PromptEnhancerConfig,
    pub engine_profiles: Vec<serde_json::Value>,
    pub comfy_ui: ComfyUiSettings,
    #[serde(default)]
    pub ace_step: AceStepSettings,
    #[serde(default)]
    pub generation_preferences: GenerationPreferences,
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
                diffusion_models_path: String::new(),
                auto_start: false,
            },
            ace_step: AceStepSettings::default(),
            generation_preferences: GenerationPreferences::default(),
            ui: UiConfig {
                active_view: "home".to_owned(),
            },
        }
    }
}

fn default_ace_step_server_url() -> String {
    DEFAULT_ACE_STEP_URL.to_owned()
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
    config.comfy_ui.diffusion_models_path =
        normalize_user_path(&config.comfy_ui.diffusion_models_path)?;
    if config.ace_step.server_url.trim().is_empty() {
        config.ace_step.server_url = DEFAULT_ACE_STEP_URL.to_owned();
    }
    config.ace_step.root_path = normalize_user_path(&config.ace_step.root_path)?;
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
        config.generation_preferences.image.prompt = "Persisted image prompt".to_owned();
        config.generation_preferences.video.mode = "ia2v".to_owned();

        let saved = save_config_to_path(&path, config).await.unwrap();
        let content = fs::read_to_string(&path).await.unwrap();
        let loaded = load_config_from_path(&path).await.unwrap();

        assert_eq!(saved, loaded);
        assert!(content.contains("secret_present"));
        assert!(content.contains("Persisted image prompt"));
        assert_eq!(loaded.generation_preferences.video.mode, "ia2v");
        assert!(!content.contains("sk-or-v1"));
        assert!(!content.contains("gsk_"));
    }

    #[tokio::test]
    async fn loads_config_without_diffusion_models_path() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        fs::write(
            &path,
            r#"{
              "schema_version": 1,
              "language": "ja",
              "appearance": "system",
              "prompt_enhancer": {
                "enabled": false,
                "provider": "openrouter",
                "model": null,
                "mode": "enhance",
                "secret_present": false
              },
              "engine_profiles": [],
              "comfy_ui": {
                "root_path": "",
                "server_url": "http://127.0.0.1:8188",
                "input_path": "",
                "output_path": "",
                "auto_start": false
              },
              "ui": {
                "active_view": "home"
              }
            }"#,
        )
        .await
        .unwrap();

        let loaded = load_config_from_path(&path).await.unwrap();
        assert_eq!(loaded.comfy_ui.diffusion_models_path, "");
        assert_eq!(loaded.ace_step.server_url, DEFAULT_ACE_STEP_URL);
        assert_eq!(loaded.ace_step.root_path, "");
        assert_eq!(
            loaded.generation_preferences.image.prompt,
            ImageGenerationPreferences::default().prompt
        );
        assert_eq!(loaded.generation_preferences.video.seed, -1);
    }

    #[tokio::test]
    async fn loads_partial_generation_preferences_with_defaults() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let mut document = serde_json::to_value(AppConfig::default()).unwrap();
        document["generation_preferences"] = serde_json::json!({
            "image": {
                "prompt": "Partially persisted prompt",
                "width": 768
            }
        });
        fs::write(&path, serde_json::to_vec_pretty(&document).unwrap())
            .await
            .unwrap();

        let loaded = load_config_from_path(&path).await.unwrap();

        assert_eq!(
            loaded.generation_preferences.image.prompt,
            "Partially persisted prompt"
        );
        assert_eq!(loaded.generation_preferences.image.width, 768);
        assert_eq!(loaded.generation_preferences.image.height, 1024);
        assert_eq!(loaded.generation_preferences.video.mode, "t2v");
        assert_eq!(loaded.generation_preferences.music.seed, -1);
        assert_eq!(loaded.generation_preferences.model3d.output_format, "glb");
    }
}
