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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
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
    pub checkpoints: Vec<String>,
    pub samplers: Vec<String>,
    pub schedulers: Vec<String>,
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

const CHECKPOINT_T2I_REQUIRED_NODES: &[&str] = &[
    "CheckpointLoaderSimple",
    "CLIPTextEncode",
    "EmptyLatentImage",
    "KSampler",
    "VAEDecode",
    "SaveImage",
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
    let Some(outputs) = history_entry
        .get("outputs")
        .and_then(serde_json::Value::as_object)
    else {
        return history_error(
            prompt_id,
            "ComfyUI history did not include outputs",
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
                checkpoints: Vec::new(),
                samplers: Vec::new(),
                schedulers: Vec::new(),
                required_nodes: checkpoint_t2i_required_nodes(),
                missing_nodes: checkpoint_t2i_required_nodes(),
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
                checkpoints: Vec::new(),
                samplers: Vec::new(),
                schedulers: Vec::new(),
                required_nodes: checkpoint_t2i_required_nodes(),
                missing_nodes: checkpoint_t2i_required_nodes(),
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
                checkpoints: Vec::new(),
                samplers: Vec::new(),
                schedulers: Vec::new(),
                required_nodes: checkpoint_t2i_required_nodes(),
                missing_nodes: checkpoint_t2i_required_nodes(),
                technical_details: Some(error),
            };
        }
    };

    let missing_nodes = checkpoint_t2i_required_nodes()
        .into_iter()
        .filter(|node| payload.get(node).is_none())
        .collect::<Vec<_>>();
    let checkpoints = extract_comfy_string_options(&payload, "CheckpointLoaderSimple", "ckpt_name");
    let samplers = extract_comfy_string_options(&payload, "KSampler", "sampler_name");
    let schedulers = extract_comfy_string_options(&payload, "KSampler", "scheduler");
    let ok = missing_nodes.is_empty() && !checkpoints.is_empty();

    ComfyImageGenerationOptions {
        ok,
        title: if ok {
            "ComfyUI image options loaded".to_owned()
        } else if checkpoints.is_empty() && missing_nodes.is_empty() {
            "No checkpoint models were reported".to_owned()
        } else {
            "ComfyUI is missing image generation nodes".to_owned()
        },
        message: if ok {
            "LocalCreator found standard checkpoint text-to-image options.".to_owned()
        } else if checkpoints.is_empty() && missing_nodes.is_empty() {
            "Install or expose at least one checkpoint model before generating an image.".to_owned()
        } else {
            "Enable the missing standard ComfyUI nodes before using the checkpoint smoke workflow."
                .to_owned()
        },
        checkpoints,
        samplers,
        schedulers,
        required_nodes: checkpoint_t2i_required_nodes(),
        missing_nodes,
        technical_details: None,
    }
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
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut buffer = [0_u8; 2048];
            let _ = stream.read(&mut buffer).await.unwrap();
            let body = r#"{
                "CheckpointLoaderSimple":{"input":{"required":{"ckpt_name":[["dream.safetensors","sd15.ckpt"]]}}},
                "KSampler":{"input":{"required":{"sampler_name":[["euler","dpmpp_2m"]],"scheduler":[["normal","karras"]]}}},
                "CLIPTextEncode":{},
                "EmptyLatentImage":{},
                "VAEDecode":{},
                "SaveImage":{}
            }"#;
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        });

        let options = fetch_comfy_image_generation_options(&format!("http://{addr}"), 500).await;
        handle.await.unwrap();

        assert!(options.ok);
        assert_eq!(options.checkpoints, vec!["dream.safetensors", "sd15.ckpt"]);
        assert_eq!(options.samplers, vec!["dpmpp_2m", "euler"]);
        assert_eq!(options.schedulers, vec!["karras", "normal"]);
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
