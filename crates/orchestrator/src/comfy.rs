use std::io::ErrorKind;
use std::time::{Duration, Instant};

use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::net::TcpStream;
use tokio::time;
use url::Url;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ComfyUrlError {
    #[error("Server URL is empty.")]
    Empty,
    #[error("Server URL is invalid.")]
    Invalid,
    #[error("Server URL must use http or https.")]
    UnsupportedScheme,
    #[error("Server URL must include a host.")]
    MissingHost,
    #[error("Server URL must not include credentials.")]
    ContainsCredentials,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ComfyConnectionStatus {
    Connected,
    Timeout,
    ConnectionRefused,
    InvalidUrl,
    UnexpectedResponse,
    HttpError,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComfyConnectionResult {
    pub ok: bool,
    pub status: ComfyConnectionStatus,
    pub title: String,
    pub message: String,
    pub technical_details: Option<String>,
    pub server_url: String,
    pub elapsed_ms: u128,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComfyRuntimeInspectionResult {
    pub ok: bool,
    pub server_url: String,
    pub elapsed_ms: u128,
    pub connection: ComfyConnectionResult,
    pub object_info: ComfyObjectInfoInspection,
    pub queue: ComfyQueueInspection,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComfyObjectInfoInspection {
    pub ok: bool,
    pub title: String,
    pub message: String,
    pub node_count: usize,
    pub required_nodes: Vec<String>,
    pub missing_nodes: Vec<String>,
    pub sample_nodes: Vec<String>,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComfyQueueInspection {
    pub ok: bool,
    pub title: String,
    pub message: String,
    pub running_count: usize,
    pub pending_count: usize,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComfyPromptSubmitResult {
    pub ok: bool,
    pub title: String,
    pub message: String,
    pub prompt_id: Option<String>,
    pub client_id: String,
    pub server_url: String,
    pub elapsed_ms: u128,
    pub node_errors: Option<serde_json::Value>,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComfyOutputReference {
    pub node_id: String,
    pub kind: String,
    pub filename: String,
    pub subfolder: String,
    pub output_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComfyHistoryResult {
    pub ok: bool,
    pub title: String,
    pub message: String,
    pub prompt_id: String,
    pub outputs: Vec<ComfyOutputReference>,
    pub raw_output_count: usize,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComfyInterruptResult {
    pub ok: bool,
    pub title: String,
    pub message: String,
    pub server_url: String,
    pub elapsed_ms: u128,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComfyImageGenerationOptions {
    pub ok: bool,
    pub title: String,
    pub message: String,
    pub diffusion_models: Vec<String>,
    pub checkpoints: Vec<String>,
    pub text_encoders: Vec<String>,
    pub vae_models: Vec<String>,
    pub upscale_models: Vec<String>,
    pub samplers: Vec<String>,
    pub schedulers: Vec<String>,
    pub required_nodes: Vec<String>,
    pub missing_nodes: Vec<String>,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComfyUpscaleOptions {
    pub ok: bool,
    pub title: String,
    pub message: String,
    pub models: Vec<String>,
    pub required_nodes: Vec<String>,
    pub missing_nodes: Vec<String>,
    pub detected_nodes: Vec<String>,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComfyVideoGenerationOptions {
    pub ok: bool,
    pub title: String,
    pub message: String,
    pub checkpoints: Vec<String>,
    pub text_encoders: Vec<String>,
    pub vae_models: Vec<String>,
    pub loras: Vec<String>,
    pub upscale_models: Vec<String>,
    pub required_nodes: Vec<String>,
    pub missing_nodes: Vec<String>,
    pub detected_nodes: Vec<String>,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComfyAceStepMusicOptions {
    pub ok: bool,
    pub title: String,
    pub message: String,
    pub checkpoints: Vec<String>,
    pub required_nodes: Vec<String>,
    pub missing_nodes: Vec<String>,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComfyHunyuan3dOptions {
    pub ok: bool,
    pub title: String,
    pub message: String,
    pub checkpoints: Vec<String>,
    pub required_nodes: Vec<String>,
    pub missing_nodes: Vec<String>,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComfyCheckpointWorkflowInput {
    pub checkpoint: String,
    pub prompt: String,
    pub negative_prompt: String,
    pub seed: i64,
    pub width: u32,
    pub height: u32,
    pub steps: u32,
    pub cfg: f64,
    pub sampler_name: String,
    pub scheduler: String,
    pub filename_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComfyUpscaleWorkflowInput {
    pub upscale_model: String,
    pub source_image: String,
    pub post_scale_by: f64,
    pub filename_prefix: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ComfyZImageWorkflowProfile {
    Base,
    Turbo,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComfyZImageWorkflowInput {
    pub profile: ComfyZImageWorkflowProfile,
    pub diffusion_model: String,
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
    pub filename_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComfyZImageIntegratedWorkflowInput {
    pub base_model: String,
    pub turbo_model: String,
    pub text_encoder: String,
    pub vae_model: String,
    pub upscale_model: String,
    pub prompt: String,
    pub negative_prompt: String,
    pub seed: i64,
    pub width: u32,
    pub height: u32,
    pub steps: u32,
    pub cfg: f64,
    pub sampler_name: String,
    pub scheduler: String,
    pub upscale_megapixels: f64,
    pub turbo_steps: u32,
    pub turbo_denoise: f64,
    pub filename_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComfyLtxTextToVideoWorkflowInput {
    pub checkpoint: String,
    pub text_encoder: String,
    pub distilled_lora: String,
    pub latent_upscale_model: String,
    pub prompt: String,
    pub negative_prompt: String,
    pub seed: i64,
    pub width: u32,
    pub height: u32,
    pub frame_count: u32,
    pub fps: u32,
    pub output_format: String,
    pub filename_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComfyLtxImageToVideoWorkflowInput {
    pub checkpoint: String,
    pub text_encoder: String,
    pub distilled_lora: String,
    pub latent_upscale_model: String,
    pub prompt: String,
    pub negative_prompt: String,
    pub source_image: String,
    pub seed: i64,
    pub width: u32,
    pub height: u32,
    pub frame_count: u32,
    pub fps: u32,
    pub output_format: String,
    pub filename_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComfyLtxIa2vWorkflowInput {
    pub checkpoint: String,
    pub text_encoder: String,
    pub distilled_lora: String,
    pub latent_upscale_model: String,
    pub prompt: String,
    pub negative_prompt: String,
    pub source_image: String,
    pub source_audio: String,
    pub seed: i64,
    pub width: u32,
    pub height: u32,
    pub frame_count: u32,
    pub fps: u32,
    pub output_format: String,
    pub filename_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComfyAceStepMusicWorkflowInput {
    pub checkpoint: String,
    pub tags: String,
    pub lyrics: String,
    pub seed: i64,
    pub bpm: u32,
    pub duration_seconds: u32,
    pub language: String,
    pub steps: u32,
    pub batch_size: u32,
    pub filename_prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComfyHunyuan3dWorkflowInput {
    pub checkpoint: String,
    pub source_image: String,
    pub seed: i64,
    pub resolution: u32,
    pub steps: u32,
    pub cfg: f64,
    pub octree_resolution: u32,
    pub num_chunks: u32,
    pub mesh_algorithm: String,
    pub mesh_threshold: f64,
    pub filename_prefix: String,
}

const CHECKPOINT_T2I_REQUIRED_NODES: &[&str] = &[
    "CheckpointLoaderSimple",
    "CLIPTextEncode",
    "EmptyLatentImage",
    "KSampler",
    "VAEDecode",
    "SaveImage",
];

const Z_IMAGE_INTEGRATED_UPSCALE_REQUIRED_NODES: &[&str] = &[
    "UNETLoader",
    "CLIPLoader",
    "VAELoader",
    "CLIPTextEncode",
    "EmptySD3LatentImage",
    "ModelSamplingAuraFlow",
    "KSampler",
    "VAEDecode",
    "ImageScaleToTotalPixels",
    "UpscaleModelLoader",
    "ImageUpscaleWithModel",
    "ImageScaleBy",
    "VAEEncode",
    "PreviewImage",
];

const UPSCALE_REQUIRED_NODES: &[&str] = &[
    "LoadImage",
    "UpscaleModelLoader",
    "ImageUpscaleWithModel",
    "ImageScaleBy",
    "SaveImage",
];

const LTX_VIDEO_REQUIRED_NODES: &[&str] = &[
    "CheckpointLoaderSimple",
    "LTXAVTextEncoderLoader",
    "CLIPTextEncode",
    "LTXVConditioning",
    "EmptyLTXVLatentVideo",
    "EmptyImage",
    "LTXVImgToVideoInplace",
    "LTXVAudioVAELoader",
    "LTXVEmptyLatentAudio",
    "LTXVConcatAVLatent",
    "LTXVSeparateAVLatent",
    "LoraLoaderModelOnly",
    "CFGGuider",
    "KSamplerSelect",
    "ManualSigmas",
    "RandomNoise",
    "SamplerCustomAdvanced",
    "LTXVCropGuides",
    "LatentUpscaleModelLoader",
    "LTXVLatentUpsampler",
    "LTXVPreprocess",
    "ResizeImagesByLongerEdge",
    "ResizeImageMaskNode",
    "VAEDecodeTiled",
    "LTXVAudioVAEDecode",
    "CreateVideo",
    "SaveVideo",
];

const LTX_I2V_REQUIRED_NODES: &[&str] = &[
    "CheckpointLoaderSimple",
    "LTXAVTextEncoderLoader",
    "CLIPTextEncode",
    "LTXVConditioning",
    "EmptyLTXVLatentVideo",
    "LoadImage",
    "LTXVImgToVideoInplace",
    "LTXVAudioVAELoader",
    "LTXVEmptyLatentAudio",
    "LTXVConcatAVLatent",
    "LTXVSeparateAVLatent",
    "LoraLoaderModelOnly",
    "CFGGuider",
    "KSamplerSelect",
    "ManualSigmas",
    "RandomNoise",
    "SamplerCustomAdvanced",
    "LTXVCropGuides",
    "LatentUpscaleModelLoader",
    "LTXVLatentUpsampler",
    "LTXVPreprocess",
    "ResizeImagesByLongerEdge",
    "ResizeImageMaskNode",
    "VAEDecodeTiled",
    "LTXVAudioVAEDecode",
    "CreateVideo",
    "SaveVideo",
];

const LTX_IA2V_REQUIRED_NODES: &[&str] = &[
    "CheckpointLoaderSimple",
    "LTXAVTextEncoderLoader",
    "CLIPTextEncode",
    "LTXVConditioning",
    "EmptyLTXVLatentVideo",
    "LoadImage",
    "LTXVImgToVideoInplace",
    "LoadAudio",
    "TrimAudioDuration",
    "LTXVAudioVAELoader",
    "LTXVAudioVAEEncode",
    "SolidMask",
    "SetLatentNoiseMask",
    "LTXVConcatAVLatent",
    "LTXVSeparateAVLatent",
    "LoraLoaderModelOnly",
    "CFGGuider",
    "KSamplerSelect",
    "ManualSigmas",
    "RandomNoise",
    "SamplerCustomAdvanced",
    "LTXVCropGuides",
    "LatentUpscaleModelLoader",
    "LTXVLatentUpsampler",
    "LTXVPreprocess",
    "ResizeImagesByLongerEdge",
    "ResizeImageMaskNode",
    "VAEDecodeTiled",
    "LTXVAudioVAEDecode",
    "CreateVideo",
    "SaveVideo",
];

const ACE_STEP_MUSIC_REQUIRED_NODES: &[&str] = &[
    "CheckpointLoaderSimple",
    "ModelSamplingAuraFlow",
    "TextEncodeAceStepAudio1.5",
    "ConditioningZeroOut",
    "EmptyAceStep1.5LatentAudio",
    "KSampler",
    "VAEDecodeAudio",
    "SaveAudioMP3",
];

const HUNYUAN3D_REQUIRED_NODES: &[&str] = &[
    "ImageOnlyCheckpointLoader",
    "ModelSamplingAuraFlow",
    "LoadImage",
    "CLIPVisionEncode",
    "Hunyuan3Dv2Conditioning",
    "EmptyLatentHunyuan3Dv2",
    "KSampler",
    "VAEDecodeHunyuan3D",
    "VoxelToMesh",
    "SaveGLB",
];

pub fn validate_comfy_url(raw: &str) -> Result<Url, ComfyUrlError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ComfyUrlError::Empty);
    }

    let url = Url::parse(trimmed).map_err(|_| ComfyUrlError::Invalid)?;
    match url.scheme() {
        "http" | "https" => {}
        _ => return Err(ComfyUrlError::UnsupportedScheme),
    }

    if url.host_str().is_none() {
        return Err(ComfyUrlError::MissingHost);
    }

    if !url.username().is_empty() || url.password().is_some() {
        return Err(ComfyUrlError::ContainsCredentials);
    }

    Ok(url)
}

pub async fn test_comfy_connection(raw_url: &str, timeout_ms: u64) -> ComfyConnectionResult {
    let started = Instant::now();
    let base_url = match validate_comfy_url(raw_url) {
        Ok(url) => url,
        Err(error) => {
            return result(
                false,
                ComfyConnectionStatus::InvalidUrl,
                "ComfyUI URL is invalid",
                "Enter a valid http:// or https:// URL without embedded credentials.",
                Some(error.to_string()),
                raw_url.trim().to_owned(),
                started.elapsed(),
            );
        }
    };

    if let Some(preflight_failure) = tcp_preflight(&base_url, timeout_ms, started).await {
        return preflight_failure;
    }

    let endpoint = match base_url.join("system_stats") {
        Ok(url) => url,
        Err(error) => {
            return result(
                false,
                ComfyConnectionStatus::InvalidUrl,
                "ComfyUI URL is invalid",
                "The server URL could not be combined with /system_stats.",
                Some(error.to_string()),
                raw_url.trim().to_owned(),
                started.elapsed(),
            );
        }
    };

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_millis(timeout_ms.max(1)))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            return result(
                false,
                ComfyConnectionStatus::UnexpectedResponse,
                "Connection test could not start",
                "LocalCreator could not create an HTTP client for the test.",
                Some(error.to_string()),
                base_url.to_string(),
                started.elapsed(),
            );
        }
    };

    let response = match client.get(endpoint).send().await {
        Ok(response) => response,
        Err(error) if error.is_timeout() => {
            return result(
                false,
                ComfyConnectionStatus::Timeout,
                "ComfyUI connection timed out",
                "Check that ComfyUI is running and that the server URL is correct.",
                Some(error.to_string()),
                base_url.to_string(),
                started.elapsed(),
            );
        }
        Err(error) if error.is_connect() => {
            return result(
                false,
                ComfyConnectionStatus::ConnectionRefused,
                "ComfyUI is not reachable",
                "Start ComfyUI or update the server URL, then run the connection test again.",
                Some(error.to_string()),
                base_url.to_string(),
                started.elapsed(),
            );
        }
        Err(error) => {
            return result(
                false,
                ComfyConnectionStatus::UnexpectedResponse,
                "ComfyUI connection failed",
                "The server responded in an unexpected way. Check the technical details if needed.",
                Some(error.to_string()),
                base_url.to_string(),
                started.elapsed(),
            );
        }
    };

    let status = response.status();
    if !status.is_success() {
        return result(
            false,
            ComfyConnectionStatus::HttpError,
            "ComfyUI returned an error",
            "The server was reached, but /system_stats did not return a successful response.",
            Some(format_status(status)),
            base_url.to_string(),
            started.elapsed(),
        );
    }

    let payload = match response.json::<serde_json::Value>().await {
        Ok(payload) => payload,
        Err(error) => {
            return result(
                false,
                ComfyConnectionStatus::UnexpectedResponse,
                "ComfyUI response was not valid JSON",
                "The /system_stats endpoint responded, but the payload could not be parsed.",
                Some(error.to_string()),
                base_url.to_string(),
                started.elapsed(),
            );
        }
    };

    if !looks_like_system_stats(&payload) {
        return result(
            false,
            ComfyConnectionStatus::UnexpectedResponse,
            "ComfyUI response was not recognized",
            "The /system_stats endpoint returned JSON, but it did not look like ComfyUI system stats.",
            Some(payload.to_string()),
            base_url.to_string(),
            started.elapsed(),
        );
    }

    result(
        true,
        ComfyConnectionStatus::Connected,
        "ComfyUI connection succeeded",
        "LocalCreator reached /system_stats successfully. Existing ComfyUI was not modified.",
        None,
        base_url.to_string(),
        started.elapsed(),
    )
}

pub async fn inspect_comfy_runtime(
    raw_url: &str,
    required_nodes: Vec<String>,
    timeout_ms: u64,
) -> ComfyRuntimeInspectionResult {
    let started = Instant::now();
    let connection = test_comfy_connection(raw_url, timeout_ms).await;
    if !connection.ok {
        return ComfyRuntimeInspectionResult {
            ok: false,
            server_url: connection.server_url.clone(),
            elapsed_ms: started.elapsed().as_millis(),
            connection,
            object_info: object_info_not_run(),
            queue: queue_not_run(),
        };
    }

    let base_url = match validate_comfy_url(&connection.server_url) {
        Ok(url) => url,
        Err(error) => {
            return ComfyRuntimeInspectionResult {
                ok: false,
                server_url: connection.server_url.clone(),
                elapsed_ms: started.elapsed().as_millis(),
                connection,
                object_info: object_info_error(Some(error.to_string())),
                queue: queue_not_run(),
            };
        }
    };

    let client = match reqwest::Client::builder()
        .timeout(Duration::from_millis(timeout_ms.max(1)))
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            return ComfyRuntimeInspectionResult {
                ok: false,
                server_url: base_url.to_string(),
                elapsed_ms: started.elapsed().as_millis(),
                connection,
                object_info: object_info_error(Some(error.to_string())),
                queue: queue_not_run(),
            };
        }
    };

    let object_info = inspect_object_info(&client, &base_url, required_nodes).await;
    let queue = inspect_queue(&client, &base_url).await;
    let ok = object_info.ok && object_info.missing_nodes.is_empty() && queue.ok;

    ComfyRuntimeInspectionResult {
        ok,
        server_url: base_url.to_string(),
        elapsed_ms: started.elapsed().as_millis(),
        connection,
        object_info,
        queue,
    }
}

pub async fn submit_comfy_prompt(
    raw_url: &str,
    workflow: serde_json::Value,
    client_id: Option<String>,
    timeout_ms: u64,
) -> ComfyPromptSubmitResult {
    let started = Instant::now();
    let base_url = match validate_comfy_url(raw_url) {
        Ok(url) => url,
        Err(error) => {
            return ComfyPromptSubmitResult {
                ok: false,
                title: "ComfyUI URL is invalid".to_owned(),
                message: "Enter a valid ComfyUI URL before submitting a workflow.".to_owned(),
                prompt_id: None,
                client_id: client_id.unwrap_or_default(),
                server_url: raw_url.trim().to_owned(),
                elapsed_ms: started.elapsed().as_millis(),
                node_errors: None,
                technical_details: Some(error.to_string()),
            };
        }
    };
    let client_id = client_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let client = match http_client(timeout_ms) {
        Ok(client) => client,
        Err(error) => {
            return ComfyPromptSubmitResult {
                ok: false,
                title: "ComfyUI submission could not start".to_owned(),
                message: "LocalCreator could not create an HTTP client for ComfyUI.".to_owned(),
                prompt_id: None,
                client_id,
                server_url: base_url.to_string(),
                elapsed_ms: started.elapsed().as_millis(),
                node_errors: None,
                technical_details: Some(error),
            };
        }
    };
    let payload = serde_json::json!({
        "prompt": workflow,
        "client_id": client_id
    });

    let response = match post_json_endpoint(&client, &base_url, "prompt", &payload).await {
        Ok(payload) => payload,
        Err(error) => {
            return ComfyPromptSubmitResult {
                ok: false,
                title: "ComfyUI workflow submission failed".to_owned(),
                message: "ComfyUI rejected or failed the /prompt request.".to_owned(),
                prompt_id: None,
                client_id,
                server_url: base_url.to_string(),
                elapsed_ms: started.elapsed().as_millis(),
                node_errors: None,
                technical_details: Some(error),
            };
        }
    };

    let prompt_id = response
        .get("prompt_id")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    let node_errors = response.get("node_errors").cloned();

    ComfyPromptSubmitResult {
        ok: prompt_id.is_some(),
        title: if prompt_id.is_some() {
            "ComfyUI workflow submitted".to_owned()
        } else {
            "ComfyUI submission response was not recognized".to_owned()
        },
        message: if prompt_id.is_some() {
            "ComfyUI accepted the workflow and returned a prompt ID.".to_owned()
        } else {
            "The /prompt response did not include prompt_id.".to_owned()
        },
        prompt_id,
        client_id,
        server_url: base_url.to_string(),
        elapsed_ms: started.elapsed().as_millis(),
        node_errors,
        technical_details: if response.get("prompt_id").is_some() {
            None
        } else {
            Some(response.to_string())
        },
    }
}

pub async fn fetch_comfy_history(
    raw_url: &str,
    prompt_id: &str,
    timeout_ms: u64,
) -> ComfyHistoryResult {
    let base_url = match validate_comfy_url(raw_url) {
        Ok(url) => url,
        Err(error) => {
            return history_error(
                prompt_id,
                "ComfyUI URL is invalid",
                "Enter a valid ComfyUI URL before collecting results.",
                Some(error.to_string()),
            );
        }
    };
    let client = match http_client(timeout_ms) {
        Ok(client) => client,
        Err(error) => {
            return history_error(
                prompt_id,
                "ComfyUI history collection could not start",
                "LocalCreator could not create an HTTP client for ComfyUI.",
                Some(error),
            );
        }
    };
    let endpoint = format!("history/{prompt_id}");
    let payload = match get_json_endpoint(&client, &base_url, &endpoint).await {
        Ok(payload) => payload,
        Err(error) => {
            return history_error(
                prompt_id,
                "ComfyUI history could not be read",
                "ComfyUI did not return a successful /history response.",
                Some(error),
            );
        }
    };

    let Some(history_entry) = payload.get(prompt_id) else {
        return history_error(
            prompt_id,
            "ComfyUI history did not include the prompt",
            "The /history response was valid JSON but did not contain the requested prompt ID.",
            Some(payload.to_string()),
        );
    };
    if let Some(error_details) = comfy_history_execution_error(history_entry) {
        return history_error(
            prompt_id,
            "ComfyUI generation failed",
            "ComfyUI reported an execution error while running the workflow.",
            Some(error_details),
        );
    }
    let Some(outputs) = history_entry
        .get("outputs")
        .and_then(serde_json::Value::as_object)
    else {
        if comfy_history_completed_successfully(history_entry) {
            return history_error(
                prompt_id,
                "ComfyUI completed without outputs",
                "ComfyUI completed the workflow, but no output files were reported.",
                Some(history_entry.to_string()),
            );
        }
        return history_error(
            prompt_id,
            "ComfyUI generation is still running",
            "The requested prompt exists but has no recognized outputs object yet.",
            Some(history_entry.to_string()),
        );
    };

    let mut references = Vec::new();
    for (node_id, node_output) in outputs {
        let Some(node_object) = node_output.as_object() else {
            continue;
        };
        for (kind, value) in node_object {
            let Some(items) = value.as_array() else {
                continue;
            };
            for item in items {
                let Some(item_object) = item.as_object() else {
                    continue;
                };
                let Some(filename) = item_object
                    .get("filename")
                    .and_then(serde_json::Value::as_str)
                else {
                    continue;
                };
                references.push(ComfyOutputReference {
                    node_id: node_id.to_owned(),
                    kind: kind.to_owned(),
                    filename: filename.to_owned(),
                    subfolder: item_object
                        .get("subfolder")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    output_type: item_object
                        .get("type")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                });
            }
        }
    }

    if references.is_empty() && comfy_history_completed_successfully(history_entry) {
        return history_error(
            prompt_id,
            "ComfyUI completed without image outputs",
            "ComfyUI completed the workflow, but LocalCreator did not find image output files in history.",
            Some(history_entry.to_string()),
        );
    }

    ComfyHistoryResult {
        ok: true,
        title: "ComfyUI history collected".to_owned(),
        message: "LocalCreator read the prompt history and normalized output references."
            .to_owned(),
        prompt_id: prompt_id.to_owned(),
        raw_output_count: outputs.len(),
        outputs: references,
        technical_details: None,
    }
}

pub async fn interrupt_comfy(raw_url: &str, timeout_ms: u64) -> ComfyInterruptResult {
    let started = Instant::now();
    let base_url = match validate_comfy_url(raw_url) {
        Ok(url) => url,
        Err(error) => {
            return ComfyInterruptResult {
                ok: false,
                title: "ComfyUI URL is invalid".to_owned(),
                message: "Enter a valid ComfyUI URL before requesting cancellation.".to_owned(),
                server_url: raw_url.trim().to_owned(),
                elapsed_ms: started.elapsed().as_millis(),
                technical_details: Some(error.to_string()),
            };
        }
    };
    let client = match http_client(timeout_ms) {
        Ok(client) => client,
        Err(error) => {
            return ComfyInterruptResult {
                ok: false,
                title: "ComfyUI interrupt could not start".to_owned(),
                message: "LocalCreator could not create an HTTP client for ComfyUI.".to_owned(),
                server_url: base_url.to_string(),
                elapsed_ms: started.elapsed().as_millis(),
                technical_details: Some(error),
            };
        }
    };

    match post_json_endpoint(&client, &base_url, "interrupt", &serde_json::json!({})).await {
        Ok(_) => ComfyInterruptResult {
            ok: true,
            title: "ComfyUI interrupt requested".to_owned(),
            message: "LocalCreator sent /interrupt to the configured ComfyUI server.".to_owned(),
            server_url: base_url.to_string(),
            elapsed_ms: started.elapsed().as_millis(),
            technical_details: None,
        },
        Err(error) => ComfyInterruptResult {
            ok: false,
            title: "ComfyUI interrupt failed".to_owned(),
            message: "ComfyUI did not accept the /interrupt request.".to_owned(),
            server_url: base_url.to_string(),
            elapsed_ms: started.elapsed().as_millis(),
            technical_details: Some(error),
        },
    }
}

pub async fn fetch_comfy_image_generation_options(
    raw_url: &str,
    timeout_ms: u64,
) -> ComfyImageGenerationOptions {
    let base_url = match validate_comfy_url(raw_url) {
        Ok(url) => url,
        Err(error) => {
            return ComfyImageGenerationOptions {
                ok: false,
                title: "ComfyUI URL is invalid".to_owned(),
                message: "Enter a valid ComfyUI URL before loading image options.".to_owned(),
                diffusion_models: Vec::new(),
                checkpoints: Vec::new(),
                text_encoders: Vec::new(),
                vae_models: Vec::new(),
                upscale_models: Vec::new(),
                samplers: Vec::new(),
                schedulers: Vec::new(),
                required_nodes: z_image_integrated_upscale_required_nodes(),
                missing_nodes: z_image_integrated_upscale_required_nodes(),
                technical_details: Some(error.to_string()),
            };
        }
    };
    let client = match http_client(timeout_ms) {
        Ok(client) => client,
        Err(error) => {
            return ComfyImageGenerationOptions {
                ok: false,
                title: "ComfyUI options could not be loaded".to_owned(),
                message: "LocalCreator could not create an HTTP client for ComfyUI.".to_owned(),
                diffusion_models: Vec::new(),
                checkpoints: Vec::new(),
                text_encoders: Vec::new(),
                vae_models: Vec::new(),
                upscale_models: Vec::new(),
                samplers: Vec::new(),
                schedulers: Vec::new(),
                required_nodes: z_image_integrated_upscale_required_nodes(),
                missing_nodes: z_image_integrated_upscale_required_nodes(),
                technical_details: Some(error),
            };
        }
    };
    let payload = match get_json_endpoint(&client, &base_url, "object_info").await {
        Ok(payload) => payload,
        Err(error) => {
            return ComfyImageGenerationOptions {
                ok: false,
                title: "ComfyUI object info could not be read".to_owned(),
                message: "LocalCreator could not load /object_info for image generation options."
                    .to_owned(),
                diffusion_models: Vec::new(),
                checkpoints: Vec::new(),
                text_encoders: Vec::new(),
                vae_models: Vec::new(),
                upscale_models: Vec::new(),
                samplers: Vec::new(),
                schedulers: Vec::new(),
                required_nodes: z_image_integrated_upscale_required_nodes(),
                missing_nodes: z_image_integrated_upscale_required_nodes(),
                technical_details: Some(error),
            };
        }
    };

    let z_missing_nodes = z_image_integrated_upscale_required_nodes()
        .into_iter()
        .filter(|node| payload.get(node).is_none())
        .collect::<Vec<_>>();
    let checkpoint_missing_nodes = checkpoint_t2i_required_nodes()
        .into_iter()
        .filter(|node| payload.get(node).is_none())
        .collect::<Vec<_>>();
    let diffusion_models = get_comfy_model_list(&client, &base_url, "diffusion_models")
        .await
        .unwrap_or_else(|_| extract_comfy_string_options(&payload, "UNETLoader", "unet_name"));
    let checkpoints = get_comfy_model_list(&client, &base_url, "checkpoints")
        .await
        .unwrap_or_else(|_| {
            extract_comfy_string_options(&payload, "CheckpointLoaderSimple", "ckpt_name")
        });
    let text_encoders = get_comfy_model_list(&client, &base_url, "text_encoders")
        .await
        .unwrap_or_else(|_| extract_comfy_string_options(&payload, "CLIPLoader", "clip_name"));
    let vae_models = get_comfy_model_list(&client, &base_url, "vae")
        .await
        .unwrap_or_else(|_| extract_comfy_string_options(&payload, "VAELoader", "vae_name"));
    let upscale_models = get_comfy_model_list(&client, &base_url, "upscale_models")
        .await
        .map(filter_faithful_upscale_model_names)
        .unwrap_or_else(|_| {
            filter_faithful_upscale_model_names(extract_comfy_string_options(
                &payload,
                "UpscaleModelLoader",
                "model_name",
            ))
        });
    let samplers = extract_comfy_string_options(&payload, "KSampler", "sampler_name");
    let schedulers = extract_comfy_string_options(&payload, "KSampler", "scheduler");
    let z_image_ready = z_missing_nodes.is_empty()
        && diffusion_models
            .iter()
            .any(|model| is_z_image_base_model(model))
        && diffusion_models
            .iter()
            .any(|model| is_z_image_turbo_model(model))
        && !text_encoders.is_empty()
        && !vae_models.is_empty()
        && !upscale_models.is_empty();
    let checkpoint_ready = checkpoint_missing_nodes.is_empty() && !checkpoints.is_empty();
    let ok = z_image_ready || checkpoint_ready;
    let (required_nodes, missing_nodes) = if z_image_ready || !diffusion_models.is_empty() {
        (z_image_integrated_upscale_required_nodes(), z_missing_nodes)
    } else {
        (checkpoint_t2i_required_nodes(), checkpoint_missing_nodes)
    };

    ComfyImageGenerationOptions {
        ok,
        title: if ok {
            "ComfyUI image options loaded".to_owned()
        } else if diffusion_models.is_empty() && checkpoints.is_empty() && missing_nodes.is_empty()
        {
            "No image models were reported".to_owned()
        } else {
            "ComfyUI is missing image generation nodes".to_owned()
        },
        message: if z_image_ready {
            "LocalCreator found the Z-Image Base to Turbo upscale generation profile.".to_owned()
        } else if checkpoint_ready {
            "LocalCreator found standard checkpoint text-to-image options.".to_owned()
        } else if diffusion_models.is_empty() && checkpoints.is_empty() && missing_nodes.is_empty()
        {
            "Expose at least one diffusion model or checkpoint before generating an image."
                .to_owned()
        } else {
            "Enable the missing ComfyUI nodes before using image generation.".to_owned()
        },
        diffusion_models,
        checkpoints,
        text_encoders,
        vae_models,
        upscale_models,
        samplers,
        schedulers,
        required_nodes,
        missing_nodes,
        technical_details: None,
    }
}

pub async fn fetch_comfy_upscale_options(raw_url: &str, timeout_ms: u64) -> ComfyUpscaleOptions {
    let required_nodes = comfy_upscale_required_nodes();
    let base_url = match validate_comfy_url(raw_url) {
        Ok(url) => url,
        Err(error) => {
            return ComfyUpscaleOptions {
                ok: false,
                title: "ComfyUI URL is invalid".to_owned(),
                message: "Enter a valid ComfyUI URL before loading upscale options.".to_owned(),
                models: Vec::new(),
                missing_nodes: required_nodes.clone(),
                required_nodes,
                detected_nodes: Vec::new(),
                technical_details: Some(error.to_string()),
            };
        }
    };
    let client = match http_client(timeout_ms) {
        Ok(client) => client,
        Err(error) => {
            return ComfyUpscaleOptions {
                ok: false,
                title: "ComfyUI upscale options could not be loaded".to_owned(),
                message: "LocalCreator could not create an HTTP client for ComfyUI.".to_owned(),
                models: Vec::new(),
                missing_nodes: required_nodes.clone(),
                required_nodes,
                detected_nodes: Vec::new(),
                technical_details: Some(error),
            };
        }
    };
    let payload = match get_json_endpoint(&client, &base_url, "object_info").await {
        Ok(payload) => payload,
        Err(error) => {
            return ComfyUpscaleOptions {
                ok: false,
                title: "ComfyUI object info could not be read".to_owned(),
                message: "LocalCreator could not load /object_info for upscale options.".to_owned(),
                models: Vec::new(),
                missing_nodes: required_nodes.clone(),
                required_nodes,
                detected_nodes: Vec::new(),
                technical_details: Some(error),
            };
        }
    };

    let missing_nodes = required_nodes
        .iter()
        .filter(|node| payload.get(node.as_str()).is_none())
        .cloned()
        .collect::<Vec<_>>();
    let detected_nodes = required_nodes
        .iter()
        .filter(|node| payload.get(node.as_str()).is_some())
        .cloned()
        .collect::<Vec<_>>();
    let models = get_comfy_model_list(&client, &base_url, "upscale_models")
        .await
        .unwrap_or_else(|_| {
            extract_comfy_string_options(&payload, "UpscaleModelLoader", "model_name")
        })
        .into_iter()
        .filter(|model| is_faithful_upscale_model(model))
        .collect::<Vec<_>>();
    let ok = missing_nodes.is_empty() && !models.is_empty();

    ComfyUpscaleOptions {
        ok,
        title: if ok {
            "ComfyUI upscale options loaded".to_owned()
        } else if models.is_empty() {
            "No faithful upscale model was reported".to_owned()
        } else {
            "ComfyUI is missing upscale nodes".to_owned()
        },
        message: if ok {
            "LocalCreator found faithful image upscale models and nodes.".to_owned()
        } else if models.is_empty() {
            "Expose an image upscaler in ComfyUI's upscale_models folder before generating."
                .to_owned()
        } else {
            "Enable the missing standard image upscale nodes before generating.".to_owned()
        },
        models,
        required_nodes,
        missing_nodes,
        detected_nodes,
        technical_details: None,
    }
}

pub async fn fetch_comfy_video_generation_options(
    raw_url: &str,
    timeout_ms: u64,
) -> ComfyVideoGenerationOptions {
    let base_url = match validate_comfy_url(raw_url) {
        Ok(url) => url,
        Err(error) => {
            return ComfyVideoGenerationOptions {
                ok: false,
                title: "ComfyUI URL is invalid".to_owned(),
                message: "Enter a valid ComfyUI URL before loading video options.".to_owned(),
                checkpoints: Vec::new(),
                text_encoders: Vec::new(),
                vae_models: Vec::new(),
                loras: Vec::new(),
                upscale_models: Vec::new(),
                required_nodes: ltx_all_video_required_nodes(),
                missing_nodes: ltx_all_video_required_nodes(),
                detected_nodes: Vec::new(),
                technical_details: Some(error.to_string()),
            };
        }
    };
    let client = match http_client(timeout_ms) {
        Ok(client) => client,
        Err(error) => {
            return ComfyVideoGenerationOptions {
                ok: false,
                title: "ComfyUI video options could not be loaded".to_owned(),
                message: "LocalCreator could not create an HTTP client for ComfyUI.".to_owned(),
                checkpoints: Vec::new(),
                text_encoders: Vec::new(),
                vae_models: Vec::new(),
                loras: Vec::new(),
                upscale_models: Vec::new(),
                required_nodes: ltx_all_video_required_nodes(),
                missing_nodes: ltx_all_video_required_nodes(),
                detected_nodes: Vec::new(),
                technical_details: Some(error),
            };
        }
    };
    let payload = match get_json_endpoint(&client, &base_url, "object_info").await {
        Ok(payload) => payload,
        Err(error) => {
            return ComfyVideoGenerationOptions {
                ok: false,
                title: "ComfyUI object info could not be read".to_owned(),
                message: "LocalCreator could not load /object_info for video options.".to_owned(),
                checkpoints: Vec::new(),
                text_encoders: Vec::new(),
                vae_models: Vec::new(),
                loras: Vec::new(),
                upscale_models: Vec::new(),
                required_nodes: ltx_all_video_required_nodes(),
                missing_nodes: ltx_all_video_required_nodes(),
                detected_nodes: Vec::new(),
                technical_details: Some(error),
            };
        }
    };

    let required_nodes = ltx_all_video_required_nodes();
    let missing_nodes = required_nodes
        .iter()
        .filter(|node| payload.get(node.as_str()).is_none())
        .cloned()
        .collect::<Vec<_>>();
    let detected_nodes = detected_ltx_video_nodes(&payload);
    let checkpoints = get_comfy_model_list(&client, &base_url, "checkpoints")
        .await
        .map(filter_ltx_checkpoint_names)
        .unwrap_or_default();
    let text_encoders = get_comfy_model_list(&client, &base_url, "text_encoders")
        .await
        .map(filter_ltx_text_encoder_names)
        .unwrap_or_default();
    let vae_models = get_comfy_model_list(&client, &base_url, "vae")
        .await
        .map(filter_ltx_model_names)
        .unwrap_or_default();
    let loras = get_comfy_model_list(&client, &base_url, "loras")
        .await
        .map(filter_ltx_lora_names)
        .unwrap_or_default();
    let mut upscale_models = get_comfy_model_list(&client, &base_url, "latent_upscale_models")
        .await
        .map(filter_ltx_model_names)
        .unwrap_or_default();
    upscale_models.extend(
        get_comfy_model_list(&client, &base_url, "upscale_models")
            .await
            .map(filter_ltx_model_names)
            .unwrap_or_default(),
    );
    sort_and_dedup(&mut upscale_models);

    let has_ltx_model = !checkpoints.is_empty();
    let has_text_encoder = !text_encoders.is_empty();
    let has_distilled_lora = loras.iter().any(|model| is_ltx_distilled_lora(model));
    let has_latent_upscaler = !upscale_models.is_empty();
    let has_ltx_node_evidence = missing_nodes.is_empty() || !detected_nodes.is_empty();
    let ok = has_ltx_model
        && has_text_encoder
        && has_distilled_lora
        && has_latent_upscaler
        && has_ltx_node_evidence
        && missing_nodes.is_empty();

    ComfyVideoGenerationOptions {
        ok,
        title: if ok {
            "ComfyUI video options loaded".to_owned()
        } else if !has_ltx_model {
            "No LTX video checkpoint was reported".to_owned()
        } else if !has_text_encoder {
            "No LTX text encoder was reported".to_owned()
        } else if !has_distilled_lora {
            "No LTX distilled LoRA was reported".to_owned()
        } else if !has_latent_upscaler {
            "No LTX latent upscaler was reported".to_owned()
        } else {
            "ComfyUI is missing LTX video nodes".to_owned()
        },
        message: if ok {
            "LocalCreator found LTX video model and node options.".to_owned()
        } else if !has_ltx_model {
            "Expose at least one LTX 2.x checkpoint before rendering video.".to_owned()
        } else if !has_text_encoder {
            "Expose a Gemma/LTX text encoder before rendering video.".to_owned()
        } else if !has_distilled_lora {
            "Expose the LTX-2.3 distilled LoRA used by the official workflow before rendering video."
                .to_owned()
        } else if !has_latent_upscaler {
            "Expose the LTX-2.3 spatial latent upscaler before rendering video.".to_owned()
        } else {
            "Enable the missing official LTX-2.3 video nodes before rendering.".to_owned()
        },
        checkpoints,
        text_encoders,
        vae_models,
        loras,
        upscale_models,
        required_nodes,
        missing_nodes,
        detected_nodes,
        technical_details: None,
    }
}

pub async fn fetch_comfy_ace_step_music_options(
    raw_url: &str,
    timeout_ms: u64,
) -> ComfyAceStepMusicOptions {
    let required_nodes = comfy_ace_step_required_nodes();
    let base_url = match validate_comfy_url(raw_url) {
        Ok(url) => url,
        Err(error) => {
            return ComfyAceStepMusicOptions {
                ok: false,
                title: "ComfyUI URL is invalid".to_owned(),
                message: "Enter a valid ComfyUI URL before loading ACE-Step music options."
                    .to_owned(),
                checkpoints: Vec::new(),
                missing_nodes: required_nodes.clone(),
                required_nodes,
                technical_details: Some(error.to_string()),
            };
        }
    };
    let client = match http_client(timeout_ms) {
        Ok(client) => client,
        Err(error) => {
            return ComfyAceStepMusicOptions {
                ok: false,
                title: "ComfyUI music options could not be loaded".to_owned(),
                message: "LocalCreator could not create an HTTP client for ComfyUI.".to_owned(),
                checkpoints: Vec::new(),
                missing_nodes: required_nodes.clone(),
                required_nodes,
                technical_details: Some(error),
            };
        }
    };
    let payload = match get_json_endpoint(&client, &base_url, "object_info").await {
        Ok(payload) => payload,
        Err(error) => {
            return ComfyAceStepMusicOptions {
                ok: false,
                title: "ComfyUI object info could not be read".to_owned(),
                message: "LocalCreator could not load /object_info for ACE-Step music options."
                    .to_owned(),
                checkpoints: Vec::new(),
                missing_nodes: required_nodes.clone(),
                required_nodes,
                technical_details: Some(error),
            };
        }
    };
    let missing_nodes = required_nodes
        .iter()
        .filter(|node| payload.get(node.as_str()).is_none())
        .cloned()
        .collect::<Vec<_>>();
    let checkpoints = get_comfy_model_list(&client, &base_url, "checkpoints")
        .await
        .map(filter_ace_step_checkpoint_names)
        .unwrap_or_else(|_| {
            filter_ace_step_checkpoint_names(extract_comfy_string_options(
                &payload,
                "CheckpointLoaderSimple",
                "ckpt_name",
            ))
        });
    let ok = missing_nodes.is_empty() && !checkpoints.is_empty();

    ComfyAceStepMusicOptions {
        ok,
        title: if ok {
            "ComfyUI ACE-Step music options loaded".to_owned()
        } else if checkpoints.is_empty() {
            "No ACE-Step checkpoint was reported".to_owned()
        } else {
            "ComfyUI is missing ACE-Step music nodes".to_owned()
        },
        message: if ok {
            "LocalCreator found the ACE-Step ComfyUI workflow requirements.".to_owned()
        } else if checkpoints.is_empty() {
            "Expose an ACE-Step 1.5 checkpoint in ComfyUI before generating music.".to_owned()
        } else {
            "Enable the missing ACE-Step nodes in ComfyUI before generating music.".to_owned()
        },
        checkpoints,
        required_nodes,
        missing_nodes,
        technical_details: None,
    }
}

pub async fn fetch_comfy_hunyuan3d_options(
    raw_url: &str,
    timeout_ms: u64,
) -> ComfyHunyuan3dOptions {
    let required_nodes = comfy_hunyuan3d_required_nodes();
    let base_url = match validate_comfy_url(raw_url) {
        Ok(url) => url,
        Err(error) => {
            return ComfyHunyuan3dOptions {
                ok: false,
                title: "ComfyUI URL is invalid".to_owned(),
                message: "Enter a valid ComfyUI URL before loading Hunyuan3D options.".to_owned(),
                checkpoints: Vec::new(),
                missing_nodes: required_nodes.clone(),
                required_nodes,
                technical_details: Some(error.to_string()),
            };
        }
    };
    let client = match http_client(timeout_ms) {
        Ok(client) => client,
        Err(error) => {
            return ComfyHunyuan3dOptions {
                ok: false,
                title: "ComfyUI 3D options could not be loaded".to_owned(),
                message: "LocalCreator could not create an HTTP client for ComfyUI.".to_owned(),
                checkpoints: Vec::new(),
                missing_nodes: required_nodes.clone(),
                required_nodes,
                technical_details: Some(error),
            };
        }
    };
    let payload = match get_json_endpoint(&client, &base_url, "object_info").await {
        Ok(payload) => payload,
        Err(error) => {
            return ComfyHunyuan3dOptions {
                ok: false,
                title: "ComfyUI object info could not be read".to_owned(),
                message: "LocalCreator could not load /object_info for Hunyuan3D options."
                    .to_owned(),
                checkpoints: Vec::new(),
                missing_nodes: required_nodes.clone(),
                required_nodes,
                technical_details: Some(error),
            };
        }
    };
    let missing_nodes = required_nodes
        .iter()
        .filter(|node| payload.get(node.as_str()).is_none())
        .cloned()
        .collect::<Vec<_>>();
    let checkpoints = get_comfy_model_list(&client, &base_url, "checkpoints")
        .await
        .map(filter_hunyuan3d_checkpoint_names)
        .unwrap_or_else(|_| {
            filter_hunyuan3d_checkpoint_names(extract_comfy_string_options(
                &payload,
                "ImageOnlyCheckpointLoader",
                "ckpt_name",
            ))
        });
    let ok = missing_nodes.is_empty() && !checkpoints.is_empty();

    ComfyHunyuan3dOptions {
        ok,
        title: if ok {
            "ComfyUI Hunyuan3D options loaded".to_owned()
        } else if checkpoints.is_empty() {
            "No compatible Hunyuan3D checkpoint was reported".to_owned()
        } else {
            "ComfyUI is missing Hunyuan3D nodes".to_owned()
        },
        message: if ok {
            "LocalCreator found the Hunyuan3D 2.1 image-to-GLB workflow requirements.".to_owned()
        } else if checkpoints.is_empty() {
            "Expose hunyuan_3d_v2.1.safetensors in ComfyUI before generating a 3D model.".to_owned()
        } else {
            "Enable the missing Hunyuan3D nodes in ComfyUI before generating a 3D model.".to_owned()
        },
        checkpoints,
        required_nodes,
        missing_nodes,
        technical_details: None,
    }
}

pub async fn missing_comfy_nodes(
    raw_url: &str,
    required_nodes: Vec<String>,
    timeout_ms: u64,
) -> Result<Vec<String>, String> {
    let base_url = validate_comfy_url(raw_url).map_err(|error| error.to_string())?;
    let client = http_client(timeout_ms)?;
    let payload = get_json_endpoint(&client, &base_url, "object_info").await?;

    Ok(required_nodes
        .into_iter()
        .filter(|node| payload.get(node.as_str()).is_none())
        .collect())
}

pub fn build_checkpoint_text_to_image_workflow(
    input: &ComfyCheckpointWorkflowInput,
) -> serde_json::Value {
    serde_json::json!({
        "3": {
            "class_type": "KSampler",
            "inputs": {
                "seed": input.seed,
                "steps": input.steps,
                "cfg": input.cfg,
                "sampler_name": input.sampler_name,
                "scheduler": input.scheduler,
                "denoise": 1.0,
                "model": ["4", 0],
                "positive": ["6", 0],
                "negative": ["7", 0],
                "latent_image": ["5", 0]
            }
        },
        "4": {
            "class_type": "CheckpointLoaderSimple",
            "inputs": {
                "ckpt_name": input.checkpoint
            }
        },
        "5": {
            "class_type": "EmptyLatentImage",
            "inputs": {
                "width": input.width,
                "height": input.height,
                "batch_size": 1
            }
        },
        "6": {
            "class_type": "CLIPTextEncode",
            "inputs": {
                "text": input.prompt,
                "clip": ["4", 1]
            }
        },
        "7": {
            "class_type": "CLIPTextEncode",
            "inputs": {
                "text": input.negative_prompt,
                "clip": ["4", 1]
            }
        },
        "8": {
            "class_type": "VAEDecode",
            "inputs": {
                "samples": ["3", 0],
                "vae": ["4", 2]
            }
        },
        "9": {
            "class_type": "SaveImage",
            "inputs": {
                "filename_prefix": input.filename_prefix,
                "images": ["8", 0]
            }
        }
    })
}

pub fn build_comfy_faithful_upscale_workflow(
    input: &ComfyUpscaleWorkflowInput,
) -> serde_json::Value {
    serde_json::json!({
        "1": {
            "class_type": "LoadImage",
            "inputs": {
                "image": input.source_image
            }
        },
        "2": {
            "class_type": "UpscaleModelLoader",
            "inputs": {
                "model_name": input.upscale_model
            }
        },
        "3": {
            "class_type": "ImageUpscaleWithModel",
            "inputs": {
                "upscale_model": ["2", 0],
                "image": ["1", 0]
            }
        },
        "4": {
            "class_type": "ImageScaleBy",
            "inputs": {
                "image": ["3", 0],
                "upscale_method": "lanczos",
                "scale_by": input.post_scale_by
            }
        },
        "5": {
            "class_type": "SaveImage",
            "inputs": {
                "images": ["4", 0],
                "filename_prefix": input.filename_prefix
            }
        }
    })
}

pub fn build_z_image_text_to_image_workflow(input: &ComfyZImageWorkflowInput) -> serde_json::Value {
    match input.profile {
        ComfyZImageWorkflowProfile::Base => build_z_image_base_text_to_image_workflow(input),
        ComfyZImageWorkflowProfile::Turbo => build_z_image_turbo_text_to_image_workflow(input),
    }
}

pub fn build_z_image_integrated_upscale_workflow(
    input: &ComfyZImageIntegratedWorkflowInput,
) -> serde_json::Value {
    serde_json::json!({
        "62": {
            "class_type": "CLIPLoader",
            "inputs": {
                "clip_name": input.text_encoder,
                "type": "lumina2",
                "device": "default"
            }
        },
        "63": {
            "class_type": "VAELoader",
            "inputs": { "vae_name": input.vae_model }
        },
        "65": {
            "class_type": "VAEDecode",
            "inputs": { "samples": ["69", 0], "vae": ["63", 0] }
        },
        "66": {
            "class_type": "UNETLoader",
            "inputs": { "unet_name": input.base_model, "weight_dtype": "default" }
        },
        "67": {
            "class_type": "CLIPTextEncode",
            "inputs": { "text": input.prompt, "clip": ["62", 0] }
        },
        "68": {
            "class_type": "EmptySD3LatentImage",
            "inputs": { "width": input.width, "height": input.height, "batch_size": 1 }
        },
        "69": {
            "class_type": "KSampler",
            "inputs": {
                "seed": input.seed,
                "steps": input.steps,
                "cfg": input.cfg,
                "sampler_name": input.sampler_name,
                "scheduler": input.scheduler,
                "denoise": 1.0,
                "model": ["70", 0],
                "positive": ["67", 0],
                "negative": ["71", 0],
                "latent_image": ["68", 0]
            }
        },
        "70": {
            "class_type": "ModelSamplingAuraFlow",
            "inputs": { "model": ["66", 0], "shift": 3.0 }
        },
        "71": {
            "class_type": "CLIPTextEncode",
            "inputs": { "text": input.negative_prompt, "clip": ["62", 0] }
        },
        "76": {
            "class_type": "UpscaleModelLoader",
            "inputs": { "model_name": input.upscale_model }
        },
        "78": {
            "class_type": "ImageScaleToTotalPixels",
            "inputs": {
                "image": ["65", 0],
                "upscale_method": "lanczos",
                "megapixels": input.upscale_megapixels,
                "resolution_steps": 1
            }
        },
        "79": {
            "class_type": "ImageUpscaleWithModel",
            "inputs": { "upscale_model": ["76", 0], "image": ["78", 0] }
        },
        "81": {
            "class_type": "ImageScaleBy",
            "inputs": {
                "image": ["79", 0],
                "upscale_method": "lanczos",
                "scale_by": 0.5
            }
        },
        "80": {
            "class_type": "VAEEncode",
            "inputs": { "pixels": ["81", 0], "vae": ["93", 0] }
        },
        "90": {
            "class_type": "UNETLoader",
            "inputs": { "unet_name": input.turbo_model, "weight_dtype": "default" }
        },
        "91": {
            "class_type": "CLIPLoader",
            "inputs": {
                "clip_name": input.text_encoder,
                "type": "lumina2",
                "device": "default"
            }
        },
        "92": {
            "class_type": "CLIPTextEncode",
            "inputs": { "text": "masterpiece, 4k", "clip": ["91", 0] }
        },
        "88": {
            "class_type": "CLIPTextEncode",
            "inputs": { "text": "", "clip": ["91", 0] }
        },
        "93": {
            "class_type": "VAELoader",
            "inputs": { "vae_name": input.vae_model }
        },
        "94": {
            "class_type": "ModelSamplingAuraFlow",
            "inputs": { "model": ["90", 0], "shift": 3.0 }
        },
        "89": {
            "class_type": "KSampler",
            "inputs": {
                "seed": input.seed,
                "steps": input.turbo_steps,
                "cfg": 1.0,
                "sampler_name": "dpmpp_2m_sde",
                "scheduler": "beta",
                "denoise": input.turbo_denoise,
                "model": ["94", 0],
                "positive": ["92", 0],
                "negative": ["88", 0],
                "latent_image": ["80", 0]
            }
        },
        "95": {
            "class_type": "VAEDecode",
            "inputs": { "samples": ["89", 0], "vae": ["93", 0] }
        },
        "96": {
            "class_type": "PreviewImage",
            "inputs": { "images": ["95", 0] }
        }
    })
}

pub fn build_comfy_ace_step_music_workflow(
    input: &ComfyAceStepMusicWorkflowInput,
) -> serde_json::Value {
    serde_json::json!({
        "3": {
            "class_type": "KSampler",
            "inputs": {
                "seed": input.seed,
                "steps": input.steps,
                "cfg": 1.0,
                "sampler_name": "euler",
                "scheduler": "simple",
                "denoise": 1.0,
                "model": ["78", 0],
                "positive": ["94", 0],
                "negative": ["47", 0],
                "latent_image": ["98", 0]
            }
        },
        "18": {
            "class_type": "VAEDecodeAudio",
            "inputs": {
                "samples": ["3", 0],
                "vae": ["97", 2]
            }
        },
        "47": {
            "class_type": "ConditioningZeroOut",
            "inputs": {
                "conditioning": ["94", 0]
            }
        },
        "78": {
            "class_type": "ModelSamplingAuraFlow",
            "inputs": {
                "shift": 3.0,
                "model": ["97", 0]
            }
        },
        "94": {
            "class_type": "TextEncodeAceStepAudio1.5",
            "inputs": {
                "tags": input.tags,
                "lyrics": input.lyrics,
                "seed": input.seed,
                "bpm": input.bpm,
                "duration": input.duration_seconds,
                "timesignature": "4",
                "language": input.language,
                "keyscale": "C major",
                "generate_audio_codes": true,
                "cfg_scale": 2.0,
                "temperature": 0.85,
                "top_p": 0.9,
                "top_k": 0,
                "min_p": 0.0,
                "clip": ["97", 1]
            }
        },
        "97": {
            "class_type": "CheckpointLoaderSimple",
            "inputs": {
                "ckpt_name": input.checkpoint
            }
        },
        "98": {
            "class_type": "EmptyAceStep1.5LatentAudio",
            "inputs": {
                "seconds": input.duration_seconds,
                "batch_size": input.batch_size
            }
        },
        "104": {
            "class_type": "SaveAudioMP3",
            "inputs": {
                "filename_prefix": input.filename_prefix,
                "quality": "128k",
                "audio": ["18", 0]
            }
        }
    })
}

pub fn build_comfy_hunyuan3d_workflow(input: &ComfyHunyuan3dWorkflowInput) -> serde_json::Value {
    serde_json::json!({
        "1": {
            "class_type": "ImageOnlyCheckpointLoader",
            "inputs": {
                "ckpt_name": input.checkpoint
            }
        },
        "2": {
            "class_type": "ModelSamplingAuraFlow",
            "inputs": {
                "model": ["1", 0],
                "shift": 1.0
            }
        },
        "3": {
            "class_type": "LoadImage",
            "inputs": {
                "image": input.source_image
            }
        },
        "4": {
            "class_type": "CLIPVisionEncode",
            "inputs": {
                "clip_vision": ["1", 1],
                "image": ["3", 0],
                "crop": "center"
            }
        },
        "5": {
            "class_type": "Hunyuan3Dv2Conditioning",
            "inputs": {
                "clip_vision_output": ["4", 0]
            }
        },
        "6": {
            "class_type": "EmptyLatentHunyuan3Dv2",
            "inputs": {
                "resolution": input.resolution,
                "batch_size": 1
            }
        },
        "7": {
            "class_type": "KSampler",
            "inputs": {
                "model": ["2", 0],
                "seed": input.seed,
                "steps": input.steps,
                "cfg": input.cfg,
                "sampler_name": "euler",
                "scheduler": "normal",
                "positive": ["5", 0],
                "negative": ["5", 1],
                "latent_image": ["6", 0],
                "denoise": 1.0
            }
        },
        "8": {
            "class_type": "VAEDecodeHunyuan3D",
            "inputs": {
                "samples": ["7", 0],
                "vae": ["1", 2],
                "num_chunks": input.num_chunks,
                "octree_resolution": input.octree_resolution
            }
        },
        "9": {
            "class_type": "VoxelToMesh",
            "inputs": {
                "voxel": ["8", 0],
                "algorithm": input.mesh_algorithm,
                "threshold": input.mesh_threshold
            }
        },
        "10": {
            "class_type": "SaveGLB",
            "inputs": {
                "mesh": ["9", 0],
                "filename_prefix": input.filename_prefix
            }
        }
    })
}

pub fn build_ltx_text_to_video_workflow(
    input: &ComfyLtxTextToVideoWorkflowInput,
) -> serde_json::Value {
    build_ltx_official_two_stage_workflow(ComfyLtxOfficialTwoStageWorkflowInput {
        checkpoint: &input.checkpoint,
        text_encoder: &input.text_encoder,
        distilled_lora: &input.distilled_lora,
        latent_upscale_model: &input.latent_upscale_model,
        prompt: &input.prompt,
        negative_prompt: &input.negative_prompt,
        source_image: None,
        source_audio: None,
        seed: input.seed,
        width: input.width,
        height: input.height,
        frame_count: input.frame_count,
        fps: input.fps,
        filename_prefix: &input.filename_prefix,
    })
}

pub fn build_ltx_image_to_video_workflow(
    input: &ComfyLtxImageToVideoWorkflowInput,
) -> serde_json::Value {
    build_ltx_official_two_stage_workflow(ComfyLtxOfficialTwoStageWorkflowInput {
        checkpoint: &input.checkpoint,
        text_encoder: &input.text_encoder,
        distilled_lora: &input.distilled_lora,
        latent_upscale_model: &input.latent_upscale_model,
        prompt: &input.prompt,
        negative_prompt: &input.negative_prompt,
        source_image: Some(&input.source_image),
        source_audio: None,
        seed: input.seed,
        width: input.width,
        height: input.height,
        frame_count: input.frame_count,
        fps: input.fps,
        filename_prefix: &input.filename_prefix,
    })
}

struct ComfyLtxOfficialTwoStageWorkflowInput<'a> {
    checkpoint: &'a str,
    text_encoder: &'a str,
    distilled_lora: &'a str,
    latent_upscale_model: &'a str,
    prompt: &'a str,
    negative_prompt: &'a str,
    source_image: Option<&'a str>,
    source_audio: Option<&'a str>,
    seed: i64,
    width: u32,
    height: u32,
    frame_count: u32,
    fps: u32,
    filename_prefix: &'a str,
}

fn build_ltx_official_two_stage_workflow(
    input: ComfyLtxOfficialTwoStageWorkflowInput<'_>,
) -> serde_json::Value {
    let bypass_image_conditioning = input.source_image.is_none();
    let source_node = match input.source_image {
        Some(source_image) => serde_json::json!({
            "class_type": "LoadImage",
            "inputs": { "image": source_image }
        }),
        None => serde_json::json!({
            "class_type": "EmptyImage",
            "inputs": {
                "width": input.width,
                "height": input.height,
                "batch_size": 1,
                "color": 0
            }
        }),
    };
    let audio_duration_seconds = input.frame_count.saturating_sub(1) as f64 / input.fps as f64;
    let (audio_source_node, audio_latent_reference, audio_conditioning_nodes) =
        match input.source_audio {
            Some(source_audio) => (
                serde_json::json!({
                    "class_type": "LoadAudio",
                    "inputs": { "audio": source_audio }
                }),
                serde_json::json!(["40", 0]),
                vec![
                    (
                        "37",
                        serde_json::json!({
                            "class_type": "TrimAudioDuration",
                            "inputs": {
                                "audio": ["13", 0],
                                "start_index": 0.0,
                                "duration": audio_duration_seconds
                            }
                        }),
                    ),
                    (
                        "38",
                        serde_json::json!({
                            "class_type": "LTXVAudioVAEEncode",
                            "inputs": {
                                "audio": ["37", 0],
                                "audio_vae": ["12", 0]
                            }
                        }),
                    ),
                    (
                        "39",
                        serde_json::json!({
                            "class_type": "SolidMask",
                            "inputs": {
                                "value": 0.0,
                                "width": input.width,
                                "height": input.height
                            }
                        }),
                    ),
                    (
                        "40",
                        serde_json::json!({
                            "class_type": "SetLatentNoiseMask",
                            "inputs": {
                                "samples": ["38", 0],
                                "mask": ["39", 0]
                            }
                        }),
                    ),
                ],
            ),
            None => (
                serde_json::json!({
                    "class_type": "LTXVEmptyLatentAudio",
                    "inputs": {
                        "frames_number": input.frame_count,
                        "frame_rate": input.fps,
                        "batch_size": 1,
                        "audio_vae": ["12", 0]
                    }
                }),
                serde_json::json!(["13", 0]),
                Vec::new(),
            ),
        };

    let mut workflow = serde_json::json!({
        "1": {
            "class_type": "CheckpointLoaderSimple",
            "inputs": { "ckpt_name": input.checkpoint }
        },
        "2": {
            "class_type": "LTXAVTextEncoderLoader",
            "inputs": {
                "text_encoder": input.text_encoder,
                "ckpt_name": input.checkpoint,
                "device": "default"
            }
        },
        "3": {
            "class_type": "CLIPTextEncode",
            "inputs": { "clip": ["2", 0], "text": input.prompt }
        },
        "4": {
            "class_type": "CLIPTextEncode",
            "inputs": { "clip": ["2", 0], "text": input.negative_prompt }
        },
        "5": {
            "class_type": "LTXVConditioning",
            "inputs": {
                "positive": ["3", 0],
                "negative": ["4", 0],
                "frame_rate": input.fps
            }
        },
        "7": {
            "class_type": "ResizeImageMaskNode",
            "inputs": {
                "input": ["6", 0],
                "resize_type": "scale dimensions",
                "resize_type.width": input.width,
                "resize_type.height": input.height,
                "resize_type.crop": "center",
                "scale_method": "lanczos"
            }
        },
        "8": {
            "class_type": "ResizeImagesByLongerEdge",
            "inputs": { "images": ["7", 0], "longer_edge": 1536 }
        },
        "9": {
            "class_type": "LTXVPreprocess",
            "inputs": { "image": ["8", 0], "img_compression": 18 }
        },
        "10": {
            "class_type": "EmptyLTXVLatentVideo",
            "inputs": {
                "width": input.width / 2,
                "height": input.height / 2,
                "length": input.frame_count,
                "batch_size": 1
            }
        },
        "11": {
            "class_type": "LTXVImgToVideoInplace",
            "inputs": {
                "vae": ["1", 2],
                "image": ["9", 0],
                "latent": ["10", 0],
                "strength": 0.7,
                "bypass": bypass_image_conditioning
            }
        },
        "12": {
            "class_type": "LTXVAudioVAELoader",
            "inputs": { "ckpt_name": input.checkpoint }
        },
        "13": audio_source_node,
        "14": {
            "class_type": "LTXVConcatAVLatent",
            "inputs": { "video_latent": ["11", 0], "audio_latent": audio_latent_reference }
        },
        "15": {
            "class_type": "LoraLoaderModelOnly",
            "inputs": {
                "model": ["1", 0],
                "lora_name": input.distilled_lora,
                "strength_model": 0.5
            }
        },
        "16": {
            "class_type": "CFGGuider",
            "inputs": {
                "model": ["15", 0],
                "positive": ["5", 0],
                "negative": ["5", 1],
                "cfg": 1.0
            }
        },
        "17": {
            "class_type": "KSamplerSelect",
            "inputs": { "sampler_name": "euler" }
        },
        "18": {
            "class_type": "ManualSigmas",
            "inputs": {
                "sigmas": "1.0, 0.99375, 0.9875, 0.98125, 0.975, 0.909375, 0.725, 0.421875, 0.0"
            }
        },
        "19": {
            "class_type": "RandomNoise",
            "inputs": { "noise_seed": input.seed }
        },
        "20": {
            "class_type": "SamplerCustomAdvanced",
            "inputs": {
                "noise": ["19", 0],
                "guider": ["16", 0],
                "sampler": ["17", 0],
                "sigmas": ["18", 0],
                "latent_image": ["14", 0]
            }
        },
        "21": {
            "class_type": "LTXVSeparateAVLatent",
            "inputs": { "av_latent": ["20", 0] }
        },
        "22": {
            "class_type": "LatentUpscaleModelLoader",
            "inputs": { "model_name": input.latent_upscale_model }
        },
        "23": {
            "class_type": "LTXVLatentUpsampler",
            "inputs": {
                "samples": ["21", 0],
                "upscale_model": ["22", 0],
                "vae": ["1", 2]
            }
        },
        "24": {
            "class_type": "LTXVImgToVideoInplace",
            "inputs": {
                "vae": ["1", 2],
                "image": ["9", 0],
                "latent": ["23", 0],
                "strength": 1.0,
                "bypass": bypass_image_conditioning
            }
        },
        "25": {
            "class_type": "LTXVConcatAVLatent",
            "inputs": { "video_latent": ["24", 0], "audio_latent": ["21", 1] }
        },
        "26": {
            "class_type": "LTXVCropGuides",
            "inputs": {
                "positive": ["5", 0],
                "negative": ["5", 1],
                "latent": ["21", 0]
            }
        },
        "27": {
            "class_type": "CFGGuider",
            "inputs": {
                "model": ["15", 0],
                "positive": ["26", 0],
                "negative": ["26", 1],
                "cfg": 1.0
            }
        },
        "28": {
            "class_type": "KSamplerSelect",
            "inputs": { "sampler_name": "euler" }
        },
        "29": {
            "class_type": "ManualSigmas",
            "inputs": { "sigmas": "0.85, 0.7250, 0.4219, 0.0" }
        },
        "30": {
            "class_type": "RandomNoise",
            "inputs": { "noise_seed": 42 }
        },
        "31": {
            "class_type": "SamplerCustomAdvanced",
            "inputs": {
                "noise": ["30", 0],
                "guider": ["27", 0],
                "sampler": ["28", 0],
                "sigmas": ["29", 0],
                "latent_image": ["25", 0]
            }
        },
        "32": {
            "class_type": "LTXVSeparateAVLatent",
            "inputs": { "av_latent": ["31", 0] }
        },
        "33": {
            "class_type": "VAEDecodeTiled",
            "inputs": {
                "samples": ["32", 0],
                "vae": ["1", 2],
                "tile_size": 768,
                "overlap": 64,
                "temporal_size": 4096,
                "temporal_overlap": 4
            }
        },
        "34": {
            "class_type": "LTXVAudioVAEDecode",
            "inputs": { "samples": ["32", 1], "audio_vae": ["12", 0] }
        },
        "35": {
            "class_type": "CreateVideo",
            "inputs": {
                "images": ["33", 0],
                "audio": ["34", 0],
                "fps": input.fps,
                "bit_depth": 8
            }
        },
        "36": {
            "class_type": "SaveVideo",
            "inputs": {
                "video": ["35", 0],
                "filename_prefix": input.filename_prefix,
                "format": "mp4",
                "codec": "h264"
            }
        }
    });

    workflow
        .as_object_mut()
        .expect("LTX workflow must be a JSON object")
        .insert("6".to_owned(), source_node);
    for (node_id, node) in audio_conditioning_nodes {
        workflow
            .as_object_mut()
            .expect("LTX workflow must be a JSON object")
            .insert(node_id.to_owned(), node);
    }
    workflow
}

pub fn build_ltx_ia2v_workflow(input: &ComfyLtxIa2vWorkflowInput) -> serde_json::Value {
    build_ltx_official_two_stage_workflow(ComfyLtxOfficialTwoStageWorkflowInput {
        checkpoint: &input.checkpoint,
        text_encoder: &input.text_encoder,
        distilled_lora: &input.distilled_lora,
        latent_upscale_model: &input.latent_upscale_model,
        prompt: &input.prompt,
        negative_prompt: &input.negative_prompt,
        source_image: Some(&input.source_image),
        source_audio: Some(&input.source_audio),
        seed: input.seed,
        width: input.width,
        height: input.height,
        frame_count: input.frame_count,
        fps: input.fps,
        filename_prefix: &input.filename_prefix,
    })
}

fn build_z_image_base_text_to_image_workflow(
    input: &ComfyZImageWorkflowInput,
) -> serde_json::Value {
    serde_json::json!({
        "62": {
            "class_type": "CLIPLoader",
            "inputs": {
                "clip_name": input.text_encoder,
                "type": "lumina2",
                "device": "default"
            }
        },
        "63": {
            "class_type": "VAELoader",
            "inputs": {
                "vae_name": input.vae_model
            }
        },
        "65": {
            "class_type": "VAEDecode",
            "inputs": {
                "samples": ["69", 0],
                "vae": ["63", 0]
            }
        },
        "66": {
            "class_type": "UNETLoader",
            "inputs": {
                "unet_name": input.diffusion_model,
                "weight_dtype": "default"
            }
        },
        "67": {
            "class_type": "CLIPTextEncode",
            "inputs": {
                "text": input.prompt,
                "clip": ["62", 0]
            }
        },
        "68": {
            "class_type": "EmptySD3LatentImage",
            "inputs": {
                "width": input.width,
                "height": input.height,
                "batch_size": 1
            }
        },
        "69": {
            "class_type": "KSampler",
            "inputs": {
                "seed": input.seed,
                "steps": input.steps,
                "cfg": input.cfg,
                "sampler_name": input.sampler_name,
                "scheduler": input.scheduler,
                "denoise": 1.0,
                "model": ["70", 0],
                "positive": ["67", 0],
                "negative": ["71", 0],
                "latent_image": ["68", 0]
            }
        },
        "70": {
            "class_type": "ModelSamplingAuraFlow",
            "inputs": {
                "model": ["66", 0],
                "shift": 3
            }
        },
        "71": {
            "class_type": "CLIPTextEncode",
            "inputs": {
                "text": input.negative_prompt,
                "clip": ["62", 0]
            }
        },
        "72": {
            "class_type": "SaveImage",
            "inputs": {
                "filename_prefix": input.filename_prefix,
                "images": ["65", 0]
            }
        }
    })
}

fn build_z_image_turbo_text_to_image_workflow(
    input: &ComfyZImageWorkflowInput,
) -> serde_json::Value {
    serde_json::json!({
        "3": {
            "class_type": "KSampler",
            "inputs": {
                "seed": input.seed,
                "steps": input.steps,
                "cfg": input.cfg,
                "sampler_name": input.sampler_name,
                "scheduler": input.scheduler,
                "denoise": 1.0,
                "model": ["11", 0],
                "positive": ["27", 0],
                "negative": ["33", 0],
                "latent_image": ["13", 0]
            }
        },
        "8": {
            "class_type": "VAEDecode",
            "inputs": {
                "samples": ["3", 0],
                "vae": ["29", 0]
            }
        },
        "9": {
            "class_type": "SaveImage",
            "inputs": {
                "filename_prefix": input.filename_prefix,
                "images": ["8", 0]
            }
        },
        "11": {
            "class_type": "ModelSamplingAuraFlow",
            "inputs": {
                "model": ["28", 0],
                "shift": 3
            }
        },
        "13": {
            "class_type": "EmptySD3LatentImage",
            "inputs": {
                "width": input.width,
                "height": input.height,
                "batch_size": 1
            }
        },
        "27": {
            "class_type": "CLIPTextEncode",
            "inputs": {
                "text": input.prompt,
                "clip": ["30", 0]
            }
        },
        "28": {
            "class_type": "UNETLoader",
            "inputs": {
                "unet_name": input.diffusion_model,
                "weight_dtype": "default"
            }
        },
        "29": {
            "class_type": "VAELoader",
            "inputs": {
                "vae_name": input.vae_model
            }
        },
        "30": {
            "class_type": "CLIPLoader",
            "inputs": {
                "clip_name": input.text_encoder,
                "type": "lumina2",
                "device": "default"
            }
        },
        "33": {
            "class_type": "ConditioningZeroOut",
            "inputs": {
                "conditioning": ["27", 0]
            }
        }
    })
}

pub async fn wait_for_comfy_history_outputs(
    raw_url: &str,
    prompt_id: &str,
    timeout_ms: u64,
    poll_interval_ms: u64,
) -> ComfyHistoryResult {
    let started = Instant::now();
    let timeout = Duration::from_millis(timeout_ms.max(1));

    loop {
        let result = fetch_comfy_history(raw_url, prompt_id, 30_000).await;
        if result.ok && !result.outputs.is_empty() {
            return result;
        }
        if is_terminal_history_failure(&result) {
            return result;
        }

        if started.elapsed() >= timeout {
            let details = result.technical_details.unwrap_or_else(|| {
                "ComfyUI did not report output files before timeout.".to_owned()
            });
            return history_error(
                prompt_id,
                "ComfyUI generation output timed out",
                "ComfyUI accepted the workflow, but no image output was available before the wait limit.",
                Some(details),
            );
        }

        time::sleep(Duration::from_millis(poll_interval_ms.max(100))).await;
    }
}

pub async fn download_comfy_output(
    raw_url: &str,
    output: &ComfyOutputReference,
    timeout_ms: u64,
) -> Result<Vec<u8>, String> {
    let base_url = validate_comfy_url(raw_url).map_err(|error| error.to_string())?;
    let client = http_client(timeout_ms)?;
    let mut url = base_url
        .join("view")
        .map_err(|error| format!("Endpoint URL could not be built: {error}"))?;
    {
        let mut query = url.query_pairs_mut();
        query.append_pair("filename", &output.filename);
        query.append_pair("subfolder", &output.subfolder);
        query.append_pair("type", &output.output_type);
    }

    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| error.to_string())?;
    let status = response.status();
    if !status.is_success() {
        return Err(format_status(status));
    }

    response
        .bytes()
        .await
        .map(|bytes| bytes.to_vec())
        .map_err(|error| error.to_string())
}

async fn tcp_preflight(
    url: &Url,
    timeout_ms: u64,
    started: Instant,
) -> Option<ComfyConnectionResult> {
    let host = url.host_str()?;
    let port = url.port_or_known_default()?;
    let address = format!("{host}:{port}");
    let timeout = Duration::from_millis(timeout_ms.max(1));

    let connect = async {
        let mut last_error: Option<std::io::Error> = None;
        let addresses = tokio::net::lookup_host(&address).await?;

        for socket_addr in addresses {
            match TcpStream::connect(socket_addr).await {
                Ok(_) => return Ok(()),
                Err(error) => last_error = Some(error),
            }
        }

        Err(last_error.unwrap_or_else(|| {
            std::io::Error::new(ErrorKind::AddrNotAvailable, "no socket address resolved")
        }))
    };

    match time::timeout(timeout, connect).await {
        Ok(Ok(())) => None,
        Ok(Err(error)) => Some(connection_error_result(url, error, started.elapsed())),
        Err(_) => Some(result(
            false,
            ComfyConnectionStatus::Timeout,
            "ComfyUI connection timed out",
            "Check that ComfyUI is running and that the server URL is correct.",
            Some("TCP preflight timed out".to_owned()),
            url.to_string(),
            started.elapsed(),
        )),
    }
}

fn http_client(timeout_ms: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_millis(timeout_ms.max(1)))
        .build()
        .map_err(|error| error.to_string())
}

fn checkpoint_t2i_required_nodes() -> Vec<String> {
    CHECKPOINT_T2I_REQUIRED_NODES
        .iter()
        .map(|node| (*node).to_owned())
        .collect()
}

pub fn z_image_integrated_upscale_required_nodes() -> Vec<String> {
    Z_IMAGE_INTEGRATED_UPSCALE_REQUIRED_NODES
        .iter()
        .map(|node| (*node).to_owned())
        .collect()
}

pub fn comfy_upscale_required_nodes() -> Vec<String> {
    UPSCALE_REQUIRED_NODES
        .iter()
        .map(|node| (*node).to_owned())
        .collect()
}

pub fn ltx_t2v_required_nodes() -> Vec<String> {
    LTX_VIDEO_REQUIRED_NODES
        .iter()
        .map(|node| (*node).to_owned())
        .collect()
}

pub fn ltx_i2v_required_nodes() -> Vec<String> {
    LTX_I2V_REQUIRED_NODES
        .iter()
        .map(|node| (*node).to_owned())
        .collect()
}

pub fn ltx_ia2v_required_nodes() -> Vec<String> {
    LTX_IA2V_REQUIRED_NODES
        .iter()
        .map(|node| (*node).to_owned())
        .collect()
}

fn ltx_all_video_required_nodes() -> Vec<String> {
    let mut nodes = ltx_t2v_required_nodes();
    for node in ltx_i2v_required_nodes()
        .into_iter()
        .chain(ltx_ia2v_required_nodes())
    {
        if !nodes.contains(&node) {
            nodes.push(node);
        }
    }
    nodes
}

pub fn comfy_ace_step_required_nodes() -> Vec<String> {
    ACE_STEP_MUSIC_REQUIRED_NODES
        .iter()
        .map(|node| (*node).to_owned())
        .collect()
}

pub fn comfy_hunyuan3d_required_nodes() -> Vec<String> {
    HUNYUAN3D_REQUIRED_NODES
        .iter()
        .map(|node| (*node).to_owned())
        .collect()
}

fn is_faithful_upscale_model(model_name: &str) -> bool {
    let normalized = model_name.to_ascii_lowercase();
    !normalized.contains("ltx") && !normalized.contains("latent")
}

fn filter_faithful_upscale_model_names(models: Vec<String>) -> Vec<String> {
    let mut filtered = models
        .into_iter()
        .filter(|model| is_faithful_upscale_model(model))
        .collect::<Vec<_>>();
    sort_and_dedup(&mut filtered);
    filtered
}

fn is_z_image_base_model(model_name: &str) -> bool {
    let normalized = model_name.to_ascii_lowercase();
    normalized.contains("zimagebase") || normalized.contains("z_image_base")
}

fn is_z_image_turbo_model(model_name: &str) -> bool {
    model_name.to_ascii_lowercase().contains("z_image_turbo")
}

fn is_ltx_model(model_name: &str) -> bool {
    model_name.to_ascii_lowercase().contains("ltx")
}

fn is_ltx_distilled_lora(model_name: &str) -> bool {
    let normalized = model_name.to_ascii_lowercase();
    normalized.contains("ltx")
        && normalized.contains("distill")
        && !normalized.contains("id-lora")
        && !normalized.contains("idlora")
}

fn is_ltx_checkpoint(model_name: &str) -> bool {
    let normalized = model_name.to_ascii_lowercase();
    is_ltx_model(model_name) || normalized.contains("10eros") || normalized.contains("sulphur")
}

fn is_ltx_text_encoder(model_name: &str) -> bool {
    let normalized = model_name.to_ascii_lowercase();
    normalized.contains("gemma") || normalized.contains("ltx")
}

fn filter_ltx_checkpoint_names(models: Vec<String>) -> Vec<String> {
    let mut filtered = models
        .into_iter()
        .filter(|model| is_ltx_checkpoint(model))
        .collect::<Vec<_>>();
    sort_and_dedup(&mut filtered);
    filtered
}

fn filter_ace_step_checkpoint_names(models: Vec<String>) -> Vec<String> {
    let mut filtered = models
        .into_iter()
        .filter(|model| {
            let normalized = model.to_ascii_lowercase();
            normalized.contains("ace_step") || normalized.contains("acestep")
        })
        .collect::<Vec<_>>();
    sort_and_dedup(&mut filtered);
    filtered
}

fn filter_hunyuan3d_checkpoint_names(models: Vec<String>) -> Vec<String> {
    let mut filtered = models
        .into_iter()
        .filter(|model| model.to_ascii_lowercase().contains("hunyuan_3d_v2.1"))
        .collect::<Vec<_>>();
    filtered.sort();
    filtered.dedup();
    filtered
}

fn filter_ltx_model_names(models: Vec<String>) -> Vec<String> {
    let mut filtered = models
        .into_iter()
        .filter(|model| is_ltx_model(model))
        .collect::<Vec<_>>();
    sort_and_dedup(&mut filtered);
    filtered
}

fn filter_ltx_lora_names(models: Vec<String>) -> Vec<String> {
    let mut filtered = models
        .into_iter()
        .filter(|model| is_ltx_distilled_lora(model))
        .collect::<Vec<_>>();
    sort_and_dedup(&mut filtered);
    filtered
}

fn filter_ltx_text_encoder_names(models: Vec<String>) -> Vec<String> {
    let mut filtered = models
        .into_iter()
        .filter(|model| is_ltx_text_encoder(model))
        .collect::<Vec<_>>();
    sort_and_dedup(&mut filtered);
    filtered
}

fn detected_ltx_video_nodes(payload: &serde_json::Value) -> Vec<String> {
    let mut nodes = payload
        .as_object()
        .into_iter()
        .flat_map(|object| object.keys())
        .filter(|node| node.to_ascii_lowercase().contains("ltx"))
        .cloned()
        .collect::<Vec<_>>();
    sort_and_dedup(&mut nodes);
    nodes
}

fn sort_and_dedup(values: &mut Vec<String>) {
    values.sort();
    values.dedup();
}

async fn get_comfy_model_list(
    client: &reqwest::Client,
    base_url: &Url,
    model_folder: &str,
) -> Result<Vec<String>, String> {
    let endpoint = format!("models/{model_folder}");
    let payload = get_json_endpoint(client, base_url, &endpoint).await?;
    let mut models = match payload {
        serde_json::Value::Array(items) => items
            .into_iter()
            .filter_map(|item| item.as_str().map(str::to_owned))
            .collect::<Vec<_>>(),
        serde_json::Value::Object(object) => object
            .get("models")
            .or_else(|| object.get("value"))
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str)
            .map(str::to_owned)
            .collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    models.sort();
    models.dedup();

    if models.is_empty() {
        Err(format!("/models/{model_folder} did not return model names"))
    } else {
        Ok(models)
    }
}

fn extract_comfy_string_options(
    payload: &serde_json::Value,
    class_type: &str,
    input_name: &str,
) -> Vec<String> {
    let Some(option_value) = payload
        .get(class_type)
        .and_then(|node| node.get("input"))
        .and_then(|input| input.get("required"))
        .and_then(|required| required.get(input_name))
        .and_then(|definition| definition.as_array())
        .and_then(|definition| definition.first())
    else {
        return Vec::new();
    };

    let mut options = option_value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .map(str::to_owned)
        .collect::<Vec<_>>();
    options.sort();
    options.dedup();
    options
}

fn comfy_history_execution_error(history_entry: &serde_json::Value) -> Option<String> {
    let status = history_entry.get("status")?;
    let status_str = status
        .get("status_str")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if status_str != "error" && !contains_execution_error_message(status) {
        return None;
    }

    status
        .get("messages")
        .and_then(serde_json::Value::as_array)
        .and_then(|messages| {
            messages.iter().find_map(|message| {
                let message = message.as_array()?;
                let message_type = message.first().and_then(serde_json::Value::as_str)?;
                if message_type == "execution_error" {
                    return message.get(1).map(serde_json::Value::to_string);
                }
                None
            })
        })
        .or_else(|| Some(status.to_string()))
}

fn contains_execution_error_message(status: &serde_json::Value) -> bool {
    status
        .get("messages")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|messages| {
            messages.iter().any(|message| {
                message
                    .as_array()
                    .and_then(|message| message.first())
                    .and_then(serde_json::Value::as_str)
                    == Some("execution_error")
            })
        })
}

fn comfy_history_completed_successfully(history_entry: &serde_json::Value) -> bool {
    let Some(status) = history_entry.get("status") else {
        return false;
    };
    status
        .get("completed")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
        && status.get("status_str").and_then(serde_json::Value::as_str) == Some("success")
}

fn is_terminal_history_failure(result: &ComfyHistoryResult) -> bool {
    matches!(
        result.title.as_str(),
        "ComfyUI generation failed"
            | "ComfyUI completed without outputs"
            | "ComfyUI completed without image outputs"
    )
}

async fn inspect_object_info(
    client: &reqwest::Client,
    base_url: &Url,
    required_nodes: Vec<String>,
) -> ComfyObjectInfoInspection {
    let payload = match get_json_endpoint(client, base_url, "object_info").await {
        Ok(payload) => payload,
        Err(error) => return object_info_error(Some(error)),
    };

    let Some(object) = payload.as_object() else {
        return object_info_error(Some(
            "/object_info returned JSON, but not a top-level object.".to_owned(),
        ));
    };

    let mut node_names = object.keys().cloned().collect::<Vec<_>>();
    node_names.sort();

    let missing_nodes = required_nodes
        .iter()
        .filter(|node| !object.contains_key(*node))
        .cloned()
        .collect::<Vec<_>>();

    let sample_nodes = node_names.iter().take(8).cloned().collect::<Vec<_>>();

    ComfyObjectInfoInspection {
        ok: true,
        title: if missing_nodes.is_empty() {
            "ComfyUI object info is available".to_owned()
        } else {
            "ComfyUI is missing required nodes".to_owned()
        },
        message: if missing_nodes.is_empty() {
            "LocalCreator read /object_info successfully.".to_owned()
        } else {
            "Install or enable the missing ComfyUI nodes before running matching plugins."
                .to_owned()
        },
        node_count: node_names.len(),
        required_nodes,
        missing_nodes,
        sample_nodes,
        technical_details: None,
    }
}

async fn inspect_queue(client: &reqwest::Client, base_url: &Url) -> ComfyQueueInspection {
    let payload = match get_json_endpoint(client, base_url, "queue").await {
        Ok(payload) => payload,
        Err(error) => {
            return ComfyQueueInspection {
                ok: false,
                title: "ComfyUI queue could not be read".to_owned(),
                message: "LocalCreator reached ComfyUI but could not inspect /queue.".to_owned(),
                running_count: 0,
                pending_count: 0,
                technical_details: Some(error),
            };
        }
    };

    let Some(object) = payload.as_object() else {
        return ComfyQueueInspection {
            ok: false,
            title: "ComfyUI queue response was not recognized".to_owned(),
            message: "/queue returned JSON, but not the expected top-level object.".to_owned(),
            running_count: 0,
            pending_count: 0,
            technical_details: Some(payload.to_string()),
        };
    };

    let running_count = object
        .get("queue_running")
        .and_then(serde_json::Value::as_array)
        .map_or(0, Vec::len);
    let pending_count = object
        .get("queue_pending")
        .and_then(serde_json::Value::as_array)
        .map_or(0, Vec::len);

    ComfyQueueInspection {
        ok: true,
        title: "ComfyUI queue is readable".to_owned(),
        message: "LocalCreator read /queue without modifying the external ComfyUI process."
            .to_owned(),
        running_count,
        pending_count,
        technical_details: None,
    }
}

async fn get_json_endpoint(
    client: &reqwest::Client,
    base_url: &Url,
    endpoint: &str,
) -> Result<serde_json::Value, String> {
    let url = base_url
        .join(endpoint)
        .map_err(|error| format!("Endpoint URL could not be built: {error}"))?;
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| error.to_string())?;
    let status = response.status();
    if !status.is_success() {
        return Err(format_status(status));
    }

    response
        .json::<serde_json::Value>()
        .await
        .map_err(|error| error.to_string())
}

async fn post_json_endpoint(
    client: &reqwest::Client,
    base_url: &Url,
    endpoint: &str,
    payload: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    let url = base_url
        .join(endpoint)
        .map_err(|error| format!("Endpoint URL could not be built: {error}"))?;
    let response = client
        .post(url)
        .json(payload)
        .send()
        .await
        .map_err(|error| error.to_string())?;
    let status = response.status();
    if !status.is_success() {
        return Err(format_status(status));
    }

    response
        .json::<serde_json::Value>()
        .await
        .map_err(|error| error.to_string())
}

fn history_error(
    prompt_id: &str,
    title: &str,
    message: &str,
    technical_details: Option<String>,
) -> ComfyHistoryResult {
    ComfyHistoryResult {
        ok: false,
        title: title.to_owned(),
        message: message.to_owned(),
        prompt_id: prompt_id.to_owned(),
        outputs: Vec::new(),
        raw_output_count: 0,
        technical_details,
    }
}

fn object_info_not_run() -> ComfyObjectInfoInspection {
    ComfyObjectInfoInspection {
        ok: false,
        title: "ComfyUI object info was not inspected".to_owned(),
        message: "Run a successful connection test before inspecting runtime metadata.".to_owned(),
        node_count: 0,
        required_nodes: Vec::new(),
        missing_nodes: Vec::new(),
        sample_nodes: Vec::new(),
        technical_details: None,
    }
}

fn object_info_error(technical_details: Option<String>) -> ComfyObjectInfoInspection {
    ComfyObjectInfoInspection {
        ok: false,
        title: "ComfyUI object info could not be read".to_owned(),
        message: "LocalCreator reached ComfyUI but could not inspect /object_info.".to_owned(),
        node_count: 0,
        required_nodes: Vec::new(),
        missing_nodes: Vec::new(),
        sample_nodes: Vec::new(),
        technical_details,
    }
}

fn queue_not_run() -> ComfyQueueInspection {
    ComfyQueueInspection {
        ok: false,
        title: "ComfyUI queue was not inspected".to_owned(),
        message: "Run a successful connection test before inspecting queue metadata.".to_owned(),
        running_count: 0,
        pending_count: 0,
        technical_details: None,
    }
}

fn connection_error_result(
    url: &Url,
    error: std::io::Error,
    elapsed: Duration,
) -> ComfyConnectionResult {
    match error.kind() {
        ErrorKind::ConnectionRefused => result(
            false,
            ComfyConnectionStatus::ConnectionRefused,
            "ComfyUI is not reachable",
            "Start ComfyUI or update the server URL, then run the connection test again.",
            Some(error.to_string()),
            url.to_string(),
            elapsed,
        ),
        ErrorKind::TimedOut => result(
            false,
            ComfyConnectionStatus::Timeout,
            "ComfyUI connection timed out",
            "Check that ComfyUI is running and that the server URL is correct.",
            Some(error.to_string()),
            url.to_string(),
            elapsed,
        ),
        _ => result(
            false,
            ComfyConnectionStatus::UnexpectedResponse,
            "ComfyUI connection failed",
            "The server responded in an unexpected way. Check the technical details if needed.",
            Some(error.to_string()),
            url.to_string(),
            elapsed,
        ),
    }
}

fn looks_like_system_stats(payload: &serde_json::Value) -> bool {
    payload
        .as_object()
        .map(|object| object.contains_key("system") || object.contains_key("devices"))
        .unwrap_or(false)
}

fn result(
    ok: bool,
    status: ComfyConnectionStatus,
    title: &str,
    message: &str,
    technical_details: Option<String>,
    server_url: String,
    elapsed: Duration,
) -> ComfyConnectionResult {
    ComfyConnectionResult {
        ok,
        status,
        title: title.to_owned(),
        message: message.to_owned(),
        technical_details,
        server_url,
        elapsed_ms: elapsed.as_millis(),
    }
}

fn format_status(status: StatusCode) -> String {
    format!(
        "HTTP {} {}",
        status.as_u16(),
        status.canonical_reason().unwrap_or("")
    )
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::*;

    #[test]
    fn validates_comfy_urls() {
        assert!(validate_comfy_url("http://127.0.0.1:8188").is_ok());
        assert_eq!(validate_comfy_url(""), Err(ComfyUrlError::Empty));
        assert_eq!(
            validate_comfy_url("ftp://127.0.0.1"),
            Err(ComfyUrlError::UnsupportedScheme)
        );
        assert_eq!(
            validate_comfy_url("http://user:pass@127.0.0.1:8188"),
            Err(ComfyUrlError::ContainsCredentials)
        );
    }

    #[test]
    fn classifies_connection_refused_errors() {
        let url = Url::parse("http://127.0.0.1:8188").unwrap();
        let outcome = connection_error_result(
            &url,
            std::io::Error::new(ErrorKind::ConnectionRefused, "connection refused"),
            Duration::from_millis(1),
        );

        assert!(!outcome.ok);
        assert_eq!(outcome.status, ComfyConnectionStatus::ConnectionRefused);
    }

    #[test]
    fn builds_checkpoint_workflow() {
        let workflow = build_checkpoint_text_to_image_workflow(&ComfyCheckpointWorkflowInput {
            checkpoint: "model.safetensors".to_owned(),
            prompt: "a studio portrait".to_owned(),
            negative_prompt: "blurry".to_owned(),
            seed: 123,
            width: 512,
            height: 512,
            steps: 20,
            cfg: 7.0,
            sampler_name: "euler".to_owned(),
            scheduler: "normal".to_owned(),
            filename_prefix: "LocalCreator_demo".to_owned(),
        });

        assert_eq!(
            workflow["4"]["inputs"]["ckpt_name"].as_str(),
            Some("model.safetensors")
        );
        assert_eq!(workflow["3"]["inputs"]["seed"].as_i64(), Some(123));
        assert_eq!(
            workflow["9"]["inputs"]["filename_prefix"].as_str(),
            Some("LocalCreator_demo")
        );
    }

    #[test]
    fn builds_faithful_upscale_workflow() {
        let workflow = build_comfy_faithful_upscale_workflow(&ComfyUpscaleWorkflowInput {
            upscale_model: "RealESRGAN_x4plus.safetensors".to_owned(),
            source_image: "LocalCreator/source.png".to_owned(),
            post_scale_by: 0.5,
            filename_prefix: "LocalCreator_upscale".to_owned(),
        });

        assert_eq!(workflow["1"]["class_type"], "LoadImage");
        assert_eq!(workflow["2"]["class_type"], "UpscaleModelLoader");
        assert_eq!(workflow["3"]["class_type"], "ImageUpscaleWithModel");
        assert_eq!(workflow["4"]["inputs"]["scale_by"], 0.5);
        assert_eq!(workflow["4"]["inputs"]["upscale_method"], "lanczos");
        assert_eq!(workflow["5"]["class_type"], "SaveImage");
    }

    #[test]
    fn builds_z_image_turbo_workflow() {
        let workflow = build_z_image_text_to_image_workflow(&ComfyZImageWorkflowInput {
            profile: ComfyZImageWorkflowProfile::Turbo,
            diffusion_model: "z_image_turbo_bf16.safetensors".to_owned(),
            text_encoder: "qwen_3_4b.safetensors".to_owned(),
            vae_model: "ae.safetensors".to_owned(),
            prompt: "a studio portrait".to_owned(),
            negative_prompt: "blurry".to_owned(),
            seed: 123,
            width: 1024,
            height: 1024,
            steps: 8,
            cfg: 1.0,
            sampler_name: "res_multistep".to_owned(),
            scheduler: "simple".to_owned(),
            filename_prefix: "LocalCreator_zimage".to_owned(),
        });

        assert_eq!(
            workflow["28"]["inputs"]["unet_name"].as_str(),
            Some("z_image_turbo_bf16.safetensors")
        );
        assert_eq!(
            workflow["30"]["inputs"]["clip_name"].as_str(),
            Some("qwen_3_4b.safetensors")
        );
        assert_eq!(workflow["30"]["inputs"]["type"].as_str(), Some("lumina2"));
        assert_eq!(
            workflow["29"]["inputs"]["vae_name"].as_str(),
            Some("ae.safetensors")
        );
        assert_eq!(
            workflow["3"]["inputs"]["sampler_name"].as_str(),
            Some("res_multistep")
        );
        assert_eq!(
            workflow["9"]["inputs"]["filename_prefix"].as_str(),
            Some("LocalCreator_zimage")
        );
    }

    #[test]
    fn builds_z_image_base_workflow() {
        let workflow = build_z_image_text_to_image_workflow(&ComfyZImageWorkflowInput {
            profile: ComfyZImageWorkflowProfile::Base,
            diffusion_model: "zImageBase_base.safetensors".to_owned(),
            text_encoder: "qwen_3_4b.safetensors".to_owned(),
            vae_model: "ae.safetensors".to_owned(),
            prompt: "a studio portrait".to_owned(),
            negative_prompt: "blurry".to_owned(),
            seed: 123,
            width: 1024,
            height: 1024,
            steps: 25,
            cfg: 4.0,
            sampler_name: "res_multistep".to_owned(),
            scheduler: "simple".to_owned(),
            filename_prefix: "LocalCreator_zimage_base".to_owned(),
        });

        assert_eq!(
            workflow["66"]["inputs"]["unet_name"].as_str(),
            Some("zImageBase_base.safetensors")
        );
        assert_eq!(workflow["71"]["inputs"]["text"].as_str(), Some("blurry"));
        assert_eq!(workflow["69"]["inputs"]["cfg"].as_f64(), Some(4.0));
        assert_eq!(
            workflow["72"]["inputs"]["filename_prefix"].as_str(),
            Some("LocalCreator_zimage_base")
        );
    }

    #[test]
    fn builds_z_image_integrated_upscale_workflow() {
        let workflow =
            build_z_image_integrated_upscale_workflow(&ComfyZImageIntegratedWorkflowInput {
                base_model: "zImageBase_base.safetensors".to_owned(),
                turbo_model: "z_image_turbo_bf16.safetensors".to_owned(),
                text_encoder: "qwen_3_4b.safetensors".to_owned(),
                vae_model: "ae.safetensors".to_owned(),
                upscale_model: "RealESRGAN_x4plus.safetensors".to_owned(),
                prompt: "a studio portrait".to_owned(),
                negative_prompt: "blurry".to_owned(),
                seed: 123,
                width: 1024,
                height: 1024,
                steps: 25,
                cfg: 4.0,
                sampler_name: "res_multistep".to_owned(),
                scheduler: "simple".to_owned(),
                upscale_megapixels: 1.0,
                turbo_steps: 5,
                turbo_denoise: 0.35,
                filename_prefix: "LocalCreator_integrated".to_owned(),
            });

        assert_eq!(
            workflow["66"]["inputs"]["unet_name"],
            "zImageBase_base.safetensors"
        );
        assert_eq!(workflow["78"]["class_type"], "ImageScaleToTotalPixels");
        assert_eq!(workflow["78"]["inputs"]["megapixels"], 1.0);
        assert_eq!(workflow["79"]["class_type"], "ImageUpscaleWithModel");
        assert_eq!(workflow["81"]["class_type"], "ImageScaleBy");
        assert_eq!(workflow["81"]["inputs"]["scale_by"], 0.5);
        assert_eq!(workflow["80"]["class_type"], "VAEEncode");
        assert_eq!(
            workflow["90"]["inputs"]["unet_name"],
            "z_image_turbo_bf16.safetensors"
        );
        assert_eq!(workflow["92"]["inputs"]["text"], "masterpiece, 4k");
        assert_eq!(workflow["88"]["inputs"]["text"], "");
        assert_eq!(workflow["89"]["inputs"]["steps"], 5);
        assert_eq!(workflow["89"]["inputs"]["sampler_name"], "dpmpp_2m_sde");
        assert_eq!(workflow["89"]["inputs"]["scheduler"], "beta");
        assert_eq!(workflow["89"]["inputs"]["denoise"], 0.35);
        assert_eq!(workflow["96"]["class_type"], "PreviewImage");
        assert_eq!(workflow["96"]["inputs"]["images"][0], "95");
        assert!(workflow.get("172").is_none());
    }

    #[test]
    fn builds_comfy_ace_step_music_workflow() {
        let workflow = build_comfy_ace_step_music_workflow(&ComfyAceStepMusicWorkflowInput {
            checkpoint: "ace_step_1.5_turbo_aio.safetensors".to_owned(),
            tags: "warm cinematic pop with clear vocals".to_owned(),
            lyrics: "[Verse]\nSing through the city lights".to_owned(),
            seed: 31,
            bpm: 120,
            duration_seconds: 60,
            language: "en".to_owned(),
            steps: 8,
            batch_size: 1,
            filename_prefix: "audio/LocalCreator_music".to_owned(),
        });

        assert_eq!(
            workflow["97"]["inputs"]["ckpt_name"].as_str(),
            Some("ace_step_1.5_turbo_aio.safetensors")
        );
        assert_eq!(
            workflow["94"]["class_type"].as_str(),
            Some("TextEncodeAceStepAudio1.5")
        );
        assert_eq!(workflow["94"]["inputs"]["seed"].as_i64(), Some(31));
        assert_eq!(
            workflow["94"]["inputs"]["lyrics"].as_str(),
            Some("[Verse]\nSing through the city lights")
        );
        assert_eq!(workflow["94"]["inputs"]["duration"].as_u64(), Some(60));
        assert_eq!(workflow["98"]["inputs"]["seconds"].as_u64(), Some(60));
        assert_eq!(workflow["104"]["class_type"].as_str(), Some("SaveAudioMP3"));
        assert_eq!(
            workflow["104"]["inputs"]["filename_prefix"].as_str(),
            Some("audio/LocalCreator_music")
        );
    }

    #[test]
    fn builds_comfy_hunyuan3d_workflow() {
        let workflow = build_comfy_hunyuan3d_workflow(&ComfyHunyuan3dWorkflowInput {
            checkpoint: "hunyuan_3d_v2.1.safetensors".to_owned(),
            source_image: "LocalCreator/source.png".to_owned(),
            seed: 731,
            resolution: 3072,
            steps: 20,
            cfg: 5.0,
            octree_resolution: 192,
            num_chunks: 8000,
            mesh_algorithm: "surface net".to_owned(),
            mesh_threshold: 0.6,
            filename_prefix: "3d/LocalCreator_model".to_owned(),
        });

        assert_eq!(
            workflow["1"]["class_type"].as_str(),
            Some("ImageOnlyCheckpointLoader")
        );
        assert_eq!(
            workflow["1"]["inputs"]["ckpt_name"].as_str(),
            Some("hunyuan_3d_v2.1.safetensors")
        );
        assert_eq!(
            workflow["3"]["inputs"]["image"].as_str(),
            Some("LocalCreator/source.png")
        );
        assert_eq!(workflow["6"]["inputs"]["resolution"].as_u64(), Some(3072));
        assert_eq!(
            workflow["8"]["inputs"]["octree_resolution"].as_u64(),
            Some(192)
        );
        assert_eq!(workflow["9"]["class_type"].as_str(), Some("VoxelToMesh"));
        assert_eq!(workflow["10"]["class_type"].as_str(), Some("SaveGLB"));
        assert_eq!(
            workflow["10"]["inputs"]["filename_prefix"].as_str(),
            Some("3d/LocalCreator_model")
        );
    }

    #[test]
    fn builds_ltx_text_to_video_workflow() {
        let workflow = build_ltx_text_to_video_workflow(&ComfyLtxTextToVideoWorkflowInput {
            checkpoint: "ltx-2.3-22b-dev-fp8.safetensors".to_owned(),
            text_encoder: "gemma_3_12B_it_fp4_mixed.safetensors".to_owned(),
            distilled_lora:
                "ltx_2.3_22b_distilled_1.1_lora_dynamic_fro09_avg_rank_111_bf16.safetensors"
                    .to_owned(),
            latent_upscale_model: "ltx-2.3-spatial-upscaler-x2-1.1.safetensors".to_owned(),
            prompt: "a calm studio shot".to_owned(),
            negative_prompt: "blurry".to_owned(),
            seed: 123,
            width: 512,
            height: 320,
            frame_count: 25,
            fps: 24,
            output_format: "mp4".to_owned(),
            filename_prefix: "video/LocalCreator_ltx".to_owned(),
        });

        assert_eq!(
            workflow["1"]["inputs"]["ckpt_name"].as_str(),
            Some("ltx-2.3-22b-dev-fp8.safetensors")
        );
        assert_eq!(
            workflow["2"]["inputs"]["text_encoder"].as_str(),
            Some("gemma_3_12B_it_fp4_mixed.safetensors")
        );
        assert_eq!(workflow["6"]["class_type"].as_str(), Some("EmptyImage"));
        assert_eq!(
            workflow["7"]["inputs"]["resize_type.width"].as_u64(),
            Some(512)
        );
        assert_eq!(workflow["10"]["inputs"]["length"].as_u64(), Some(25));
        assert_eq!(workflow["11"]["inputs"]["bypass"].as_bool(), Some(true));
        assert_eq!(
            workflow["22"]["inputs"]["model_name"].as_str(),
            Some("ltx-2.3-spatial-upscaler-x2-1.1.safetensors")
        );
        assert_eq!(
            workflow["34"]["class_type"].as_str(),
            Some("LTXVAudioVAEDecode")
        );
        assert_eq!(
            workflow["36"]["inputs"]["filename_prefix"].as_str(),
            Some("video/LocalCreator_ltx")
        );
        assert!(workflow.get("37").is_none());
    }

    #[test]
    fn builds_ltx_image_to_video_workflow() {
        let workflow = build_ltx_image_to_video_workflow(&ComfyLtxImageToVideoWorkflowInput {
            checkpoint: "ltx-2.3-22b-dev-fp8.safetensors".to_owned(),
            text_encoder: "gemma_3_12B_it_fp4_mixed.safetensors".to_owned(),
            distilled_lora:
                "ltx_2.3_22b_distilled_1.1_lora_dynamic_fro09_avg_rank_111_bf16.safetensors"
                    .to_owned(),
            latent_upscale_model: "ltx-2.3-spatial-upscaler-x2-1.1.safetensors".to_owned(),
            prompt: "subtle head movement".to_owned(),
            negative_prompt: "blurry".to_owned(),
            source_image: "LocalCreator/source.png".to_owned(),
            seed: 123,
            width: 512,
            height: 320,
            frame_count: 25,
            fps: 24,
            output_format: "mp4".to_owned(),
            filename_prefix: "video/LocalCreator_i2v".to_owned(),
        });

        assert_eq!(workflow["6"]["class_type"].as_str(), Some("LoadImage"));
        assert_eq!(
            workflow["6"]["inputs"]["image"].as_str(),
            Some("LocalCreator/source.png")
        );
        assert_eq!(
            workflow["11"]["class_type"].as_str(),
            Some("LTXVImgToVideoInplace")
        );
        assert_eq!(workflow["11"]["inputs"]["strength"].as_f64(), Some(0.7));
        assert_eq!(workflow["11"]["inputs"]["bypass"].as_bool(), Some(false));
        assert_eq!(workflow["24"]["inputs"]["bypass"].as_bool(), Some(false));
        assert_eq!(
            workflow["31"]["class_type"].as_str(),
            Some("SamplerCustomAdvanced")
        );
        assert_eq!(
            workflow["36"]["inputs"]["filename_prefix"].as_str(),
            Some("video/LocalCreator_i2v")
        );
        assert!(workflow.get("37").is_none());
    }

    #[test]
    fn builds_ltx_ia2v_workflow() {
        let workflow = build_ltx_ia2v_workflow(&ComfyLtxIa2vWorkflowInput {
            checkpoint: "ltx-2.3-22b-dev-fp8.safetensors".to_owned(),
            text_encoder: "gemma_3_12B_it_fp4_mixed.safetensors".to_owned(),
            distilled_lora:
                "ltx_2.3_22b_distilled_1.1_lora_dynamic_fro09_avg_rank_111_bf16.safetensors"
                    .to_owned(),
            latent_upscale_model: "ltx-2.3-spatial-upscaler-x2-1.1.safetensors".to_owned(),
            prompt: "[VISUAL]: speaking to camera".to_owned(),
            negative_prompt: "blurry".to_owned(),
            source_image: "LocalCreator/source.png".to_owned(),
            source_audio: "LocalCreator/source.wav".to_owned(),
            seed: 123,
            width: 512,
            height: 512,
            frame_count: 121,
            fps: 25,
            output_format: "mp4".to_owned(),
            filename_prefix: "video/LocalCreator_ia2v".to_owned(),
        });

        assert_eq!(
            workflow["1"]["class_type"].as_str(),
            Some("CheckpointLoaderSimple")
        );
        assert_eq!(
            workflow["6"]["inputs"]["image"].as_str(),
            Some("LocalCreator/source.png")
        );
        assert_eq!(workflow["13"]["class_type"].as_str(), Some("LoadAudio"));
        assert_eq!(
            workflow["13"]["inputs"]["audio"].as_str(),
            Some("LocalCreator/source.wav")
        );
        assert_eq!(
            workflow["37"]["class_type"].as_str(),
            Some("TrimAudioDuration")
        );
        assert_eq!(workflow["37"]["inputs"]["duration"].as_f64(), Some(4.8));
        assert_eq!(
            workflow["38"]["class_type"].as_str(),
            Some("LTXVAudioVAEEncode")
        );
        assert_eq!(
            workflow["40"]["class_type"].as_str(),
            Some("SetLatentNoiseMask")
        );
        assert_eq!(
            workflow["14"]["inputs"]["audio_latent"],
            serde_json::json!(["40", 0])
        );
        assert_eq!(
            workflow["22"]["inputs"]["model_name"].as_str(),
            Some("ltx-2.3-spatial-upscaler-x2-1.1.safetensors")
        );
        assert_eq!(
            workflow["31"]["class_type"].as_str(),
            Some("SamplerCustomAdvanced")
        );
        assert_eq!(
            workflow["36"]["inputs"]["filename_prefix"].as_str(),
            Some("video/LocalCreator_ia2v")
        );
    }

    #[test]
    fn builds_twenty_second_ltx_ia2v_workflow() {
        let workflow = build_ltx_ia2v_workflow(&ComfyLtxIa2vWorkflowInput {
            checkpoint: "ltx-2.3-22b-dev-fp8.safetensors".to_owned(),
            text_encoder: "gemma_3_12B_it_fp4_mixed.safetensors".to_owned(),
            distilled_lora: "ltx-distilled.safetensors".to_owned(),
            latent_upscale_model: "ltx-spatial-upscaler.safetensors".to_owned(),
            prompt: "speaking to camera".to_owned(),
            negative_prompt: "blurry".to_owned(),
            source_image: "LocalCreator/source.png".to_owned(),
            source_audio: "LocalCreator/source.wav".to_owned(),
            seed: 123,
            width: 1280,
            height: 768,
            frame_count: 481,
            fps: 24,
            output_format: "mp4".to_owned(),
            filename_prefix: "video/LocalCreator_ia2v_20s".to_owned(),
        });

        assert_eq!(workflow["10"]["inputs"]["length"].as_u64(), Some(481));
        assert_eq!(workflow["37"]["inputs"]["duration"].as_f64(), Some(20.0));
        assert_eq!(workflow["35"]["inputs"]["fps"].as_u64(), Some(24));
    }

    #[tokio::test]
    async fn reports_timeout() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let (_preflight, _) = listener.accept().await.unwrap();
            let (_stream, _) = listener.accept().await.unwrap();
            tokio::time::sleep(Duration::from_millis(500)).await;
        });

        let outcome = test_comfy_connection(&format!("http://{addr}"), 50).await;
        handle.abort();

        assert!(!outcome.ok);
        assert_eq!(outcome.status, ComfyConnectionStatus::Timeout);
    }

    #[tokio::test]
    async fn accepts_system_stats_json() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let (_preflight, _) = listener.accept().await.unwrap();
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buffer = [0_u8; 1024];
            let _ = stream.read(&mut buffer).await.unwrap();
            let body = r#"{"system":{"os":"nt"},"devices":[]}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        });

        let outcome = test_comfy_connection(&format!("http://{addr}"), 500).await;
        handle.await.unwrap();

        assert!(outcome.ok);
        assert_eq!(outcome.status, ComfyConnectionStatus::Connected);
    }

    #[tokio::test]
    async fn rejects_unexpected_json() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let (_preflight, _) = listener.accept().await.unwrap();
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buffer = [0_u8; 1024];
            let _ = stream.read(&mut buffer).await.unwrap();
            let body = r#"{"hello":"world"}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        });

        let outcome = test_comfy_connection(&format!("http://{addr}"), 500).await;
        handle.await.unwrap();

        assert!(!outcome.ok);
        assert_eq!(outcome.status, ComfyConnectionStatus::UnexpectedResponse);
    }

    #[tokio::test]
    async fn inspects_object_info_and_queue() {
        let (addr, handle) = spawn_mock_comfy_server(false).await;

        let outcome = inspect_comfy_runtime(
            &format!("http://{addr}"),
            vec![
                "CheckpointLoaderSimple".to_owned(),
                "MissingCustomNode".to_owned(),
            ],
            500,
        )
        .await;
        handle.await.unwrap();

        assert!(!outcome.ok);
        assert!(outcome.connection.ok);
        assert!(outcome.object_info.ok);
        assert_eq!(outcome.object_info.node_count, 2);
        assert_eq!(outcome.object_info.missing_nodes, vec!["MissingCustomNode"]);
        assert_eq!(outcome.queue.running_count, 1);
        assert_eq!(outcome.queue.pending_count, 2);
    }

    #[tokio::test]
    async fn reports_queue_endpoint_failure_without_mutating_comfy() {
        let (addr, handle) = spawn_mock_comfy_server(true).await;

        let outcome =
            inspect_comfy_runtime(&format!("http://{addr}"), vec!["KSampler".to_owned()], 500)
                .await;
        handle.await.unwrap();

        assert!(!outcome.ok);
        assert!(outcome.object_info.ok);
        assert!(!outcome.queue.ok);
        assert_eq!(outcome.queue.running_count, 0);
    }

    #[tokio::test]
    async fn loads_image_generation_options() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            for _ in 0..6 {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut buffer = [0_u8; 4096];
                let bytes_read = stream.read(&mut buffer).await.unwrap();
                let request = String::from_utf8_lossy(&buffer[..bytes_read]);
                let request_line = request.lines().next().unwrap_or_default();
                let body = if request_line.contains("GET /models/diffusion_models ") {
                    r#"["zImageBase_base.safetensors","z_image_turbo_bf16.safetensors","flux2_dev.safetensors"]"#
                } else if request_line.contains("GET /models/checkpoints ") {
                    r#"["dream.safetensors","sd15.ckpt"]"#
                } else if request_line.contains("GET /models/text_encoders ") {
                    r#"["qwen_3_4b.safetensors"]"#
                } else if request_line.contains("GET /models/vae ") {
                    r#"["ae.safetensors"]"#
                } else if request_line.contains("GET /models/upscale_models ") {
                    r#"["RealESRGAN_x4plus.safetensors","ltx-2.3-spatial-upscaler-x2-1.1.safetensors"]"#
                } else {
                    r#"{
                        "CheckpointLoaderSimple":{"input":{"required":{"ckpt_name":[["dream.safetensors","sd15.ckpt"]]}}},
                        "UNETLoader":{"input":{"required":{"unet_name":[["zImageBase_base.safetensors","z_image_turbo_bf16.safetensors"]]}}},
                        "CLIPLoader":{"input":{"required":{"clip_name":[["qwen_3_4b.safetensors"]]}}},
                        "VAELoader":{"input":{"required":{"vae_name":[["ae.safetensors"]]}}},
                        "KSampler":{"input":{"required":{"sampler_name":[["euler","res_multistep"]],"scheduler":[["normal","simple"]]}}},
                        "CLIPTextEncode":{},
                        "ConditioningZeroOut":{},
                        "EmptySD3LatentImage":{},
                        "EmptyLatentImage":{},
                        "ModelSamplingAuraFlow":{},
                        "VAEDecode":{},
                        "ImageScaleToTotalPixels":{},
                        "UpscaleModelLoader":{},
                        "ImageUpscaleWithModel":{},
                        "ImageScaleBy":{},
                        "VAEEncode":{},
                        "PreviewImage":{},
                        "SaveImage":{}
                    }"#
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(response.as_bytes()).await.unwrap();
            }
        });

        let options = fetch_comfy_image_generation_options(&format!("http://{addr}"), 500).await;
        handle.await.unwrap();

        assert!(options.ok);
        assert_eq!(
            options.diffusion_models,
            vec![
                "flux2_dev.safetensors",
                "zImageBase_base.safetensors",
                "z_image_turbo_bf16.safetensors"
            ]
        );
        assert_eq!(options.checkpoints, vec!["dream.safetensors", "sd15.ckpt"]);
        assert_eq!(options.text_encoders, vec!["qwen_3_4b.safetensors"]);
        assert_eq!(options.vae_models, vec!["ae.safetensors"]);
        assert_eq!(
            options.upscale_models,
            vec!["RealESRGAN_x4plus.safetensors"]
        );
        assert_eq!(options.samplers, vec!["euler", "res_multistep"]);
        assert_eq!(options.schedulers, vec!["normal", "simple"]);
    }

    #[tokio::test]
    async fn loads_video_generation_options() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            for _ in 0..7 {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut buffer = [0_u8; 4096];
                let bytes_read = stream.read(&mut buffer).await.unwrap();
                let request = String::from_utf8_lossy(&buffer[..bytes_read]);
                let request_line = request.lines().next().unwrap_or_default();
                let body = if request_line.contains("GET /models/checkpoints ") {
                    r#"["dream.safetensors","ltx-2.3-22b-dev.safetensors","ltx-2.3-22b-distilled-1.1.safetensors","10Eros_v1_bf16.safetensors","sulphur_dev_bf16.safetensors"]"#
                } else if request_line.contains("GET /models/text_encoders ") {
                    r#"["clip_l.safetensors","gemma_3_12B_it_fp4_mixed.safetensors"]"#
                } else if request_line.contains("GET /models/vae ") {
                    r#"["ae.safetensors","taeltx2_3.safetensors"]"#
                } else if request_line.contains("GET /models/loras ") {
                    r#"["portrait.safetensors","id-lora-celebvhq-ltx2.3.safetensors","ltx_2.3_22b_distilled_1.1_lora_dynamic_fro09_avg_rank_111_bf16.safetensors"]"#
                } else if request_line.contains("GET /models/latent_upscale_models ") {
                    r#"["ltx-2.3-spatial-upscaler-x2-1.1.safetensors"]"#
                } else if request_line.contains("GET /models/upscale_models ") {
                    r#"["4x_foolhardy.safetensors","ltx-2.3-spatial-upscaler-x1.5-1.0.safetensors"]"#
                } else {
                    r#"{
                        "CheckpointLoaderSimple":{},
                        "LTXAVTextEncoderLoader":{},
                        "CLIPTextEncode":{},
                        "LTXVConditioning":{},
                        "EmptyLTXVLatentVideo":{},
                        "EmptyImage":{},
                        "LoadImage":{},
                        "LTXVImgToVideoInplace":{},
                        "LTXVAudioVAELoader":{},
                        "LTXVEmptyLatentAudio":{},
                        "LoadAudio":{},
                        "TrimAudioDuration":{},
                        "LTXVAudioVAEEncode":{},
                        "SolidMask":{},
                        "SetLatentNoiseMask":{},
                        "LTXVConcatAVLatent":{},
                        "LTXVSeparateAVLatent":{},
                        "LoraLoaderModelOnly":{},
                        "CFGGuider":{},
                        "KSamplerSelect":{},
                        "ManualSigmas":{},
                        "RandomNoise":{},
                        "SamplerCustomAdvanced":{},
                        "LTXVCropGuides":{},
                        "LatentUpscaleModelLoader":{},
                        "LTXVLatentUpsampler":{},
                        "LTXVPreprocess":{},
                        "ResizeImagesByLongerEdge":{},
                        "ResizeImageMaskNode":{},
                        "VAEDecodeTiled":{},
                        "LTXVAudioVAEDecode":{},
                        "CreateVideo":{},
                        "SaveVideo":{}
                    }"#
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(response.as_bytes()).await.unwrap();
            }
        });

        let options = fetch_comfy_video_generation_options(&format!("http://{addr}"), 500).await;
        handle.await.unwrap();

        assert!(options.ok);
        assert_eq!(
            options.checkpoints,
            vec![
                "10Eros_v1_bf16.safetensors",
                "ltx-2.3-22b-dev.safetensors",
                "ltx-2.3-22b-distilled-1.1.safetensors",
                "sulphur_dev_bf16.safetensors"
            ]
        );
        assert_eq!(
            options.text_encoders,
            vec!["gemma_3_12B_it_fp4_mixed.safetensors"]
        );
        assert_eq!(options.vae_models, vec!["taeltx2_3.safetensors"]);
        assert_eq!(
            options.loras,
            vec!["ltx_2.3_22b_distilled_1.1_lora_dynamic_fro09_avg_rank_111_bf16.safetensors"]
        );
        assert_eq!(
            options.upscale_models,
            vec![
                "ltx-2.3-spatial-upscaler-x1.5-1.0.safetensors",
                "ltx-2.3-spatial-upscaler-x2-1.1.safetensors"
            ]
        );
        assert!(options.missing_nodes.is_empty());
        assert!(options
            .required_nodes
            .contains(&"LTXVAudioVAEEncode".to_owned()));
        assert!(options
            .detected_nodes
            .contains(&"LTXAVTextEncoderLoader".to_owned()));
    }

    #[tokio::test]
    async fn loads_comfy_ace_step_music_options() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut buffer = [0_u8; 4096];
                let bytes_read = stream.read(&mut buffer).await.unwrap();
                let request = String::from_utf8_lossy(&buffer[..bytes_read]);
                let request_line = request.lines().next().unwrap_or_default();
                let body = if request_line.contains("GET /models/checkpoints ") {
                    r#"["dream.safetensors","ace_step_1.5_turbo_aio.safetensors","acestep_v1.5_base.safetensors"]"#
                } else {
                    r#"{
                        "CheckpointLoaderSimple":{},
                        "ModelSamplingAuraFlow":{},
                        "TextEncodeAceStepAudio1.5":{},
                        "ConditioningZeroOut":{},
                        "EmptyAceStep1.5LatentAudio":{},
                        "KSampler":{},
                        "VAEDecodeAudio":{},
                        "SaveAudioMP3":{}
                    }"#
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(response.as_bytes()).await.unwrap();
            }
        });

        let options = fetch_comfy_ace_step_music_options(&format!("http://{addr}"), 500).await;
        handle.await.unwrap();

        assert!(options.ok);
        assert_eq!(
            options.checkpoints,
            vec![
                "ace_step_1.5_turbo_aio.safetensors",
                "acestep_v1.5_base.safetensors"
            ]
        );
        assert!(options.missing_nodes.is_empty());
    }

    #[tokio::test]
    async fn loads_comfy_hunyuan3d_options() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut buffer = [0_u8; 4096];
                let bytes_read = stream.read(&mut buffer).await.unwrap();
                let request = String::from_utf8_lossy(&buffer[..bytes_read]);
                let request_line = request.lines().next().unwrap_or_default();
                let body = if request_line.contains("GET /models/checkpoints ") {
                    r#"["dream.safetensors","hunyuan_3d_v2.1.safetensors","hunyuan3d-dit-v2_fp16.safetensors"]"#
                } else {
                    r#"{
                        "ImageOnlyCheckpointLoader":{},
                        "ModelSamplingAuraFlow":{},
                        "LoadImage":{},
                        "CLIPVisionEncode":{},
                        "Hunyuan3Dv2Conditioning":{},
                        "EmptyLatentHunyuan3Dv2":{},
                        "KSampler":{},
                        "VAEDecodeHunyuan3D":{},
                        "VoxelToMesh":{},
                        "SaveGLB":{}
                    }"#
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(response.as_bytes()).await.unwrap();
            }
        });

        let options = fetch_comfy_hunyuan3d_options(&format!("http://{addr}"), 500).await;
        handle.await.unwrap();

        assert!(options.ok);
        assert_eq!(options.checkpoints, vec!["hunyuan_3d_v2.1.safetensors"]);
        assert!(options.missing_nodes.is_empty());
    }

    #[tokio::test]
    async fn submits_prompt_collects_history_and_interrupts() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            for _ in 0..4 {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut buffer = [0_u8; 4096];
                let bytes_read = stream.read(&mut buffer).await.unwrap();
                let request = String::from_utf8_lossy(&buffer[..bytes_read]);
                let request_line = request.lines().next().unwrap_or_default();
                let (status, body) = if request_line.contains("POST /prompt ") {
                    (
                        "200 OK",
                        r#"{"prompt_id":"prompt-1","number":1,"node_errors":{}}"#,
                    )
                } else if request_line.contains("GET /history/prompt-1 ") {
                    (
                        "200 OK",
                        r#"{"prompt-1":{"outputs":{"9":{"images":[{"filename":"result.png","subfolder":"localcreator","type":"output"}]}}}}"#,
                    )
                } else if request_line.contains("GET /view?") {
                    ("200 OK", "fake-png")
                } else if request_line.contains("POST /interrupt ") {
                    ("200 OK", r#"{}"#)
                } else {
                    ("404 Not Found", r#"{"error":"not found"}"#)
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(response.as_bytes()).await.unwrap();
            }
        });

        let submit = submit_comfy_prompt(
            &format!("http://{addr}"),
            serde_json::json!({"1":{"class_type":"TestNode","inputs":{}}}),
            Some("client-1".to_owned()),
            500,
        )
        .await;
        assert!(submit.ok);
        assert_eq!(submit.prompt_id.as_deref(), Some("prompt-1"));
        assert_eq!(submit.client_id, "client-1");

        let history = fetch_comfy_history(&format!("http://{addr}"), "prompt-1", 500).await;
        assert!(history.ok);
        assert_eq!(history.outputs.len(), 1);
        assert_eq!(history.outputs[0].filename, "result.png");

        let bytes =
            download_comfy_output(&format!("http://{addr}"), &history.outputs[0], 500).await;
        assert_eq!(bytes.unwrap(), b"fake-png");

        let interrupt = interrupt_comfy(&format!("http://{addr}"), 500).await;
        assert!(interrupt.ok);

        handle.await.unwrap();
    }

    #[tokio::test]
    async fn reports_comfy_history_execution_errors() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buffer = [0_u8; 4096];
            let _ = stream.read(&mut buffer).await.unwrap();
            let body = r#"{"prompt-1":{"outputs":{},"status":{"status_str":"error","completed":true,"messages":[["execution_error",{"node_id":"69","exception_message":"model mismatch"}]]}}}"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        });

        let history = fetch_comfy_history(&format!("http://{addr}"), "prompt-1", 500).await;
        handle.await.unwrap();

        assert!(!history.ok);
        assert_eq!(history.title, "ComfyUI generation failed");
        assert!(history
            .technical_details
            .as_deref()
            .unwrap_or_default()
            .contains("model mismatch"));
    }

    async fn spawn_mock_comfy_server(
        queue_fails: bool,
    ) -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = tokio::spawn(async move {
            for _ in 0..4 {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut buffer = [0_u8; 2048];
                let bytes_read = stream.read(&mut buffer).await.unwrap();
                if bytes_read == 0 {
                    continue;
                }

                let request = String::from_utf8_lossy(&buffer[..bytes_read]);
                let request_line = request.lines().next().unwrap_or_default();
                let (status, body) = if request_line.contains("GET /system_stats ") {
                    ("200 OK", r#"{"system":{"os":"nt"},"devices":[]}"#)
                } else if request_line.contains("GET /object_info ") {
                    ("200 OK", r#"{"CheckpointLoaderSimple":{},"KSampler":{}}"#)
                } else if request_line.contains("GET /queue ") && queue_fails {
                    ("500 Internal Server Error", r#"{"error":"boom"}"#)
                } else if request_line.contains("GET /queue ") {
                    (
                        "200 OK",
                        r#"{"queue_running":[["running"]],"queue_pending":[["one"],["two"]]}"#,
                    )
                } else {
                    ("404 Not Found", r#"{"error":"not found"}"#)
                };

                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    body.len(),
                    body
                );
                stream.write_all(response.as_bytes()).await.unwrap();
            }
        });

        (addr, handle)
    }
}
