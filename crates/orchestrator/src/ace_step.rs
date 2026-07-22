use std::path::{Path, PathBuf};
use std::time::Instant;

use reqwest::{StatusCode, Url};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AceStepUrlError {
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
pub struct AceStepConnectionResult {
    pub ok: bool,
    pub title: String,
    pub message: String,
    pub server_url: String,
    pub elapsed_ms: u128,
    pub service: Option<String>,
    pub version: Option<String>,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AceStepModelInfo {
    pub name: String,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default)]
    pub is_loaded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AceStepMusicOptions {
    pub ok: bool,
    pub title: String,
    pub message: String,
    pub server_url: String,
    pub models: Vec<String>,
    pub default_model: Option<String>,
    pub technical_details: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AceStepTaskSubmitResult {
    pub task_id: String,
    pub status: Option<String>,
    pub queue_position: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AceStepTaskPollResult {
    pub task_id: String,
    pub status: i64,
    pub result: Option<Vec<AceStepGeneratedAudio>>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AceStepGeneratedAudio {
    pub file: String,
    pub seed_value: Option<String>,
    pub dit_model: Option<String>,
    pub lm_model: Option<String>,
    pub prompt: Option<String>,
    pub lyrics: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AceStepLaunchSpec {
    EmbeddedPython {
        root_path: PathBuf,
        python_path: PathBuf,
        api_server_path: PathBuf,
    },
    UvProject {
        root_path: PathBuf,
    },
    WindowsBatch {
        root_path: PathBuf,
        launcher_path: PathBuf,
    },
}

pub fn resolve_ace_step_launch_spec(root_path: &Path) -> Result<AceStepLaunchSpec, String> {
    if !root_path.is_absolute() {
        return Err("ACE-Step folder must be an absolute path.".to_owned());
    }
    if !root_path.is_dir() {
        return Err("ACE-Step folder does not exist or is not a directory.".to_owned());
    }

    let python_path = root_path.join("python_embedded").join("python.exe");
    let api_server_path = root_path.join("acestep").join("api_server.py");
    if python_path.is_file() && api_server_path.is_file() {
        return Ok(AceStepLaunchSpec::EmbeddedPython {
            root_path: root_path.to_path_buf(),
            python_path,
            api_server_path,
        });
    }

    if root_path.join("pyproject.toml").is_file() {
        return Ok(AceStepLaunchSpec::UvProject {
            root_path: root_path.to_path_buf(),
        });
    }

    let launcher_path = root_path.join("start_api_server.bat");
    if launcher_path.is_file() {
        return Ok(AceStepLaunchSpec::WindowsBatch {
            root_path: root_path.to_path_buf(),
            launcher_path,
        });
    }

    Err(
        "ACE-Step folder must contain python_embedded\\python.exe and acestep\\api_server.py, pyproject.toml, or start_api_server.bat."
            .to_owned(),
    )
}

#[derive(Debug, Deserialize)]
struct AceStepEnvelope<T> {
    data: T,
    code: i64,
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AceStepHealthData {
    status: Option<String>,
    service: Option<String>,
    version: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AceStepModelsData {
    #[serde(default)]
    models: Vec<AceStepModelInfo>,
    default_model: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AceStepReleaseData {
    task_id: String,
    status: Option<String>,
    queue_position: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct AceStepQueryRecord {
    task_id: String,
    status: i64,
    result: Option<Value>,
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AceStepAudioRecord {
    file: String,
    seed_value: Option<String>,
    dit_model: Option<String>,
    lm_model: Option<String>,
    prompt: Option<String>,
    lyrics: Option<String>,
}

pub fn validate_ace_step_url(raw_url: &str) -> Result<Url, AceStepUrlError> {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() {
        return Err(AceStepUrlError::Empty);
    }

    let mut url = Url::parse(trimmed).map_err(|_| AceStepUrlError::Invalid)?;
    match url.scheme() {
        "http" | "https" => {}
        _ => return Err(AceStepUrlError::UnsupportedScheme),
    }
    if url.host_str().is_none() {
        return Err(AceStepUrlError::MissingHost);
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(AceStepUrlError::ContainsCredentials);
    }
    url.set_query(None);
    url.set_fragment(None);
    Ok(url)
}

pub async fn test_ace_step_connection(raw_url: &str, timeout_ms: u64) -> AceStepConnectionResult {
    let started = Instant::now();
    let base_url = match validate_ace_step_url(raw_url) {
        Ok(url) => url,
        Err(error) => {
            return AceStepConnectionResult {
                ok: false,
                title: "ACE-Step API URL is invalid".to_owned(),
                message: error.to_string(),
                server_url: raw_url.to_owned(),
                elapsed_ms: started.elapsed().as_millis(),
                service: None,
                version: None,
                technical_details: Some(error.to_string()),
            };
        }
    };
    let client = match http_client(timeout_ms) {
        Ok(client) => client,
        Err(error) => {
            return AceStepConnectionResult {
                ok: false,
                title: "ACE-Step API client could not be created".to_owned(),
                message: "LocalCreator could not initialize the HTTP client.".to_owned(),
                server_url: base_url.to_string(),
                elapsed_ms: started.elapsed().as_millis(),
                service: None,
                version: None,
                technical_details: Some(error),
            };
        }
    };

    match get_json::<AceStepHealthData>(&client, &base_url, "health").await {
        Ok(data) => AceStepConnectionResult {
            ok: true,
            title: "ACE-Step API connection succeeded".to_owned(),
            message: "LocalCreator reached /health successfully.".to_owned(),
            server_url: base_url.to_string(),
            elapsed_ms: started.elapsed().as_millis(),
            service: data.service,
            version: data.version,
            technical_details: data.status,
        },
        Err(error) => AceStepConnectionResult {
            ok: false,
            title: "ACE-Step API is not reachable".to_owned(),
            message: "Start ACE-Step API or update the server URL, then try again.".to_owned(),
            server_url: base_url.to_string(),
            elapsed_ms: started.elapsed().as_millis(),
            service: None,
            version: None,
            technical_details: Some(error),
        },
    }
}

pub async fn fetch_ace_step_music_options(
    raw_url: &str,
    timeout_ms: u64,
) -> Result<AceStepMusicOptions, String> {
    let base_url = validate_ace_step_url(raw_url).map_err(|error| error.to_string())?;
    let client = http_client(timeout_ms)?;
    let models = get_json::<AceStepModelsData>(&client, &base_url, "v1/models").await?;
    let names = models
        .models
        .into_iter()
        .map(|model| model.name)
        .collect::<Vec<_>>();
    let ok = !names.is_empty();

    Ok(AceStepMusicOptions {
        ok,
        title: if ok {
            "ACE-Step music options loaded".to_owned()
        } else {
            "No ACE-Step models were reported".to_owned()
        },
        message: if ok {
            "LocalCreator found ACE-Step model options.".to_owned()
        } else {
            "Start ACE-Step API with a loaded model before generating music.".to_owned()
        },
        server_url: base_url.to_string(),
        models: names,
        default_model: models.default_model,
        technical_details: None,
    })
}

pub async fn submit_ace_step_music_task(
    raw_url: &str,
    payload: Value,
    timeout_ms: u64,
) -> Result<AceStepTaskSubmitResult, String> {
    let base_url = validate_ace_step_url(raw_url).map_err(|error| error.to_string())?;
    let client = http_client(timeout_ms)?;
    let data =
        post_json::<AceStepReleaseData>(&client, &base_url, "release_task", &payload).await?;

    Ok(AceStepTaskSubmitResult {
        task_id: data.task_id,
        status: data.status,
        queue_position: data.queue_position,
    })
}

pub async fn query_ace_step_music_task(
    raw_url: &str,
    task_id: &str,
    timeout_ms: u64,
) -> Result<AceStepTaskPollResult, String> {
    let base_url = validate_ace_step_url(raw_url).map_err(|error| error.to_string())?;
    let client = http_client(timeout_ms)?;
    let payload = serde_json::json!({ "task_id_list": [task_id] });
    let records =
        post_json::<Vec<AceStepQueryRecord>>(&client, &base_url, "query_result", &payload).await?;
    let record = records
        .into_iter()
        .find(|candidate| candidate.task_id == task_id)
        .ok_or_else(|| "ACE-Step query_result did not include the requested task.".to_owned())?;

    Ok(AceStepTaskPollResult {
        task_id: record.task_id,
        status: record.status,
        result: record.result.map(parse_audio_records).transpose()?,
        error: record.error,
    })
}

pub async fn download_ace_step_audio(
    raw_url: &str,
    file_reference: &str,
    timeout_ms: u64,
) -> Result<Vec<u8>, String> {
    let base_url = validate_ace_step_url(raw_url).map_err(|error| error.to_string())?;
    let url = ace_step_audio_url(&base_url, file_reference)?;
    let client = http_client(timeout_ms)?;
    let response = client.get(url).send().await.map_err(|error| {
        format!(
            "ACE-Step audio download request failed: {}",
            safe_error(&error)
        )
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!(
            "ACE-Step audio download returned HTTP status {status}."
        ));
    }
    let bytes = response.bytes().await.map_err(|error| {
        format!(
            "ACE-Step audio bytes could not be read: {}",
            safe_error(&error)
        )
    })?;
    Ok(bytes.to_vec())
}

pub fn ace_step_audio_filename(file_reference: &str, fallback_extension: &str) -> String {
    let path = if let Ok(url) = Url::parse(file_reference) {
        url.path().to_owned()
    } else {
        file_reference.to_owned()
    };
    let name = path
        .rsplit('/')
        .find(|value| !value.is_empty())
        .unwrap_or("ace-step-output");
    if name.contains('.') {
        name.to_owned()
    } else {
        format!("{name}.{fallback_extension}")
    }
}

fn ace_step_audio_url(base_url: &Url, file_reference: &str) -> Result<Url, String> {
    if let Ok(url) = Url::parse(file_reference) {
        return Ok(url);
    }
    base_url
        .join(file_reference.trim_start_matches('/'))
        .map_err(|error| format!("ACE-Step audio URL could not be built: {error}"))
}

fn parse_audio_records(value: Value) -> Result<Vec<AceStepGeneratedAudio>, String> {
    let records = match value {
        Value::String(raw) => serde_json::from_str::<Vec<AceStepAudioRecord>>(&raw)
            .map_err(|error| format!("ACE-Step result JSON could not be parsed: {error}"))?,
        Value::Array(_) => serde_json::from_value::<Vec<AceStepAudioRecord>>(value)
            .map_err(|error| format!("ACE-Step result array could not be parsed: {error}"))?,
        Value::Null => Vec::new(),
        _ => {
            return Err("ACE-Step result had an unsupported shape.".to_owned());
        }
    };

    Ok(records
        .into_iter()
        .map(|record| AceStepGeneratedAudio {
            file: record.file,
            seed_value: record.seed_value,
            dit_model: record.dit_model,
            lm_model: record.lm_model,
            prompt: record.prompt,
            lyrics: record.lyrics,
        })
        .collect())
}

async fn get_json<T>(client: &reqwest::Client, base_url: &Url, path: &str) -> Result<T, String>
where
    T: for<'de> Deserialize<'de>,
{
    let url = base_url
        .join(path)
        .map_err(|error| format!("ACE-Step URL could not be built: {error}"))?;
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("ACE-Step request failed: {}", safe_error(&error)))?;
    decode_envelope(response).await
}

async fn post_json<T>(
    client: &reqwest::Client,
    base_url: &Url,
    path: &str,
    payload: &Value,
) -> Result<T, String>
where
    T: for<'de> Deserialize<'de>,
{
    let url = base_url
        .join(path)
        .map_err(|error| format!("ACE-Step URL could not be built: {error}"))?;
    let response = client
        .post(url)
        .json(payload)
        .send()
        .await
        .map_err(|error| format!("ACE-Step request failed: {}", safe_error(&error)))?;
    decode_envelope(response).await
}

async fn decode_envelope<T>(response: reqwest::Response) -> Result<T, String>
where
    T: for<'de> Deserialize<'de>,
{
    let status = response.status();
    let text = response.text().await.map_err(|error| {
        format!(
            "ACE-Step response could not be read: {}",
            safe_error(&error)
        )
    })?;
    if !status.is_success() {
        return Err(format!(
            "ACE-Step returned HTTP status {status}: {}",
            truncate(&text, 500)
        ));
    }
    let envelope: AceStepEnvelope<T> = serde_json::from_str(&text)
        .map_err(|error| format!("ACE-Step response JSON could not be parsed: {error}"))?;
    if envelope.code != StatusCode::OK.as_u16() as i64 {
        return Err(envelope
            .error
            .unwrap_or_else(|| format!("ACE-Step returned code {}", envelope.code)));
    }
    if let Some(error) = envelope.error {
        return Err(error);
    }
    Ok(envelope.data)
}

fn http_client(timeout_ms: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(timeout_ms))
        .build()
        .map_err(|error| format!("HTTP client build failed: {error}"))
}

fn safe_error(error: &reqwest::Error) -> String {
    if error.is_timeout() {
        "request timed out".to_owned()
    } else if error.is_connect() {
        "connection failed".to_owned()
    } else {
        error.to_string()
    }
}

fn truncate(value: &str, max_chars: usize) -> String {
    let mut output = value.chars().take(max_chars).collect::<String>();
    if value.chars().count() > max_chars {
        output.push_str("...");
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_string_result_audio_records() {
        let value = serde_json::json!(
            r#"[{"file":"/v1/audio?path=%2Ftmp%2Fa.mp3","seed_value":"123","dit_model":"acestep-v15-turbo"}]"#
        );

        let records = parse_audio_records(value).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].file, "/v1/audio?path=%2Ftmp%2Fa.mp3");
        assert_eq!(records[0].seed_value.as_deref(), Some("123"));
    }

    #[test]
    fn resolves_relative_audio_url() {
        let base = Url::parse("http://127.0.0.1:8001/").unwrap();
        let url = ace_step_audio_url(&base, "/v1/audio?path=%2Ftmp%2Fa.mp3").unwrap();
        assert_eq!(
            url.as_str(),
            "http://127.0.0.1:8001/v1/audio?path=%2Ftmp%2Fa.mp3"
        );
    }

    #[test]
    fn detects_embedded_python_before_other_launcher_options() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        std::fs::create_dir_all(root.join("python_embedded")).unwrap();
        std::fs::create_dir_all(root.join("acestep")).unwrap();
        std::fs::write(root.join("python_embedded").join("python.exe"), []).unwrap();
        std::fs::write(root.join("acestep").join("api_server.py"), []).unwrap();
        std::fs::write(root.join("pyproject.toml"), []).unwrap();

        assert!(matches!(
            resolve_ace_step_launch_spec(root),
            Ok(AceStepLaunchSpec::EmbeddedPython { .. })
        ));
    }

    #[test]
    fn detects_uv_project_launcher() {
        let temporary = tempfile::tempdir().unwrap();
        std::fs::write(temporary.path().join("pyproject.toml"), []).unwrap();

        assert!(matches!(
            resolve_ace_step_launch_spec(temporary.path()),
            Ok(AceStepLaunchSpec::UvProject { .. })
        ));
    }

    #[test]
    fn rejects_unsupported_ace_step_folder() {
        let temporary = tempfile::tempdir().unwrap();
        let error = resolve_ace_step_launch_spec(temporary.path()).unwrap_err();
        assert!(error.contains("must contain"));
    }
}
