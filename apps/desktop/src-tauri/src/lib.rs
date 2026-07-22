use std::fs::File;
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::{engine::general_purpose, Engine as _};
use localcreator_orchestrator::{
    ace_step_audio_filename, begin_output_artifact_deletion,
    build_checkpoint_text_to_image_workflow, build_comfy_ace_step_music_workflow,
    build_comfy_faithful_upscale_workflow, build_comfy_hunyuan3d_workflow, build_ltx_ia2v_workflow,
    build_ltx_image_to_video_workflow, build_ltx_text_to_video_workflow,
    build_z_image_integrated_upscale_workflow, build_z_image_text_to_image_workflow,
    complete_output_artifact_deletion, create_catalog_job, create_project_in_root,
    discover_project_assets, discover_project_outputs, download_ace_step_audio,
    download_comfy_output, duplicate_project_in_root, export_project_to_parent,
    fail_output_artifact_deletion, fetch_ace_step_music_options,
    fetch_comfy_ace_step_music_options, fetch_comfy_history, fetch_comfy_hunyuan3d_options,
    fetch_comfy_image_generation_options, fetch_comfy_upscale_options,
    fetch_comfy_video_generation_options, get_catalog_job_by_id, get_catalog_project_by_id,
    import_assets_into_project, import_project_from_bundle, initialize_catalog,
    inspect_comfy_runtime, interrupt_comfy, interrupted_jobs, list_catalog_jobs,
    list_catalog_projects, list_output_artifacts, list_projects_in_root, list_source_assets,
    load_config_from_path, ltx_i2v_required_nodes, ltx_ia2v_required_nodes, ltx_t2v_required_nodes,
    missing_comfy_nodes, query_ace_step_music_task, recover_interrupted_jobs,
    register_output_artifact, register_source_assets, rename_project_manifest,
    resolve_ace_step_launch_spec, save_config_to_path, set_catalog_project_archived,
    submit_ace_step_music_task, submit_comfy_prompt, test_ace_step_connection,
    test_comfy_connection, update_catalog_job_status, upsert_project, validate_ace_step_url,
    wait_for_comfy_history_outputs, AceStepConnectionResult, AceStepLaunchSpec,
    AceStepMusicOptions, AppConfig, CatalogJob, CatalogOutputArtifact, CatalogProject,
    CatalogSourceAsset, ComfyAceStepMusicOptions, ComfyAceStepMusicWorkflowInput,
    ComfyCheckpointWorkflowInput, ComfyConnectionResult, ComfyHistoryResult, ComfyHunyuan3dOptions,
    ComfyHunyuan3dWorkflowInput, ComfyImageGenerationOptions, ComfyInterruptResult,
    ComfyLtxIa2vWorkflowInput, ComfyLtxImageToVideoWorkflowInput, ComfyLtxTextToVideoWorkflowInput,
    ComfyOutputReference, ComfyPromptSubmitResult, ComfyRuntimeInspectionResult,
    ComfyUpscaleOptions, ComfyUpscaleWorkflowInput, ComfyVideoGenerationOptions,
    ComfyZImageIntegratedWorkflowInput, ComfyZImageWorkflowInput, ComfyZImageWorkflowProfile,
    CreateCatalogJob, CreateProjectRequest, OutputArtifactRecord, ProjectSummary,
    RegisterOutputArtifact, RegisterSourceAsset, UpdateCatalogJobStatus,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{Emitter, Manager, Runtime, State};

const LOCAL_IMAGE_PREVIEW_MAX_BYTES: u64 = 25 * 1024 * 1024;
const LOCAL_AUDIO_PREVIEW_MAX_BYTES: u64 = 128 * 1024 * 1024;
const BROWSER_SOURCE_IMAGE_MAX_BYTES: u64 = LOCAL_IMAGE_PREVIEW_MAX_BYTES;
const BROWSER_SOURCE_AUDIO_MAX_BYTES: u64 = 128 * 1024 * 1024;
const SOURCE_IMAGE_MAX_BYTES: u64 = 64 * 1024 * 1024;
const SOURCE_AUDIO_MAX_BYTES: u64 = 512 * 1024 * 1024;
const LTX_VIDEO_MIN_DURATION_SECONDS: u32 = 1;
const LTX_VIDEO_MAX_DURATION_SECONDS: u32 = 35;
const ACE_STEP_API_TIMEOUT_MS: u64 = 30_000;
const ACE_STEP_AUDIO_DOWNLOAD_TIMEOUT_MS: u64 = 120_000;
const ACE_STEP_POLL_INTERVAL_MS: u64 = 2_000;
const ACE_STEP_MAX_POLL_ATTEMPTS: u32 = 300;

struct ManagedAceStepProcess {
    child: Child,
    root_path: PathBuf,
    server_url: String,
    log_path: PathBuf,
}

#[derive(Default)]
struct AceStepProcessManager {
    process: Mutex<Option<ManagedAceStepProcess>>,
}

impl Drop for AceStepProcessManager {
    fn drop(&mut self) {
        let Ok(process) = self.process.get_mut() else {
            return;
        };
        if let Some(mut process) = process.take() {
            let process_id = process.child.id();
            stop_ace_step_child_process(&mut process.child, process_id);
        }
    }
}

#[derive(Debug, Serialize)]
struct AceStepProcessStatus {
    ok: bool,
    state: String,
    title: String,
    message: String,
    server_url: String,
    managed: bool,
    process_id: Option<u32>,
    root_path: Option<String>,
    log_path: Option<String>,
    technical_details: Option<String>,
}

struct AceStepProcessSnapshot {
    running: bool,
    process_id: Option<u32>,
    root_path: Option<String>,
    log_path: Option<String>,
    exit_details: Option<String>,
}

#[derive(Debug, Serialize)]
struct CommandError {
    code: &'static str,
    message: String,
    details: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RenameProjectRequest {
    project_id: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct DuplicateProjectRequest {
    project_id: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct SetProjectArchivedRequest {
    project_id: String,
    archived: bool,
}

#[derive(Debug, Deserialize)]
struct ExportProjectRequest {
    project_id: String,
    destination_parent_path: String,
}

#[derive(Debug, Serialize)]
struct ProjectExportCommandResult {
    ok: bool,
    project_id: String,
    export_path: String,
    file_count: usize,
    total_bytes: u64,
}

#[derive(Debug, Deserialize)]
struct ImportProjectRequest {
    source_directory_path: String,
}

#[derive(Debug, Serialize)]
struct ProjectImportResult {
    ok: bool,
    project: ProjectSummary,
    imported_output_count: usize,
}

#[derive(Debug, Deserialize)]
struct ImportProjectAssetsRequest {
    project_id: String,
    source_paths: Vec<String>,
}

#[derive(Debug, Serialize)]
struct ImportProjectAssetsResult {
    ok: bool,
    project_id: String,
    assets: Vec<CatalogSourceAsset>,
}

#[derive(Debug, Serialize)]
struct RecoverInterruptedJobsResult {
    recovered_jobs: Vec<CatalogJob>,
}

type CommandResult<T> = Result<T, CommandError>;

#[derive(Debug, Deserialize)]
struct SubmitComfyWorkflowRequest {
    server_url: String,
    workflow: serde_json::Value,
    job_id: Option<String>,
    client_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CollectComfyHistoryRequest {
    server_url: String,
    prompt_id: String,
    job_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct InterruptComfyRequest {
    server_url: String,
    job_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReadLocalFilePreviewRequest {
    path: String,
    kind: Option<String>,
}

#[derive(Debug, Serialize)]
struct LocalFilePreviewResult {
    ok: bool,
    title: String,
    message: String,
    path: String,
    mime_type: Option<String>,
    data_url: Option<String>,
    technical_details: Option<String>,
}

#[derive(Debug, Deserialize)]
struct StageBrowserSourceImageRequest {
    filename: String,
    data_url: String,
}

#[derive(Debug, Serialize)]
struct StagedBrowserSourceImageResult {
    path: String,
}

#[derive(Debug, Deserialize)]
struct StageBrowserSourceAudioRequest {
    filename: String,
    data_url: String,
}

#[derive(Debug, Serialize)]
struct StagedBrowserSourceAudioResult {
    path: String,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum ComfyImageModelSource {
    DiffusionModel,
    Checkpoint,
}

enum ComfyImageWorkflowSelection {
    DiffusionModel {
        profile: ComfyZImageWorkflowProfile,
        diffusion_model: String,
        text_encoder: String,
        vae_model: String,
    },
    Checkpoint {
        checkpoint: String,
    },
    IntegratedZImage {
        base_model: String,
        turbo_model: String,
        text_encoder: String,
        vae_model: String,
        upscale_model: String,
        upscale_megapixels: f64,
        turbo_steps: u32,
        turbo_denoise: f64,
    },
}

#[derive(Debug, Deserialize)]
struct GenerateComfyCheckpointImageRequest {
    server_url: String,
    project_id: String,
    model_source: Option<ComfyImageModelSource>,
    diffusion_model: Option<String>,
    checkpoint: Option<String>,
    text_encoder: Option<String>,
    vae_model: Option<String>,
    prompt: String,
    negative_prompt: Option<String>,
    seed: i64,
    width: u32,
    height: u32,
    steps: u32,
    cfg: f64,
    sampler_name: String,
    scheduler: String,
    turbo_model: Option<String>,
    upscale_model: Option<String>,
    upscale_megapixels: Option<f64>,
    turbo_steps: Option<u32>,
    turbo_denoise: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct GenerateComfyUpscaleRequest {
    server_url: String,
    project_id: String,
    model: String,
    source_image_path: String,
    scale: u32,
    output_format: String,
}

#[derive(Debug, Serialize)]
struct GeneratedImageOutput {
    artifact: OutputArtifactRecord,
    source: ComfyOutputReference,
    absolute_path: String,
}

#[derive(Debug, Deserialize)]
struct DownloadProjectOutputRequest {
    source_path: String,
}

#[derive(Debug, Serialize)]
struct DownloadProjectOutputResult {
    ok: bool,
    title: String,
    message: String,
    destination_path: String,
}

#[derive(Debug, Deserialize)]
struct DeleteProjectOutputRequest {
    artifact_id: String,
}

#[derive(Debug, Serialize)]
struct DeleteProjectOutputResult {
    ok: bool,
    title: String,
    message: String,
    artifact_id: String,
    file_deleted: bool,
}

#[derive(Debug, Serialize)]
struct GalleryOutputRecord {
    artifact: CatalogOutputArtifact,
    absolute_path: Option<String>,
    filename: String,
    file_exists: bool,
}

#[derive(Debug, Serialize)]
struct GenerateComfyCheckpointImageResult {
    ok: bool,
    title: String,
    message: String,
    job: CatalogJob,
    prompt_id: Option<String>,
    outputs: Vec<GeneratedImageOutput>,
    technical_details: Option<String>,
}

#[derive(Debug, Serialize)]
struct GenerateComfyUpscaleResult {
    ok: bool,
    title: String,
    message: String,
    job: CatalogJob,
    prompt_id: Option<String>,
    outputs: Vec<GeneratedImageOutput>,
    technical_details: Option<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum ComfyVideoMode {
    T2v,
    I2v,
    Ia2v,
}

#[derive(Debug, Deserialize)]
struct GenerateComfyLtxVideoRequest {
    server_url: String,
    project_id: String,
    mode: ComfyVideoMode,
    checkpoint: String,
    text_encoder: String,
    lora_model: Option<String>,
    upscale_model: Option<String>,
    prompt: String,
    negative_prompt: Option<String>,
    source_image_path: Option<String>,
    source_audio_path: Option<String>,
    seed: i64,
    width: u32,
    height: u32,
    duration_seconds: u32,
    fps: u32,
    output_format: String,
    camera_intensity: Option<String>,
    motion_intensity: Option<String>,
    identity_preservation: Option<String>,
}

#[derive(Debug, Serialize)]
struct GeneratedVideoOutput {
    artifact: OutputArtifactRecord,
    source: ComfyOutputReference,
    absolute_path: String,
}

#[derive(Debug, Serialize)]
struct GenerateComfyLtxVideoResult {
    ok: bool,
    title: String,
    message: String,
    job: CatalogJob,
    prompt_id: Option<String>,
    outputs: Vec<GeneratedVideoOutput>,
    technical_details: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GenerateAceStepMusicRequest {
    server_url: String,
    project_id: String,
    model: Option<String>,
    style_prompt: String,
    lyrics: Option<String>,
    instrumental: bool,
    duration_seconds: u32,
    language: String,
    seed: i64,
    quality_preset: String,
    candidate_count: u32,
    output_format: String,
}

#[derive(Debug, Deserialize)]
struct GenerateComfyAceStepMusicRequest {
    server_url: String,
    project_id: String,
    checkpoint: String,
    style_prompt: String,
    lyrics: Option<String>,
    instrumental: bool,
    duration_seconds: u32,
    language: String,
    seed: i64,
    quality_preset: String,
    candidate_count: u32,
    output_format: String,
}

#[derive(Debug, Serialize)]
struct GeneratedMusicOutput {
    artifact: OutputArtifactRecord,
    absolute_path: String,
    filename: String,
    duration_seconds: u32,
    sample_rate: u32,
}

#[derive(Debug, Serialize)]
struct GenerateAceStepMusicResult {
    ok: bool,
    title: String,
    message: String,
    job: CatalogJob,
    outputs: Vec<GeneratedMusicOutput>,
    adapter_mode: String,
    technical_details: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GenerateHunyuan3dModelRequest {
    project_id: String,
    source_image_path: String,
    prompt: Option<String>,
    remove_background: bool,
    quality_preset: String,
    simplification: String,
    seed: i64,
    output_format: String,
}

#[derive(Debug, Deserialize)]
struct GenerateComfyHunyuan3dModelRequest {
    server_url: String,
    project_id: String,
    checkpoint: String,
    source_image_path: String,
    quality_preset: String,
    simplification: String,
    seed: i64,
    output_format: String,
}

#[derive(Debug, Serialize)]
struct GeneratedModel3dOutput {
    artifact: OutputArtifactRecord,
    absolute_path: String,
    filename: String,
    triangle_count: u32,
    source_image_sha256: Option<String>,
}

#[derive(Debug, Serialize)]
struct GenerateHunyuan3dModelResult {
    ok: bool,
    title: String,
    message: String,
    job: CatalogJob,
    outputs: Vec<GeneratedModel3dOutput>,
    adapter_mode: String,
    technical_details: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
struct ComfyImageGenerationProgressEvent {
    job_id: String,
    prompt_id: Option<String>,
    stage: String,
    progress: i64,
    message: String,
}

#[tauri::command]
async fn load_app_config<R: Runtime>(app: tauri::AppHandle<R>) -> CommandResult<AppConfig> {
    let path = config_path(&app)?;
    load_config_from_path(&path)
        .await
        .map_err(|error| CommandError {
            code: "CONFIG_LOAD_FAILED",
            message: "設定を読み込めませんでした。安全な初期値を確認してください。".to_owned(),
            details: Some(error.to_string()),
        })
}

#[tauri::command]
async fn save_app_config<R: Runtime>(
    app: tauri::AppHandle<R>,
    config: AppConfig,
) -> CommandResult<AppConfig> {
    let path = config_path(&app)?;
    save_config_to_path(&path, config)
        .await
        .map_err(|error| CommandError {
            code: "CONFIG_SAVE_FAILED",
            message: "設定を保存できませんでした。パスと権限を確認してください。".to_owned(),
            details: Some(error.to_string()),
        })
}

#[tauri::command]
async fn test_comfyui_connection(server_url: String) -> CommandResult<ComfyConnectionResult> {
    Ok(test_comfy_connection(&server_url, 3000).await)
}

#[tauri::command]
async fn inspect_comfyui_runtime(
    server_url: String,
    required_nodes: Vec<String>,
) -> CommandResult<ComfyRuntimeInspectionResult> {
    Ok(inspect_comfy_runtime(&server_url, required_nodes, 5000).await)
}

#[tauri::command]
async fn list_comfy_image_options(
    server_url: String,
) -> CommandResult<ComfyImageGenerationOptions> {
    Ok(fetch_comfy_image_generation_options(&server_url, 5000).await)
}

#[tauri::command]
async fn list_comfy_upscale_options(server_url: String) -> CommandResult<ComfyUpscaleOptions> {
    Ok(fetch_comfy_upscale_options(&server_url, 5000).await)
}

#[tauri::command]
async fn list_comfy_video_options(
    server_url: String,
) -> CommandResult<ComfyVideoGenerationOptions> {
    Ok(fetch_comfy_video_generation_options(&server_url, 5000).await)
}

#[tauri::command]
async fn list_comfy_ace_step_music_options(
    server_url: String,
) -> CommandResult<ComfyAceStepMusicOptions> {
    Ok(fetch_comfy_ace_step_music_options(&server_url, 5000).await)
}

#[tauri::command]
async fn list_comfy_hunyuan3d_options(server_url: String) -> CommandResult<ComfyHunyuan3dOptions> {
    Ok(fetch_comfy_hunyuan3d_options(&server_url, 5000).await)
}

#[tauri::command]
async fn test_ace_step_api_connection(
    server_url: String,
) -> CommandResult<AceStepConnectionResult> {
    Ok(test_ace_step_connection(&server_url, 5000).await)
}

#[tauri::command]
async fn list_ace_step_music_options(server_url: String) -> CommandResult<AceStepMusicOptions> {
    fetch_ace_step_music_options(&server_url, 5000)
        .await
        .map_err(|error| CommandError {
            code: "ACE_STEP_OPTIONS_FAILED",
            message: "ACE-Step music options could not be loaded.".to_owned(),
            details: Some(error),
        })
}

#[tauri::command]
async fn get_ace_step_process_status(
    state: State<'_, AceStepProcessManager>,
    server_url: String,
) -> CommandResult<AceStepProcessStatus> {
    let snapshot = managed_ace_step_snapshot(&state)?;
    let connection = test_ace_step_connection(&server_url, 1500).await;

    if connection.ok {
        return Ok(AceStepProcessStatus {
            ok: true,
            state: "ready".to_owned(),
            title: if snapshot.running {
                "ACE-Step is ready".to_owned()
            } else {
                "ACE-Step is ready (external service)".to_owned()
            },
            message: if snapshot.running {
                "The ACE-Step API started by LocalCreator is ready for music generation.".to_owned()
            } else {
                "An already running ACE-Step API is ready for music generation.".to_owned()
            },
            server_url: connection.server_url,
            managed: snapshot.running,
            process_id: snapshot.process_id,
            root_path: snapshot.root_path,
            log_path: snapshot.log_path,
            technical_details: connection.technical_details,
        });
    }

    if snapshot.running {
        return Ok(AceStepProcessStatus {
            ok: false,
            state: "starting".to_owned(),
            title: "ACE-Step is starting".to_owned(),
            message: "ACE-Step is preparing its environment or loading models. Music generation becomes available when the API is ready.".to_owned(),
            server_url,
            managed: true,
            process_id: snapshot.process_id,
            root_path: snapshot.root_path,
            log_path: snapshot.log_path,
            technical_details: connection.technical_details,
        });
    }

    let exited = snapshot.exit_details.is_some();
    Ok(AceStepProcessStatus {
        ok: false,
        state: if exited { "failed" } else { "stopped" }.to_owned(),
        title: if exited {
            "ACE-Step stopped before becoming ready".to_owned()
        } else {
            "ACE-Step is not running".to_owned()
        },
        message: if exited {
            "ACE-Step exited during startup. Check the selected ACE-Step folder and its startup log."
                .to_owned()
        } else {
            "Select the installed ACE-Step folder, then start its local API.".to_owned()
        },
        server_url,
        managed: false,
        process_id: snapshot.process_id,
        root_path: snapshot.root_path,
        log_path: snapshot.log_path,
        technical_details: snapshot.exit_details.or(connection.technical_details),
    })
}

#[tauri::command]
async fn start_ace_step_process<R: Runtime>(
    app: tauri::AppHandle<R>,
    state: State<'_, AceStepProcessManager>,
    server_url: String,
    root_path: String,
) -> CommandResult<AceStepProcessStatus> {
    let (host, port) = managed_ace_step_bind_settings(&server_url)?;
    let connection = test_ace_step_connection(&server_url, 1500).await;
    let snapshot = managed_ace_step_snapshot(&state)?;

    if connection.ok {
        return Ok(AceStepProcessStatus {
            ok: true,
            state: "ready".to_owned(),
            title: "ACE-Step is already ready".to_owned(),
            message: "The configured ACE-Step API is already available for music generation."
                .to_owned(),
            server_url: connection.server_url,
            managed: snapshot.running,
            process_id: snapshot.process_id,
            root_path: snapshot.root_path,
            log_path: snapshot.log_path,
            technical_details: connection.technical_details,
        });
    }
    if snapshot.running {
        return Ok(AceStepProcessStatus {
            ok: false,
            state: "starting".to_owned(),
            title: "ACE-Step is already starting".to_owned(),
            message: "LocalCreator is already waiting for ACE-Step to become ready.".to_owned(),
            server_url,
            managed: true,
            process_id: snapshot.process_id,
            root_path: snapshot.root_path,
            log_path: snapshot.log_path,
            technical_details: connection.technical_details,
        });
    }

    let configured_root = PathBuf::from(root_path.trim());
    let launch_spec =
        resolve_ace_step_launch_spec(&configured_root).map_err(|error| CommandError {
            code: "ACE_STEP_ROOT_INVALID",
            message: "Select the installed ACE-Step folder before starting the API.".to_owned(),
            details: Some(error),
        })?;
    let log_path = ace_step_process_log_path(&app)?;
    let actual_root = ace_step_launch_root(&launch_spec);

    let mut process = state.process.lock().map_err(|_| CommandError {
        code: "ACE_STEP_PROCESS_STATE_FAILED",
        message: "ACE-Step process state could not be updated.".to_owned(),
        details: None,
    })?;
    if process.is_some() {
        return Err(CommandError {
            code: "ACE_STEP_ALREADY_STARTING",
            message: "ACE-Step is already managed by LocalCreator.".to_owned(),
            details: None,
        });
    }
    let child = spawn_ace_step_process(&launch_spec, &host, port, &log_path).map_err(|error| {
        CommandError {
            code: "ACE_STEP_START_FAILED",
            message: "ACE-Step could not be started from the selected folder.".to_owned(),
            details: Some(error),
        }
    })?;
    let process_id = child.id();
    *process = Some(ManagedAceStepProcess {
        child,
        root_path: actual_root.clone(),
        server_url: server_url.clone(),
        log_path: log_path.clone(),
    });

    Ok(AceStepProcessStatus {
        ok: false,
        state: "starting".to_owned(),
        title: "Starting ACE-Step".to_owned(),
        message: "ACE-Step is starting. The first launch may prepare packages and download models before music generation is ready.".to_owned(),
        server_url,
        managed: true,
        process_id: Some(process_id),
        root_path: Some(actual_root.to_string_lossy().to_string()),
        log_path: Some(log_path.to_string_lossy().to_string()),
        technical_details: None,
    })
}

#[tauri::command]
async fn stop_ace_step_process(
    state: State<'_, AceStepProcessManager>,
    server_url: String,
) -> CommandResult<AceStepProcessStatus> {
    let process = {
        let mut managed = state.process.lock().map_err(|_| CommandError {
            code: "ACE_STEP_PROCESS_STATE_FAILED",
            message: "ACE-Step process state could not be updated.".to_owned(),
            details: None,
        })?;
        managed.take()
    };

    let Some(mut process) = process else {
        let connection = test_ace_step_connection(&server_url, 1500).await;
        return Ok(AceStepProcessStatus {
            ok: !connection.ok,
            state: if connection.ok { "ready" } else { "stopped" }.to_owned(),
            title: if connection.ok {
                "ACE-Step is externally managed".to_owned()
            } else {
                "ACE-Step is already stopped".to_owned()
            },
            message: if connection.ok {
                "LocalCreator did not start this ACE-Step API, so it will not stop it.".to_owned()
            } else {
                "No ACE-Step API process is managed by LocalCreator.".to_owned()
            },
            server_url,
            managed: false,
            process_id: None,
            root_path: None,
            log_path: None,
            technical_details: connection.technical_details,
        });
    };

    let process_id = process.child.id();
    let managed_url = process.server_url.clone();
    let root_path = process.root_path.to_string_lossy().to_string();
    let log_path = process.log_path.to_string_lossy().to_string();
    stop_ace_step_child_process(&mut process.child, process_id);
    let connection = test_ace_step_connection(&managed_url, 1500).await;

    Ok(AceStepProcessStatus {
        ok: !connection.ok,
        state: if connection.ok { "failed" } else { "stopped" }.to_owned(),
        title: if connection.ok {
            "ACE-Step did not stop".to_owned()
        } else {
            "ACE-Step stopped".to_owned()
        },
        message: if connection.ok {
            "The managed ACE-Step process was stopped, but the API URL still responds. It may now be owned by another process.".to_owned()
        } else {
            "The ACE-Step process started by LocalCreator was stopped.".to_owned()
        },
        server_url: managed_url,
        managed: false,
        process_id: Some(process_id),
        root_path: Some(root_path),
        log_path: Some(log_path),
        technical_details: None,
    })
}

#[tauri::command]
async fn read_local_file_preview(
    request: ReadLocalFilePreviewRequest,
) -> CommandResult<LocalFilePreviewResult> {
    let path = PathBuf::from(request.path.trim());
    if !path.is_absolute() {
        return Ok(local_file_preview_error(
            request.path,
            "Local file path is not absolute",
            "Drop or choose a local file with an absolute path.",
            None,
        ));
    }

    let Some(mime_type) = infer_preview_mime_type(&path) else {
        return Ok(local_file_preview_error(
            path.to_string_lossy().to_string(),
            "Preview file type is not supported",
            "LocalCreator can preview common image and audio source files.",
            None,
        ));
    };
    let requested_kind = request.kind.as_deref();
    let kind_mismatch = match requested_kind {
        Some("image") => !mime_type.starts_with("image/"),
        Some("audio") => !mime_type.starts_with("audio/"),
        _ => false,
    };
    if kind_mismatch {
        let (title, message) = if requested_kind == Some("audio") {
            (
                "Dropped file is not audio",
                "Choose a WAV, MP3, FLAC, M4A, OGG, or AAC audio file.",
            )
        } else {
            (
                "Dropped file is not an image",
                "Choose a PNG, JPEG, WebP, GIF, or BMP image.",
            )
        };
        return Ok(local_file_preview_error(
            path.to_string_lossy().to_string(),
            title,
            message,
            None,
        ));
    }

    let metadata = tokio::fs::metadata(&path)
        .await
        .map_err(|error| CommandError {
            code: "LOCAL_FILE_METADATA_FAILED",
            message: "Local file metadata could not be read.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if !metadata.is_file() {
        return Ok(local_file_preview_error(
            path.to_string_lossy().to_string(),
            "Dropped path is not a file",
            "Choose a local image or audio file.",
            None,
        ));
    }
    let max_bytes = if requested_kind == Some("audio") {
        LOCAL_AUDIO_PREVIEW_MAX_BYTES
    } else {
        LOCAL_IMAGE_PREVIEW_MAX_BYTES
    };
    if metadata.len() > max_bytes {
        let message = if requested_kind == Some("audio") {
            "Choose an audio file smaller than 128 MB for source preview."
        } else {
            "Choose an image smaller than 25 MB for the source thumbnail."
        };
        return Ok(local_file_preview_error(
            path.to_string_lossy().to_string(),
            "Preview file is too large",
            message,
            Some(format!("{} bytes", metadata.len())),
        ));
    }

    let bytes = tokio::fs::read(&path).await.map_err(|error| CommandError {
        code: "LOCAL_FILE_READ_FAILED",
        message: "Local file preview could not be read.".to_owned(),
        details: Some(error.to_string()),
    })?;
    let encoded = general_purpose::STANDARD.encode(bytes);
    let preview_kind = if mime_type.starts_with("audio/") {
        "audio"
    } else {
        "image"
    };
    Ok(LocalFilePreviewResult {
        ok: true,
        title: "Local file preview loaded".to_owned(),
        message: format!("LocalCreator loaded the selected source {preview_kind} preview."),
        path: path.to_string_lossy().to_string(),
        mime_type: Some(mime_type.to_owned()),
        data_url: Some(format!("data:{mime_type};base64,{encoded}")),
        technical_details: None,
    })
}

#[tauri::command]
async fn stage_browser_source_image<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: StageBrowserSourceImageRequest,
) -> CommandResult<StagedBrowserSourceImageResult> {
    let requested_filename = request.filename.trim();
    let filename = Path::new(requested_filename)
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| CommandError {
            code: "BROWSER_SOURCE_IMAGE_FILENAME_INVALID",
            message: "Selected source image does not have a valid filename.".to_owned(),
            details: None,
        })?;
    let filename_path = Path::new(filename);
    let extension = source_media_extension(filename_path, SourceMediaKind::Image)?;
    let (mime_type, bytes) = decode_browser_source_image_data_url(&request.data_url)?;
    let expected_mime_type =
        infer_preview_mime_type(filename_path).ok_or_else(|| CommandError {
            code: "BROWSER_SOURCE_IMAGE_TYPE_UNSUPPORTED",
            message: "Choose a PNG, JPEG, WebP, GIF, or BMP image.".to_owned(),
            details: Some(filename.to_owned()),
        })?;
    if mime_type != expected_mime_type {
        return Err(CommandError {
            code: "BROWSER_SOURCE_IMAGE_TYPE_MISMATCH",
            message: "Selected source image type does not match its file extension.".to_owned(),
            details: Some(format!("{mime_type} != {expected_mime_type}")),
        });
    }
    if bytes.len() as u64 > BROWSER_SOURCE_IMAGE_MAX_BYTES {
        return Err(CommandError {
            code: "BROWSER_SOURCE_IMAGE_TOO_LARGE",
            message: "Choose an image smaller than 25 MB for browser file selection.".to_owned(),
            details: Some(format!(
                "{} bytes > {} bytes",
                bytes.len(),
                BROWSER_SOURCE_IMAGE_MAX_BYTES
            )),
        });
    }

    let source_dir = browser_source_image_staging_directory(&app)?;
    tokio::fs::create_dir_all(&source_dir)
        .await
        .map_err(|error| CommandError {
            code: "BROWSER_SOURCE_IMAGE_STAGE_DIR_CREATE_FAILED",
            message: "LocalCreator could not prepare the selected source image.".to_owned(),
            details: Some(error.to_string()),
        })?;

    let source_stem = filename_path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("source-image");
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| CommandError {
            code: "BROWSER_SOURCE_IMAGE_TIMESTAMP_FAILED",
            message: "LocalCreator could not prepare the selected source image.".to_owned(),
            details: Some(error.to_string()),
        })?
        .as_nanos();
    let base_name = format!(
        "browser-{timestamp}-{}.{extension}",
        safe_component(source_stem)
    );
    let mut destination = source_dir.join(&base_name);
    let mut suffix = 1;
    while destination.exists() {
        destination = source_dir.join(append_suffix(&base_name, suffix));
        suffix += 1;
    }

    tokio::fs::write(&destination, bytes)
        .await
        .map_err(|error| CommandError {
            code: "BROWSER_SOURCE_IMAGE_STAGE_WRITE_FAILED",
            message: "LocalCreator could not prepare the selected source image.".to_owned(),
            details: Some(error.to_string()),
        })?;

    Ok(StagedBrowserSourceImageResult {
        path: destination.to_string_lossy().to_string(),
    })
}

#[tauri::command]
async fn stage_browser_source_audio<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: StageBrowserSourceAudioRequest,
) -> CommandResult<StagedBrowserSourceAudioResult> {
    let requested_filename = request.filename.trim();
    let filename = Path::new(requested_filename)
        .file_name()
        .and_then(|value| value.to_str())
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| CommandError {
            code: "BROWSER_SOURCE_AUDIO_FILENAME_INVALID",
            message: "Selected source audio does not have a valid filename.".to_owned(),
            details: None,
        })?;
    let filename_path = Path::new(filename);
    let extension = source_media_extension(filename_path, SourceMediaKind::Audio)?;
    let bytes = decode_browser_source_audio_data_url(&request.data_url)?;
    if bytes.len() as u64 > BROWSER_SOURCE_AUDIO_MAX_BYTES {
        return Err(CommandError {
            code: "BROWSER_SOURCE_AUDIO_TOO_LARGE",
            message: "Choose an audio file smaller than 128 MB for browser file selection."
                .to_owned(),
            details: Some(format!(
                "{} bytes > {} bytes",
                bytes.len(),
                BROWSER_SOURCE_AUDIO_MAX_BYTES
            )),
        });
    }

    let source_dir = browser_source_image_staging_directory(&app)?;
    tokio::fs::create_dir_all(&source_dir)
        .await
        .map_err(|error| CommandError {
            code: "BROWSER_SOURCE_AUDIO_STAGE_DIR_CREATE_FAILED",
            message: "LocalCreator could not prepare the selected source audio.".to_owned(),
            details: Some(error.to_string()),
        })?;

    let source_stem = filename_path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("source-audio");
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| CommandError {
            code: "BROWSER_SOURCE_AUDIO_TIMESTAMP_FAILED",
            message: "LocalCreator could not prepare the selected source audio.".to_owned(),
            details: Some(error.to_string()),
        })?
        .as_nanos();
    let base_name = format!(
        "browser-audio-{timestamp}-{}.{extension}",
        safe_component(source_stem)
    );
    let mut destination = source_dir.join(&base_name);
    let mut suffix = 1;
    while destination.exists() {
        destination = source_dir.join(append_suffix(&base_name, suffix));
        suffix += 1;
    }

    tokio::fs::write(&destination, bytes)
        .await
        .map_err(|error| CommandError {
            code: "BROWSER_SOURCE_AUDIO_STAGE_WRITE_FAILED",
            message: "LocalCreator could not prepare the selected source audio.".to_owned(),
            details: Some(error.to_string()),
        })?;

    Ok(StagedBrowserSourceAudioResult {
        path: destination.to_string_lossy().to_string(),
    })
}

#[tauri::command]
async fn generate_comfy_checkpoint_image<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: GenerateComfyCheckpointImageRequest,
) -> CommandResult<GenerateComfyCheckpointImageResult> {
    let catalog = catalog_path(&app)?;
    let project =
        get_catalog_project_by_id(&catalog, &request.project_id).map_err(|error| CommandError {
            code: "PROJECT_METADATA_MISSING",
            message: "Project metadata could not be loaded for image generation.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let seed = resolve_generation_seed(
        request.seed,
        &format!("image|{}|{}", project.id, request.prompt),
    );
    let width = normalize_dimension(request.width);
    let height = normalize_dimension(request.height);
    let steps = request.steps.clamp(1, 150);
    let cfg = request.cfg.clamp(1.0, 30.0);
    let negative_prompt = request.negative_prompt.unwrap_or_default();
    let model_source = request
        .model_source
        .unwrap_or(ComfyImageModelSource::Checkpoint);
    let integrated_upscale_requested = request
        .turbo_model
        .as_deref()
        .is_some_and(|value| !value.trim().is_empty())
        || request
            .upscale_model
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
    let (workflow_selection, plugin_id, capability, settings) = match model_source {
        ComfyImageModelSource::DiffusionModel => {
            let diffusion_model =
                require_image_model_field(request.diffusion_model, "diffusion model")?;
            let text_encoder = require_image_model_field(request.text_encoder, "text encoder")?;
            let vae_model = require_image_model_field(request.vae_model, "VAE model")?;
            let profile = infer_z_image_workflow_profile(&diffusion_model);
            if integrated_upscale_requested {
                if profile != ComfyZImageWorkflowProfile::Base {
                    return Err(CommandError {
                        code: "Z_IMAGE_BASE_REQUIRED",
                        message:
                            "Integrated image generation requires a Z-Image Base diffusion model."
                                .to_owned(),
                        details: Some(diffusion_model),
                    });
                }
                let turbo_model = require_image_model_field(
                    request.turbo_model,
                    "Z-Image Turbo refinement model",
                )?;
                let upscale_model =
                    require_image_model_field(request.upscale_model, "x4 upscale model")?;
                let upscale_megapixels =
                    request.upscale_megapixels.unwrap_or(1.0).clamp(0.01, 16.0);
                let turbo_steps = request.turbo_steps.unwrap_or(5).clamp(1, 50);
                let turbo_denoise = request.turbo_denoise.unwrap_or(0.35).clamp(0.01, 1.0);
                let settings = serde_json::json!({
                    "model_source": "diffusion_model",
                    "workflow_profile": "z-image-onepass-v2",
                    "base_model": diffusion_model.clone(),
                    "turbo_model": turbo_model.clone(),
                    "text_encoder": text_encoder.clone(),
                    "vae_model": vae_model.clone(),
                    "upscale_model": upscale_model.clone(),
                    "upscale_megapixels": upscale_megapixels,
                    "post_upscale_method": "lanczos",
                    "post_upscale_scale_by": 0.5,
                    "turbo_positive_prompt": "masterpiece, 4k",
                    "turbo_negative_prompt": "",
                    "turbo_steps": turbo_steps,
                    "turbo_cfg": 1.0,
                    "turbo_sampler_name": "dpmpp_2m_sde",
                    "turbo_scheduler": "beta",
                    "turbo_denoise": turbo_denoise,
                    "comfy_output_ownership": "temporary_transport",
                    "durable_output_ownership": "localcreator_project",
                    "negative_prompt": negative_prompt.clone(),
                    "width": width,
                    "height": height,
                    "steps": steps,
                    "cfg": cfg,
                    "sampler_name": request.sampler_name.clone(),
                    "scheduler": request.scheduler.clone(),
                    "requested_seed": request.seed
                });

                (
                    ComfyImageWorkflowSelection::IntegratedZImage {
                        base_model: diffusion_model,
                        turbo_model,
                        text_encoder,
                        vae_model,
                        upscale_model,
                        upscale_megapixels,
                        turbo_steps,
                        turbo_denoise,
                    },
                    "z-image",
                    "text-to-image-with-turbo-upscale",
                    settings,
                )
            } else {
                let settings = serde_json::json!({
                    "model_source": "diffusion_model",
                    "workflow_profile": z_image_workflow_profile_id(profile),
                    "diffusion_model": diffusion_model.clone(),
                    "text_encoder": text_encoder.clone(),
                    "vae_model": vae_model.clone(),
                    "negative_prompt": negative_prompt.clone(),
                    "width": width,
                    "height": height,
                    "steps": steps,
                    "cfg": cfg,
                    "sampler_name": request.sampler_name.clone(),
                    "scheduler": request.scheduler.clone(),
                    "requested_seed": request.seed
                });

                (
                    ComfyImageWorkflowSelection::DiffusionModel {
                        profile,
                        diffusion_model,
                        text_encoder,
                        vae_model,
                    },
                    "comfy-z-image-turbo",
                    "diffusion-model-text-to-image",
                    settings,
                )
            }
        }
        ComfyImageModelSource::Checkpoint => {
            let checkpoint = require_image_model_field(request.checkpoint, "checkpoint")?;
            let settings = serde_json::json!({
                "model_source": "checkpoint",
                "checkpoint": checkpoint.clone(),
                "negative_prompt": negative_prompt.clone(),
                "width": width,
                "height": height,
                "steps": steps,
                "cfg": cfg,
                "sampler_name": request.sampler_name.clone(),
                "scheduler": request.scheduler.clone(),
                "requested_seed": request.seed
            });

            (
                ComfyImageWorkflowSelection::Checkpoint { checkpoint },
                "comfy-standard-checkpoint",
                "checkpoint-text-to-image",
                settings,
            )
        }
    };

    let mut job = create_catalog_job(
        &catalog,
        CreateCatalogJob {
            project_id: project.id.clone(),
            job_type: "image".to_owned(),
            plugin_id: plugin_id.to_owned(),
            plugin_version: "0.1.0".to_owned(),
            capability: capability.to_owned(),
            original_prompt: request.prompt.clone(),
            accepted_prompt: request.prompt.clone(),
            seed: Some(seed),
            settings,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_CREATE_FAILED",
        message: "Image generation job could not be created.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_image_generation_progress(
        &app,
        &job,
        None,
        "preparing",
        2,
        "LocalCreator prepared the image generation job.",
    );

    let filename_prefix = format!(
        "LocalCreator_{}_{}",
        safe_component(&project.id),
        short_id(&job.id)
    );
    let workflow = match workflow_selection {
        ComfyImageWorkflowSelection::DiffusionModel {
            profile,
            diffusion_model,
            text_encoder,
            vae_model,
        } => build_z_image_text_to_image_workflow(&ComfyZImageWorkflowInput {
            profile,
            diffusion_model,
            text_encoder,
            vae_model,
            prompt: request.prompt.clone(),
            negative_prompt,
            seed,
            width,
            height,
            steps,
            cfg,
            sampler_name: request.sampler_name.clone(),
            scheduler: request.scheduler.clone(),
            filename_prefix,
        }),
        ComfyImageWorkflowSelection::Checkpoint { checkpoint } => {
            build_checkpoint_text_to_image_workflow(&ComfyCheckpointWorkflowInput {
                checkpoint,
                prompt: request.prompt.clone(),
                negative_prompt,
                seed,
                width,
                height,
                steps,
                cfg,
                sampler_name: request.sampler_name.clone(),
                scheduler: request.scheduler.clone(),
                filename_prefix,
            })
        }
        ComfyImageWorkflowSelection::IntegratedZImage {
            base_model,
            turbo_model,
            text_encoder,
            vae_model,
            upscale_model,
            upscale_megapixels,
            turbo_steps,
            turbo_denoise,
        } => build_z_image_integrated_upscale_workflow(&ComfyZImageIntegratedWorkflowInput {
            base_model,
            turbo_model,
            text_encoder,
            vae_model,
            upscale_model,
            prompt: request.prompt.clone(),
            negative_prompt,
            seed,
            width,
            height,
            steps,
            cfg,
            sampler_name: request.sampler_name.clone(),
            scheduler: request.scheduler.clone(),
            upscale_megapixels,
            turbo_steps,
            turbo_denoise,
            filename_prefix,
        }),
    };

    let submit = submit_comfy_prompt(
        &request.server_url,
        workflow,
        Some(format!("localcreator-{}", job.id)),
        30_000,
    )
    .await;
    if !submit.ok {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "ENGINE_UNAVAILABLE",
            &submit.title,
            &submit.message,
            submit.technical_details.clone(),
        )?;
        return Ok(GenerateComfyCheckpointImageResult {
            ok: false,
            title: submit.title,
            message: submit.message,
            job,
            prompt_id: submit.prompt_id,
            outputs: Vec::new(),
            technical_details: submit.technical_details,
        });
    }

    let Some(prompt_id) = submit.prompt_id.clone() else {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "INVALID_WORKFLOW",
            "ComfyUI submission response was not recognized",
            "The /prompt response did not include prompt_id.",
            submit.technical_details.clone(),
        )?;
        return Ok(GenerateComfyCheckpointImageResult {
            ok: false,
            title: "ComfyUI submission response was not recognized".to_owned(),
            message: "The /prompt response did not include prompt_id.".to_owned(),
            job,
            prompt_id: None,
            outputs: Vec::new(),
            technical_details: submit.technical_details,
        });
    };

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "running".to_owned(),
            progress: 10,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Image generation job could not be marked running.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_image_generation_progress(
        &app,
        &job,
        Some(&prompt_id),
        "submitted",
        10,
        "ComfyUI accepted the workflow and returned a prompt ID.",
    );
    emit_image_generation_progress(
        &app,
        &job,
        Some(&prompt_id),
        "waiting_history",
        35,
        "Waiting for ComfyUI history to report generated image outputs.",
    );

    let history =
        wait_for_comfy_history_outputs(&request.server_url, &prompt_id, 10 * 60 * 1000, 1500).await;
    if !history.ok {
        if let Some(cancelled_job) = cancelled_catalog_job(&catalog, &job.id) {
            emit_image_generation_progress(
                &app,
                &cancelled_job,
                Some(&prompt_id),
                "cancelled",
                cancelled_job.progress,
                "Image generation was cancelled.",
            );
            return Ok(GenerateComfyCheckpointImageResult {
                ok: false,
                title: "Image generation cancelled".to_owned(),
                message: "LocalCreator requested ComfyUI interruption for this job.".to_owned(),
                job: cancelled_job,
                prompt_id: Some(prompt_id),
                outputs: Vec::new(),
                technical_details: history.technical_details,
            });
        }
        job = mark_job_failed(
            &catalog,
            &job.id,
            "OUTPUT_MISSING",
            &history.title,
            &history.message,
            history.technical_details.clone(),
        )?;
        return Ok(GenerateComfyCheckpointImageResult {
            ok: false,
            title: history.title,
            message: history.message,
            job,
            prompt_id: Some(prompt_id),
            outputs: Vec::new(),
            technical_details: history.technical_details,
        });
    }

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "finalizing".to_owned(),
            progress: 90,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Image generation job could not be marked finalizing.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_image_generation_progress(
        &app,
        &job,
        Some(&prompt_id),
        "copying_outputs",
        90,
        "ComfyUI outputs were found. Copying generated files into the project.",
    );

    let mut outputs = Vec::new();
    for output in history
        .outputs
        .iter()
        .filter(|output| output.kind == "images")
    {
        if let Some(cancelled_job) = cancelled_catalog_job(&catalog, &job.id) {
            emit_image_generation_progress(
                &app,
                &cancelled_job,
                Some(&prompt_id),
                "cancelled",
                cancelled_job.progress,
                "Image generation was cancelled before output copy completed.",
            );
            return Ok(GenerateComfyCheckpointImageResult {
                ok: false,
                title: "Image generation cancelled".to_owned(),
                message: "LocalCreator requested ComfyUI interruption for this job.".to_owned(),
                job: cancelled_job,
                prompt_id: Some(prompt_id),
                outputs,
                technical_details: None,
            });
        }
        let bytes = match download_comfy_output(&request.server_url, output, 30_000).await {
            Ok(bytes) => bytes,
            Err(error) => {
                job = mark_job_failed(
                    &catalog,
                    &job.id,
                    "OUTPUT_MISSING",
                    "ComfyUI image output could not be downloaded",
                    "ComfyUI reported an image, but /view did not return the file.",
                    Some(error),
                )?;
                return Ok(GenerateComfyCheckpointImageResult {
                    ok: false,
                    title: "ComfyUI image output could not be downloaded".to_owned(),
                    message: "ComfyUI reported an image, but /view did not return the file."
                        .to_owned(),
                    job,
                    prompt_id: Some(prompt_id),
                    outputs,
                    technical_details: None,
                });
            }
        };
        let sha256 = sha256_hex(&bytes);
        let (absolute_path, relative_path) = reserve_project_image_path(
            Path::new(&project.directory_path),
            &job.id,
            &output.filename,
        );
        if let Some(parent) = absolute_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|error| CommandError {
                    code: "OUTPUT_DIR_CREATE_FAILED",
                    message: "Project output directory could not be created.".to_owned(),
                    details: Some(error.to_string()),
                })?;
        }
        tokio::fs::write(&absolute_path, bytes)
            .await
            .map_err(|error| CommandError {
                code: "OUTPUT_WRITE_FAILED",
                message: "Generated image could not be written into the project.".to_owned(),
                details: Some(error.to_string()),
            })?;
        let artifact = register_output_artifact(
            &catalog,
            RegisterOutputArtifact {
                job_id: job.id.clone(),
                project_id: project.id.clone(),
                kind: "image".to_owned(),
                relative_path,
                sha256: Some(sha256),
            },
        )
        .map_err(|error| CommandError {
            code: "OUTPUT_REGISTER_FAILED",
            message: "Generated image metadata could not be registered.".to_owned(),
            details: Some(error.to_string()),
        })?;

        outputs.push(GeneratedImageOutput {
            artifact,
            source: output.clone(),
            absolute_path: absolute_path.to_string_lossy().to_string(),
        });
    }

    if outputs.is_empty() {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "OUTPUT_MISSING",
            "ComfyUI history did not include image outputs",
            "The workflow completed, but LocalCreator did not find an image output entry.",
            None,
        )?;
        return Ok(GenerateComfyCheckpointImageResult {
            ok: false,
            title: "ComfyUI history did not include image outputs".to_owned(),
            message: "The workflow completed, but LocalCreator did not find an image output entry."
                .to_owned(),
            job,
            prompt_id: Some(prompt_id),
            outputs,
            technical_details: None,
        });
    }

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "completed".to_owned(),
            progress: 100,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Image generation job could not be marked completed.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_image_generation_progress(
        &app,
        &job,
        Some(&prompt_id),
        "completed",
        100,
        "Image generation completed and outputs were registered.",
    );

    Ok(GenerateComfyCheckpointImageResult {
        ok: true,
        title: "Image generated".to_owned(),
        message: "ComfyUI generated an image and LocalCreator copied it into the project."
            .to_owned(),
        job,
        prompt_id: Some(prompt_id),
        outputs,
        technical_details: None,
    })
}

#[tauri::command]
async fn generate_comfy_upscale<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: GenerateComfyUpscaleRequest,
) -> CommandResult<GenerateComfyUpscaleResult> {
    if request.scale != 2 && request.scale != 4 {
        return Err(CommandError {
            code: "UPSCALE_SCALE_UNSUPPORTED",
            message: "Faithful upscale supports 2x or 4x output.".to_owned(),
            details: Some(request.scale.to_string()),
        });
    }
    if request.output_format.trim().to_ascii_lowercase() != "png" {
        return Err(CommandError {
            code: "UPSCALE_OUTPUT_FORMAT_UNSUPPORTED",
            message: "Faithful upscale outputs PNG files only.".to_owned(),
            details: Some(request.output_format),
        });
    }

    let options = fetch_comfy_upscale_options(&request.server_url, 5000).await;
    if !options.ok {
        return Err(CommandError {
            code: "UPSCALE_NOT_READY",
            message: options.message,
            details: Some(options.missing_nodes.join(", ")),
        });
    }
    let model = request.model.trim().to_owned();
    if !options.models.iter().any(|candidate| candidate == &model) {
        return Err(CommandError {
            code: "UPSCALE_MODEL_UNAVAILABLE",
            message: "The selected faithful upscale model is not available in ComfyUI.".to_owned(),
            details: Some(model),
        });
    }

    let source_image_path = request.source_image_path.trim().to_owned();
    if source_image_path.is_empty() {
        return Err(CommandError {
            code: "UPSCALE_SOURCE_IMAGE_MISSING",
            message: "Select a source image before generating an upscale.".to_owned(),
            details: None,
        });
    }
    let source_image = PathBuf::from(&source_image_path);
    validate_source_image_path(&source_image)?;
    let source_bytes = tokio::fs::read(&source_image)
        .await
        .map_err(|error| CommandError {
            code: "UPSCALE_SOURCE_IMAGE_UNREADABLE",
            message: "Selected source image could not be read.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if source_bytes.len() as u64 > SOURCE_IMAGE_MAX_BYTES {
        return Err(CommandError {
            code: "UPSCALE_SOURCE_IMAGE_TOO_LARGE",
            message: "Selected source image is too large for faithful upscale staging.".to_owned(),
            details: Some(format!(
                "{} bytes > {} bytes",
                source_bytes.len(),
                SOURCE_IMAGE_MAX_BYTES
            )),
        });
    }

    let source_image_sha256 = sha256_hex(&source_bytes);
    let catalog = catalog_path(&app)?;
    let project =
        get_catalog_project_by_id(&catalog, &request.project_id).map_err(|error| CommandError {
            code: "PROJECT_NOT_FOUND",
            message: "Selected project could not be found in the metadata catalog.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let native_scale = infer_upscale_model_scale(&model);
    let post_scale_by = request.scale as f64 / native_scale;
    if !(0.01..=8.0).contains(&post_scale_by) {
        return Err(CommandError {
            code: "UPSCALE_MODEL_SCALE_UNSUPPORTED",
            message: "The selected model cannot produce the requested output scale.".to_owned(),
            details: Some(format!("requested={} native={native_scale}", request.scale)),
        });
    }

    let mut job = create_catalog_job(
        &catalog,
        CreateCatalogJob {
            project_id: project.id.clone(),
            job_type: "image".to_owned(),
            plugin_id: "image-upscale".to_owned(),
            plugin_version: "0.1.0".to_owned(),
            capability: "faithful-upscale".to_owned(),
            original_prompt: "Faithful image upscale".to_owned(),
            accepted_prompt: "Faithful image upscale".to_owned(),
            seed: None,
            settings: serde_json::json!({
                "workflow_profile": "faithful-model-upscale",
                "workflow_binding_status": "connected",
                "model": model.clone(),
                "requested_scale": request.scale,
                "post_scale_by": post_scale_by,
                "source_image_sha256": source_image_sha256,
                "output_format": "png"
            }),
        },
    )
    .map_err(|error| CommandError {
        code: "UPSCALE_JOB_CREATE_FAILED",
        message: "Faithful upscale job could not be created.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_upscale_generation_progress(
        &app,
        &job,
        None,
        "preparing",
        2,
        "LocalCreator prepared the faithful upscale job.",
    );

    let staged_image = match stage_source_media_for_comfy_input(
        &app,
        &project.id,
        &job.id,
        &source_image_path,
        SourceMediaKind::Image,
    )
    .await
    {
        Ok(staged) => staged,
        Err(error) => {
            job = mark_job_failed(
                &catalog,
                &job.id,
                error.code,
                &error.message,
                "The source image could not be staged for ComfyUI.",
                error.details.clone(),
            )?;
            return Ok(GenerateComfyUpscaleResult {
                ok: false,
                title: error.message,
                message: "The source image could not be staged for ComfyUI.".to_owned(),
                job,
                prompt_id: None,
                outputs: Vec::new(),
                technical_details: error.details,
            });
        }
    };

    let filename_prefix = format!(
        "LocalCreator_{}_upscale_{}",
        safe_component(&project.id),
        short_id(&job.id)
    );
    let workflow = build_comfy_faithful_upscale_workflow(&ComfyUpscaleWorkflowInput {
        upscale_model: model,
        source_image: staged_image.input_filename,
        post_scale_by,
        filename_prefix,
    });
    let submit = submit_comfy_prompt(
        &request.server_url,
        workflow,
        Some(format!("localcreator-{}", job.id)),
        30_000,
    )
    .await;
    if !submit.ok {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "ENGINE_UNAVAILABLE",
            &submit.title,
            &submit.message,
            submit.technical_details.clone(),
        )?;
        return Ok(GenerateComfyUpscaleResult {
            ok: false,
            title: submit.title,
            message: submit.message,
            job,
            prompt_id: submit.prompt_id,
            outputs: Vec::new(),
            technical_details: submit.technical_details,
        });
    }
    let Some(prompt_id) = submit.prompt_id.clone() else {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "INVALID_WORKFLOW",
            "ComfyUI submission response was not recognized",
            "The /prompt response did not include prompt_id.",
            submit.technical_details.clone(),
        )?;
        return Ok(GenerateComfyUpscaleResult {
            ok: false,
            title: "ComfyUI submission response was not recognized".to_owned(),
            message: "The /prompt response did not include prompt_id.".to_owned(),
            job,
            prompt_id: None,
            outputs: Vec::new(),
            technical_details: submit.technical_details,
        });
    };

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "running".to_owned(),
            progress: 10,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "UPSCALE_JOB_UPDATE_FAILED",
        message: "Faithful upscale job could not be marked running.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_upscale_generation_progress(
        &app,
        &job,
        Some(&prompt_id),
        "submitted",
        10,
        "ComfyUI accepted the faithful upscale workflow.",
    );
    emit_upscale_generation_progress(
        &app,
        &job,
        Some(&prompt_id),
        "waiting_history",
        35,
        "Waiting for ComfyUI to report the upscaled image.",
    );
    let history =
        wait_for_comfy_history_outputs(&request.server_url, &prompt_id, 15 * 60 * 1000, 1500).await;
    if !history.ok {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "OUTPUT_MISSING",
            &history.title,
            &history.message,
            history.technical_details.clone(),
        )?;
        return Ok(GenerateComfyUpscaleResult {
            ok: false,
            title: history.title,
            message: history.message,
            job,
            prompt_id: Some(prompt_id),
            outputs: Vec::new(),
            technical_details: history.technical_details,
        });
    }

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "finalizing".to_owned(),
            progress: 90,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "UPSCALE_JOB_UPDATE_FAILED",
        message: "Faithful upscale job could not be marked finalizing.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_upscale_generation_progress(
        &app,
        &job,
        Some(&prompt_id),
        "copying_outputs",
        90,
        "Copying the upscaled image into the project.",
    );

    let mut outputs = Vec::new();
    for output in history
        .outputs
        .iter()
        .filter(|output| output.kind == "images")
    {
        let bytes = match download_comfy_output(&request.server_url, output, 60_000).await {
            Ok(bytes) => bytes,
            Err(error) => {
                job = mark_job_failed(
                    &catalog,
                    &job.id,
                    "OUTPUT_MISSING",
                    "ComfyUI upscale output could not be downloaded",
                    "ComfyUI reported an image, but /view did not return the file.",
                    Some(error),
                )?;
                return Ok(GenerateComfyUpscaleResult {
                    ok: false,
                    title: "ComfyUI upscale output could not be downloaded".to_owned(),
                    message: "ComfyUI reported an image, but /view did not return the file."
                        .to_owned(),
                    job,
                    prompt_id: Some(prompt_id),
                    outputs,
                    technical_details: None,
                });
            }
        };
        if bytes.is_empty() {
            job = mark_job_failed(
                &catalog,
                &job.id,
                "OUTPUT_EMPTY",
                "ComfyUI returned an empty upscale image",
                "The upscale workflow completed without image bytes.",
                None,
            )?;
            return Ok(GenerateComfyUpscaleResult {
                ok: false,
                title: "ComfyUI returned an empty upscale image".to_owned(),
                message: "The upscale workflow completed without image bytes.".to_owned(),
                job,
                prompt_id: Some(prompt_id),
                outputs,
                technical_details: None,
            });
        }
        let sha256 = sha256_hex(&bytes);
        let (absolute_path, relative_path) = reserve_project_image_path(
            Path::new(&project.directory_path),
            &job.id,
            &output.filename,
        );
        if let Some(parent) = absolute_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|error| CommandError {
                    code: "UPSCALE_OUTPUT_DIR_CREATE_FAILED",
                    message: "Project output directory could not be created.".to_owned(),
                    details: Some(error.to_string()),
                })?;
        }
        tokio::fs::write(&absolute_path, bytes)
            .await
            .map_err(|error| CommandError {
                code: "UPSCALE_OUTPUT_WRITE_FAILED",
                message: "Upscaled image could not be written into the project.".to_owned(),
                details: Some(error.to_string()),
            })?;
        let artifact = register_output_artifact(
            &catalog,
            RegisterOutputArtifact {
                job_id: job.id.clone(),
                project_id: project.id.clone(),
                kind: "image".to_owned(),
                relative_path,
                sha256: Some(sha256),
            },
        )
        .map_err(|error| CommandError {
            code: "UPSCALE_OUTPUT_REGISTER_FAILED",
            message: "Upscaled image metadata could not be registered.".to_owned(),
            details: Some(error.to_string()),
        })?;
        outputs.push(GeneratedImageOutput {
            artifact,
            source: output.clone(),
            absolute_path: absolute_path.to_string_lossy().to_string(),
        });
    }

    if outputs.is_empty() {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "OUTPUT_MISSING",
            "ComfyUI history did not include an upscaled image",
            "The workflow completed, but LocalCreator did not find an image output entry.",
            None,
        )?;
        return Ok(GenerateComfyUpscaleResult {
            ok: false,
            title: "ComfyUI history did not include an upscaled image".to_owned(),
            message: "The workflow completed, but LocalCreator did not find an image output entry."
                .to_owned(),
            job,
            prompt_id: Some(prompt_id),
            outputs,
            technical_details: None,
        });
    }

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "completed".to_owned(),
            progress: 100,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "UPSCALE_JOB_UPDATE_FAILED",
        message: "Faithful upscale job could not be marked completed.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_upscale_generation_progress(
        &app,
        &job,
        Some(&prompt_id),
        "completed",
        100,
        "Faithful upscale completed and the project image was registered.",
    );

    Ok(GenerateComfyUpscaleResult {
        ok: true,
        title: "Image upscaled".to_owned(),
        message: "ComfyUI upscaled the image and LocalCreator copied it into the project."
            .to_owned(),
        job,
        prompt_id: Some(prompt_id),
        outputs,
        technical_details: Some(format!(
            "Requested {}x output using {}.",
            request.scale,
            request.model.trim()
        )),
    })
}

#[tauri::command]
async fn generate_comfy_ltx_video<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: GenerateComfyLtxVideoRequest,
) -> CommandResult<GenerateComfyLtxVideoResult> {
    let catalog = catalog_path(&app)?;
    let project =
        get_catalog_project_by_id(&catalog, &request.project_id).map_err(|error| CommandError {
            code: "PROJECT_METADATA_MISSING",
            message: "Project metadata could not be loaded for video generation.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let checkpoint = require_video_model_field(&request.checkpoint, "LTX checkpoint")?;
    let text_encoder = require_video_model_field(&request.text_encoder, "text encoder")?;
    let prompt = request.prompt.trim().to_owned();
    if prompt.is_empty() {
        return Err(CommandError {
            code: "PROMPT_MISSING",
            message: "Enter a prompt before generating a video.".to_owned(),
            details: None,
        });
    }

    let source_image_path = match request.mode {
        ComfyVideoMode::T2v => None,
        ComfyVideoMode::I2v | ComfyVideoMode::Ia2v => Some(require_video_source_path(
            &request.source_image_path,
            "source image",
        )?),
    };
    let source_audio_path = match request.mode {
        ComfyVideoMode::Ia2v => Some(require_video_source_path(
            &request.source_audio_path,
            "source audio",
        )?),
        ComfyVideoMode::T2v | ComfyVideoMode::I2v => None,
    };

    let required_nodes = match request.mode {
        ComfyVideoMode::T2v => ltx_t2v_required_nodes(),
        ComfyVideoMode::I2v => ltx_i2v_required_nodes(),
        ComfyVideoMode::Ia2v => ltx_ia2v_required_nodes(),
    };
    if !required_nodes.is_empty() {
        let missing_nodes = missing_comfy_nodes(&request.server_url, required_nodes, 5_000)
            .await
            .map_err(|error| CommandError {
                code: "VIDEO_PREFLIGHT_FAILED",
                message: "ComfyUI video workflow nodes could not be checked.".to_owned(),
                details: Some(error),
            })?;
        if !missing_nodes.is_empty() {
            return Err(CommandError {
                code: "VIDEO_NODE_MISSING",
                message: match request.mode {
                    ComfyVideoMode::I2v => {
                        "I2V generation needs the official LTX-2.3 two-stage nodes."
                    }
                    ComfyVideoMode::Ia2v => {
                        "IA2V generation needs the official LTX-2.3 image/audio two-stage nodes."
                    }
                    ComfyVideoMode::T2v => {
                        "T2V generation needs the official LTX-2.3 two-stage nodes."
                    }
                }
                .to_owned(),
                details: Some(missing_nodes.join(", ")),
            });
        }
    }

    let mode_id = video_mode_id(request.mode);
    let seed = resolve_generation_seed(
        request.seed,
        &format!("video|{}|{}|{}", project.id, mode_id, prompt),
    );
    let width = normalize_ltx_official_dimension(request.width);
    let height = normalize_ltx_official_dimension(request.height);
    let fps = request.fps.clamp(8, 60);
    let duration_seconds = request.duration_seconds.clamp(
        LTX_VIDEO_MIN_DURATION_SECONDS,
        LTX_VIDEO_MAX_DURATION_SECONDS,
    );
    let frame_count = normalize_ltx_frame_count(duration_seconds, fps);
    let output_format = "mp4".to_owned();
    let first_stage_steps = 8_u32;
    let refinement_steps = 3_u32;
    let cfg = 1.0_f64;
    let sampler_name = "euler".to_owned();
    let negative_prompt = normalize_optional_text(&request.negative_prompt).unwrap_or_else(|| {
        "low quality, blurry, distorted, watermark, text, logo, flicker, bad anatomy".to_owned()
    });
    let lora_model = normalize_optional_text(&request.lora_model);
    let upscale_model = normalize_optional_text(&request.upscale_model);
    if lora_model.is_none() {
        return Err(CommandError {
            code: "MODEL_MISSING",
            message: "Select the LTX-2.3 distilled LoRA before generating a video.".to_owned(),
            details: None,
        });
    }
    if upscale_model.is_none() {
        return Err(CommandError {
            code: "MODEL_MISSING",
            message: "Select the LTX-2.3 latent upscaler before generating a video.".to_owned(),
            details: None,
        });
    }
    let (plugin_id, capability, workflow_profile) = video_mode_metadata(request.mode);

    let mut job = create_catalog_job(
        &catalog,
        CreateCatalogJob {
            project_id: project.id.clone(),
            job_type: "video".to_owned(),
            plugin_id: plugin_id.to_owned(),
            plugin_version: "0.1.0".to_owned(),
            capability: capability.to_owned(),
            original_prompt: prompt.clone(),
            accepted_prompt: prompt.clone(),
            seed: Some(seed),
            settings: serde_json::json!({
                "workflow_binding_status": "connected",
                "workflow_profile": workflow_profile,
                "mode": mode_id,
                "checkpoint": checkpoint.clone(),
                "text_encoder": text_encoder.clone(),
                "lora_model": lora_model.clone(),
                "latent_upscale_model": upscale_model.clone(),
                "negative_prompt": negative_prompt.clone(),
                "source_image_path": source_image_path.clone(),
                "source_audio_path": source_audio_path.clone(),
                "duration_seconds": duration_seconds,
                "frame_count": frame_count,
                "width": width,
                "height": height,
                "fps": fps,
                "first_stage_steps": first_stage_steps,
                "refinement_steps": refinement_steps,
                "cfg": cfg,
                "sampler_name": sampler_name.clone(),
                "output_format": output_format.clone(),
                "requested_output_format": request.output_format,
                "image_conditioning_strength": 0.7,
                "distilled_lora_strength": 0.5,
                "requested_seed": request.seed,
                "camera_intensity": request.camera_intensity.clone(),
                "motion_intensity": request.motion_intensity.clone(),
                "identity_preservation": request.identity_preservation.clone()
            }),
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_CREATE_FAILED",
        message: "Video generation job could not be created.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_video_generation_progress(
        &app,
        &job,
        None,
        "preparing",
        2,
        "LocalCreator prepared the video generation job.",
    );

    let staged_image = if let Some(path) = source_image_path.as_deref() {
        match stage_source_media_for_comfy_input(
            &app,
            &project.id,
            &job.id,
            path,
            SourceMediaKind::Image,
        )
        .await
        {
            Ok(staged) => Some(staged),
            Err(error) => {
                job = mark_job_failed(
                    &catalog,
                    &job.id,
                    "INPUT_UNREADABLE",
                    "Source image could not be staged for ComfyUI",
                    &error.message,
                    error.details,
                )?;
                return Ok(GenerateComfyLtxVideoResult {
                    ok: false,
                    title: "Source image could not be staged for ComfyUI".to_owned(),
                    message: "LocalCreator could not copy the selected source image into the ComfyUI input staging folder.".to_owned(),
                    job,
                    prompt_id: None,
                    outputs: Vec::new(),
                    technical_details: None,
                });
            }
        }
    } else {
        None
    };
    let staged_audio = if let Some(path) = source_audio_path.as_deref() {
        match stage_source_media_for_comfy_input(
            &app,
            &project.id,
            &job.id,
            path,
            SourceMediaKind::Audio,
        )
        .await
        {
            Ok(staged) => Some(staged),
            Err(error) => {
                job = mark_job_failed(
                    &catalog,
                    &job.id,
                    "INPUT_UNREADABLE",
                    "Source audio could not be staged for ComfyUI",
                    &error.message,
                    error.details,
                )?;
                return Ok(GenerateComfyLtxVideoResult {
                    ok: false,
                    title: "Source audio could not be staged for ComfyUI".to_owned(),
                    message: "LocalCreator could not copy the selected source audio into the ComfyUI input staging folder.".to_owned(),
                    job,
                    prompt_id: None,
                    outputs: Vec::new(),
                    technical_details: None,
                });
            }
        }
    } else {
        None
    };

    let filename_prefix = format!(
        "video/LocalCreator_{}_{}",
        safe_component(&project.id),
        short_id(&job.id)
    );
    let workflow = match request.mode {
        ComfyVideoMode::T2v => {
            build_ltx_text_to_video_workflow(&ComfyLtxTextToVideoWorkflowInput {
                checkpoint,
                text_encoder,
                distilled_lora: lora_model.clone().expect("validated distilled LoRA"),
                latent_upscale_model: upscale_model.clone().expect("validated latent upscaler"),
                prompt,
                negative_prompt,
                seed,
                width,
                height,
                frame_count,
                fps,
                output_format: output_format.clone(),
                filename_prefix,
            })
        }
        ComfyVideoMode::I2v => {
            let staged_image = staged_image.as_ref().ok_or_else(|| CommandError {
                code: "SOURCE_IMAGE_MISSING",
                message: "I2V source image was not staged.".to_owned(),
                details: None,
            })?;
            build_ltx_image_to_video_workflow(&ComfyLtxImageToVideoWorkflowInput {
                checkpoint,
                text_encoder,
                distilled_lora: lora_model.clone().expect("validated distilled LoRA"),
                latent_upscale_model: upscale_model.clone().expect("validated latent upscaler"),
                prompt,
                negative_prompt,
                source_image: staged_image.input_filename.clone(),
                seed,
                width,
                height,
                frame_count,
                fps,
                output_format: output_format.clone(),
                filename_prefix,
            })
        }
        ComfyVideoMode::Ia2v => {
            let staged_image = staged_image.as_ref().ok_or_else(|| CommandError {
                code: "SOURCE_IMAGE_MISSING",
                message: "IA2V source image was not staged.".to_owned(),
                details: None,
            })?;
            let staged_audio = staged_audio.as_ref().ok_or_else(|| CommandError {
                code: "SOURCE_AUDIO_MISSING",
                message: "IA2V source audio was not staged.".to_owned(),
                details: None,
            })?;
            build_ltx_ia2v_workflow(&ComfyLtxIa2vWorkflowInput {
                checkpoint,
                text_encoder,
                distilled_lora: lora_model.clone().expect("validated distilled LoRA"),
                latent_upscale_model: upscale_model.clone().expect("validated latent upscaler"),
                prompt,
                negative_prompt,
                source_image: staged_image.input_filename.clone(),
                source_audio: staged_audio.input_filename.clone(),
                seed,
                width,
                height,
                frame_count,
                fps,
                output_format: output_format.clone(),
                filename_prefix,
            })
        }
    };

    let submit = submit_comfy_prompt(
        &request.server_url,
        workflow,
        Some(format!("localcreator-{}", job.id)),
        30_000,
    )
    .await;
    if !submit.ok {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "ENGINE_UNAVAILABLE",
            &submit.title,
            &submit.message,
            submit.technical_details.clone(),
        )?;
        return Ok(GenerateComfyLtxVideoResult {
            ok: false,
            title: submit.title,
            message: submit.message,
            job,
            prompt_id: submit.prompt_id,
            outputs: Vec::new(),
            technical_details: submit.technical_details,
        });
    }

    let Some(prompt_id) = submit.prompt_id.clone() else {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "INVALID_WORKFLOW",
            "ComfyUI submission response was not recognized",
            "The /prompt response did not include prompt_id.",
            submit.technical_details.clone(),
        )?;
        return Ok(GenerateComfyLtxVideoResult {
            ok: false,
            title: "ComfyUI submission response was not recognized".to_owned(),
            message: "The /prompt response did not include prompt_id.".to_owned(),
            job,
            prompt_id: None,
            outputs: Vec::new(),
            technical_details: submit.technical_details,
        });
    };

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "running".to_owned(),
            progress: 10,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Video generation job could not be marked running.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_video_generation_progress(
        &app,
        &job,
        Some(&prompt_id),
        "submitted",
        10,
        "ComfyUI accepted the LTX video workflow and returned a prompt ID.",
    );
    emit_video_generation_progress(
        &app,
        &job,
        Some(&prompt_id),
        "waiting_history",
        35,
        "Waiting for ComfyUI history to report generated video outputs.",
    );

    let history =
        wait_for_comfy_history_outputs(&request.server_url, &prompt_id, 30 * 60 * 1000, 2000).await;
    if !history.ok {
        if let Some(cancelled_job) = cancelled_catalog_job(&catalog, &job.id) {
            emit_video_generation_progress(
                &app,
                &cancelled_job,
                Some(&prompt_id),
                "cancelled",
                cancelled_job.progress,
                "Video generation was cancelled.",
            );
            return Ok(GenerateComfyLtxVideoResult {
                ok: false,
                title: "Video generation cancelled".to_owned(),
                message: "LocalCreator requested ComfyUI interruption for this job.".to_owned(),
                job: cancelled_job,
                prompt_id: Some(prompt_id),
                outputs: Vec::new(),
                technical_details: history.technical_details,
            });
        }
        job = mark_job_failed(
            &catalog,
            &job.id,
            "OUTPUT_MISSING",
            &history.title,
            &history.message,
            history.technical_details.clone(),
        )?;
        return Ok(GenerateComfyLtxVideoResult {
            ok: false,
            title: history.title,
            message: history.message,
            job,
            prompt_id: Some(prompt_id),
            outputs: Vec::new(),
            technical_details: history.technical_details,
        });
    }

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "finalizing".to_owned(),
            progress: 90,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Video generation job could not be marked finalizing.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_video_generation_progress(
        &app,
        &job,
        Some(&prompt_id),
        "copying_outputs",
        90,
        "ComfyUI video outputs were found. Copying generated files into the project.",
    );

    let mut outputs = Vec::new();
    for output in history
        .outputs
        .iter()
        .filter(|output| is_video_output(output))
    {
        let bytes = match download_comfy_output(&request.server_url, output, 60_000).await {
            Ok(bytes) => bytes,
            Err(error) => {
                job = mark_job_failed(
                    &catalog,
                    &job.id,
                    "OUTPUT_MISSING",
                    "ComfyUI video output could not be downloaded",
                    "ComfyUI reported a video, but /view did not return the file.",
                    Some(error),
                )?;
                return Ok(GenerateComfyLtxVideoResult {
                    ok: false,
                    title: "ComfyUI video output could not be downloaded".to_owned(),
                    message: "ComfyUI reported a video, but /view did not return the file."
                        .to_owned(),
                    job,
                    prompt_id: Some(prompt_id),
                    outputs,
                    technical_details: None,
                });
            }
        };
        let sha256 = sha256_hex(&bytes);
        let (absolute_path, relative_path) = reserve_project_video_path(
            Path::new(&project.directory_path),
            &job.id,
            &output.filename,
        );
        if let Some(parent) = absolute_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|error| CommandError {
                    code: "OUTPUT_DIR_CREATE_FAILED",
                    message: "Project video output directory could not be created.".to_owned(),
                    details: Some(error.to_string()),
                })?;
        }
        tokio::fs::write(&absolute_path, bytes)
            .await
            .map_err(|error| CommandError {
                code: "OUTPUT_WRITE_FAILED",
                message: "Generated video could not be written into the project.".to_owned(),
                details: Some(error.to_string()),
            })?;
        let artifact = register_output_artifact(
            &catalog,
            RegisterOutputArtifact {
                job_id: job.id.clone(),
                project_id: project.id.clone(),
                kind: "video".to_owned(),
                relative_path,
                sha256: Some(sha256),
            },
        )
        .map_err(|error| CommandError {
            code: "OUTPUT_REGISTER_FAILED",
            message: "Generated video metadata could not be registered.".to_owned(),
            details: Some(error.to_string()),
        })?;

        outputs.push(GeneratedVideoOutput {
            artifact,
            source: output.clone(),
            absolute_path: absolute_path.to_string_lossy().to_string(),
        });
    }

    if outputs.is_empty() {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "OUTPUT_MISSING",
            "ComfyUI history did not include video outputs",
            "The workflow completed, but LocalCreator did not find a video output entry.",
            None,
        )?;
        return Ok(GenerateComfyLtxVideoResult {
            ok: false,
            title: "ComfyUI history did not include video outputs".to_owned(),
            message: "The workflow completed, but LocalCreator did not find a video output entry."
                .to_owned(),
            job,
            prompt_id: Some(prompt_id),
            outputs,
            technical_details: None,
        });
    }

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "completed".to_owned(),
            progress: 100,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Video generation job could not be marked completed.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_video_generation_progress(
        &app,
        &job,
        Some(&prompt_id),
        "completed",
        100,
        "Video generation completed and outputs were registered.",
    );

    Ok(GenerateComfyLtxVideoResult {
        ok: true,
        title: "Video generated".to_owned(),
        message: "ComfyUI generated a video and LocalCreator copied it into the project."
            .to_owned(),
        job,
        prompt_id: Some(prompt_id),
        outputs,
        technical_details: None,
    })
}

#[tauri::command]
async fn generate_comfy_ace_step_music<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: GenerateComfyAceStepMusicRequest,
) -> CommandResult<GenerateAceStepMusicResult> {
    let style_prompt = request.style_prompt.trim().to_owned();
    if style_prompt.is_empty() {
        return Err(CommandError {
            code: "PROMPT_MISSING",
            message: "Enter a music style prompt before generating.".to_owned(),
            details: None,
        });
    }
    let output_format = request.output_format.trim().to_ascii_lowercase();
    if output_format != "mp3" {
        return Err(CommandError {
            code: "OUTPUT_FORMAT_UNSUPPORTED",
            message: "The current ComfyUI ACE-Step workflow outputs MP3 audio.".to_owned(),
            details: Some(request.output_format),
        });
    }

    let catalog = catalog_path(&app)?;
    let project =
        get_catalog_project_by_id(&catalog, &request.project_id).map_err(|error| CommandError {
            code: "PROJECT_NOT_FOUND",
            message: "Selected project could not be found in the metadata catalog.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let checkpoint = request.checkpoint.trim().to_owned();
    let duration_seconds = request.duration_seconds.clamp(10, 600);
    let candidate_count = request.candidate_count.clamp(1, 4);
    let quality_preset = normalize_choice(
        &request.quality_preset,
        &["draft", "balanced", "high"],
        "draft",
    );
    let requested_lyrics = normalize_optional_text(&request.lyrics);
    let (instrumental, lyrics) =
        resolve_comfy_ace_step_vocal_input(request.instrumental, requested_lyrics.clone());
    let tags = if instrumental && !style_prompt.to_ascii_lowercase().contains("instrumental") {
        format!("instrumental, {style_prompt}")
    } else {
        style_prompt.clone()
    };
    let language = comfy_ace_step_language(&request.language, &lyrics);
    let seed = resolve_generation_seed(
        request.seed,
        &format!(
            "comfy-ace-step|{}|{}|{}",
            project.id, style_prompt, candidate_count
        ),
    );
    let steps = match quality_preset.as_str() {
        "high" => 16_u32,
        "balanced" => 12_u32,
        _ => 8_u32,
    };

    let mut job = create_catalog_job(
        &catalog,
        CreateCatalogJob {
            project_id: project.id.clone(),
            job_type: "music".to_owned(),
            plugin_id: "ace-step-1-5".to_owned(),
            plugin_version: "0.1.0".to_owned(),
            capability: "text-to-music".to_owned(),
            original_prompt: style_prompt.clone(),
            accepted_prompt: tags.clone(),
            seed: Some(seed),
            settings: serde_json::json!({
                "adapter_mode": "comfyui_workflow",
                "engine": "comfyui",
                "server_url": request.server_url.clone(),
                "checkpoint": checkpoint.clone(),
                "style_prompt": style_prompt.clone(),
                "lyrics": requested_lyrics.clone(),
                "instrumental": instrumental,
                "requested_instrumental": request.instrumental,
                "duration_seconds": duration_seconds,
                "language": language,
                "quality_preset": quality_preset,
                "candidate_count": candidate_count,
                "output_format": output_format,
                "requested_seed": request.seed,
                "resolved_seed": seed,
                "steps": steps
            }),
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_CREATE_FAILED",
        message: "Music generation job could not be created.".to_owned(),
        details: Some(error.to_string()),
    })?;

    emit_music_generation_progress(
        &app,
        &job,
        "validating",
        5,
        "Checking the Existing ComfyUI ACE-Step workflow requirements.",
    );
    let options = fetch_comfy_ace_step_music_options(&request.server_url, 10_000).await;
    if !options.ok {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "COMFY_ACE_STEP_UNAVAILABLE",
            &options.title,
            &options.message,
            options.technical_details,
        )?;
        emit_music_generation_progress(
            &app,
            &job,
            "failed",
            100,
            "ComfyUI ACE-Step requirements were not available.",
        );
        return Ok(GenerateAceStepMusicResult {
            ok: false,
            title: options.title,
            message: options.message,
            job,
            outputs: Vec::new(),
            adapter_mode: "comfyui_workflow".to_owned(),
            technical_details: None,
        });
    }
    if checkpoint.is_empty() || !options.checkpoints.contains(&checkpoint) {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "ACE_STEP_CHECKPOINT_UNAVAILABLE",
            "Selected ACE-Step checkpoint was not reported by ComfyUI",
            "Load ACE-Step models again and select a checkpoint recognized by the configured ComfyUI server.",
            Some(checkpoint),
        )?;
        emit_music_generation_progress(
            &app,
            &job,
            "failed",
            100,
            "The selected ACE-Step checkpoint was not available in ComfyUI.",
        );
        return Ok(GenerateAceStepMusicResult {
            ok: false,
            title: "Selected ACE-Step checkpoint was not reported by ComfyUI".to_owned(),
            message: "Load ACE-Step models again and select a checkpoint recognized by the configured ComfyUI server.".to_owned(),
            job,
            outputs: Vec::new(),
            adapter_mode: "comfyui_workflow".to_owned(),
            technical_details: None,
        });
    }

    let filename_prefix = format!(
        "audio/LocalCreator_{}_{}",
        safe_component(&project.id),
        short_id(&job.id)
    );
    let workflow = build_comfy_ace_step_music_workflow(&ComfyAceStepMusicWorkflowInput {
        checkpoint,
        tags,
        lyrics,
        seed,
        bpm: 120,
        duration_seconds,
        language,
        steps,
        batch_size: candidate_count,
        filename_prefix,
    });
    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "running".to_owned(),
            progress: 15,
            comfy_prompt_id: None,
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Music generation job could not be marked running.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_music_generation_progress(
        &app,
        &job,
        "submitting",
        15,
        "Submitting the ACE-Step music workflow to ComfyUI.",
    );

    let submit = submit_comfy_prompt(
        &request.server_url,
        workflow,
        Some(format!("localcreator-{}", job.id)),
        30_000,
    )
    .await;
    if !submit.ok {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "COMFY_SUBMISSION_FAILED",
            &submit.title,
            &submit.message,
            submit.technical_details.clone(),
        )?;
        emit_music_generation_progress(
            &app,
            &job,
            "failed",
            100,
            "ComfyUI did not accept the ACE-Step music workflow.",
        );
        return Ok(GenerateAceStepMusicResult {
            ok: false,
            title: submit.title,
            message: submit.message,
            job,
            outputs: Vec::new(),
            adapter_mode: "comfyui_workflow".to_owned(),
            technical_details: submit.technical_details,
        });
    }
    let Some(prompt_id) = submit.prompt_id.clone() else {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "INVALID_WORKFLOW",
            "ComfyUI submission response was not recognized",
            "The /prompt response did not include prompt_id.",
            submit.technical_details.clone(),
        )?;
        return Ok(GenerateAceStepMusicResult {
            ok: false,
            title: "ComfyUI submission response was not recognized".to_owned(),
            message: "The /prompt response did not include prompt_id.".to_owned(),
            job,
            outputs: Vec::new(),
            adapter_mode: "comfyui_workflow".to_owned(),
            technical_details: submit.technical_details,
        });
    };
    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "running".to_owned(),
            progress: 25,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Music generation job could not record the ComfyUI prompt ID.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_music_generation_progress(
        &app,
        &job,
        "waiting_history",
        35,
        "Waiting for ComfyUI to report generated audio.",
    );

    let history =
        wait_for_comfy_history_outputs(&request.server_url, &prompt_id, 15 * 60 * 1000, 1500).await;
    if !history.ok {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "OUTPUT_MISSING",
            &history.title,
            &history.message,
            history.technical_details.clone(),
        )?;
        emit_music_generation_progress(
            &app,
            &job,
            "failed",
            100,
            "ComfyUI did not report a completed ACE-Step audio output.",
        );
        return Ok(GenerateAceStepMusicResult {
            ok: false,
            title: history.title,
            message: history.message,
            job,
            outputs: Vec::new(),
            adapter_mode: "comfyui_workflow".to_owned(),
            technical_details: history.technical_details,
        });
    }

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "finalizing".to_owned(),
            progress: 90,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Music generation job could not be marked finalizing.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_music_generation_progress(
        &app,
        &job,
        "copying_outputs",
        90,
        "Copying ComfyUI audio into the project.",
    );

    let mut outputs = Vec::new();
    for (index, output) in history
        .outputs
        .iter()
        .filter(|output| is_audio_output(output))
        .enumerate()
    {
        let bytes = match download_comfy_output(&request.server_url, output, 60_000).await {
            Ok(bytes) => bytes,
            Err(error) => {
                job = mark_job_failed(
                    &catalog,
                    &job.id,
                    "OUTPUT_DOWNLOAD_FAILED",
                    "ComfyUI music output could not be downloaded",
                    "ComfyUI reported audio, but /view did not return the file.",
                    Some(error),
                )?;
                return Ok(GenerateAceStepMusicResult {
                    ok: false,
                    title: "ComfyUI music output could not be downloaded".to_owned(),
                    message: "ComfyUI reported audio, but /view did not return the file."
                        .to_owned(),
                    job,
                    outputs,
                    adapter_mode: "comfyui_workflow".to_owned(),
                    technical_details: None,
                });
            }
        };
        let extension = music_extension_from_filename(&output.filename);
        let (absolute_path, relative_path) = reserve_project_music_path(
            Path::new(&project.directory_path),
            &job.id,
            index as u32,
            extension,
        );
        if let Some(parent) = absolute_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|error| CommandError {
                    code: "OUTPUT_DIR_CREATE_FAILED",
                    message: "Project output directory could not be created.".to_owned(),
                    details: Some(error.to_string()),
                })?;
        }
        tokio::fs::write(&absolute_path, &bytes)
            .await
            .map_err(|error| CommandError {
                code: "OUTPUT_WRITE_FAILED",
                message: "Generated music could not be written into the project.".to_owned(),
                details: Some(error.to_string()),
            })?;
        let artifact = register_output_artifact(
            &catalog,
            RegisterOutputArtifact {
                job_id: job.id.clone(),
                project_id: project.id.clone(),
                kind: "music".to_owned(),
                relative_path,
                sha256: Some(sha256_hex(&bytes)),
            },
        )
        .map_err(|error| CommandError {
            code: "OUTPUT_REGISTER_FAILED",
            message: "Generated music metadata could not be registered.".to_owned(),
            details: Some(error.to_string()),
        })?;
        outputs.push(GeneratedMusicOutput {
            artifact,
            absolute_path: absolute_path.to_string_lossy().to_string(),
            filename: output.filename.clone(),
            duration_seconds,
            sample_rate: 44_100,
        });
    }

    if outputs.is_empty() {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "OUTPUT_MISSING",
            "ComfyUI history did not include audio outputs",
            "The ACE-Step workflow completed, but LocalCreator did not find MP3 output entries.",
            Some(history.technical_details.unwrap_or_default()),
        )?;
        return Ok(GenerateAceStepMusicResult {
            ok: false,
            title: "ComfyUI history did not include audio outputs".to_owned(),
            message:
                "The ACE-Step workflow completed, but LocalCreator did not find MP3 output entries."
                    .to_owned(),
            job,
            outputs,
            adapter_mode: "comfyui_workflow".to_owned(),
            technical_details: None,
        });
    }

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "completed".to_owned(),
            progress: 100,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Music generation job could not be marked completed.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_music_generation_progress(
        &app,
        &job,
        "completed",
        100,
        "ComfyUI ACE-Step music generation completed and outputs were registered.",
    );

    Ok(GenerateAceStepMusicResult {
        ok: true,
        title: "Music generated".to_owned(),
        message: "ComfyUI ACE-Step generated music and LocalCreator copied it into the project."
            .to_owned(),
        job,
        outputs,
        adapter_mode: "comfyui_workflow".to_owned(),
        technical_details: Some(format!("ComfyUI prompt ID: {prompt_id}")),
    })
}

#[tauri::command]
async fn generate_ace_step_music<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: GenerateAceStepMusicRequest,
) -> CommandResult<GenerateAceStepMusicResult> {
    let style_prompt = request.style_prompt.trim().to_owned();
    if style_prompt.is_empty() {
        return Err(CommandError {
            code: "PROMPT_MISSING",
            message: "Enter a music style prompt before generating.".to_owned(),
            details: None,
        });
    }
    let output_format = request.output_format.trim().to_ascii_lowercase();
    if !matches!(output_format.as_str(), "wav" | "mp3") {
        return Err(CommandError {
            code: "OUTPUT_FORMAT_UNSUPPORTED",
            message: "ACE-Step music generation currently supports WAV or MP3 output.".to_owned(),
            details: Some(request.output_format),
        });
    }

    let catalog = catalog_path(&app)?;
    let project =
        get_catalog_project_by_id(&catalog, &request.project_id).map_err(|error| CommandError {
            code: "PROJECT_NOT_FOUND",
            message: "Selected project could not be found in the metadata catalog.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let duration_seconds = request.duration_seconds.clamp(10, 600);
    let candidate_count = request.candidate_count.clamp(1, 4);
    let language = normalize_choice(&request.language, &["ja", "en", "auto"], "auto");
    let quality_preset = normalize_choice(
        &request.quality_preset,
        &["draft", "balanced", "high"],
        "draft",
    );
    let lyrics = normalize_optional_text(&request.lyrics);
    let model = normalize_optional_text(&request.model);
    let seed = resolve_generation_seed(
        request.seed,
        &format!("music|{}|{}|{}", project.id, style_prompt, candidate_count),
    );
    let inference_steps = match quality_preset.as_str() {
        "high" => 32_u32,
        "balanced" => 16_u32,
        _ => 8_u32,
    };
    let thinking = quality_preset != "draft";
    let vocal_language = match language.as_str() {
        "ja" => "ja",
        "en" => "en",
        _ => "unknown",
    };

    let mut job = create_catalog_job(
        &catalog,
        CreateCatalogJob {
            project_id: project.id.clone(),
            job_type: "music".to_owned(),
            plugin_id: "ace-step-1-5".to_owned(),
            plugin_version: "0.1.0".to_owned(),
            capability: "text-to-music".to_owned(),
            original_prompt: style_prompt.clone(),
            accepted_prompt: style_prompt.clone(),
            seed: Some(seed),
            settings: serde_json::json!({
                "adapter_mode": "ace_step_api",
                "engine": "ace-step",
                "engine_connection_status": "connected",
                "server_url": request.server_url.clone(),
                "model": model.clone(),
                "style_prompt": style_prompt.clone(),
                "lyrics": lyrics.clone(),
                "instrumental": request.instrumental,
                "duration_seconds": duration_seconds,
                "language": language,
                "quality_preset": quality_preset,
                "candidate_count": candidate_count,
                "output_format": output_format.clone(),
                "requested_seed": request.seed,
                "inference_steps": inference_steps,
                "thinking": thinking
            }),
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_CREATE_FAILED",
        message: "Music generation job could not be created.".to_owned(),
        details: Some(error.to_string()),
    })?;

    emit_music_generation_progress(
        &app,
        &job,
        "running",
        15,
        "LocalCreator is submitting the music task to ACE-Step API.",
    );
    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "running".to_owned(),
            progress: 15,
            comfy_prompt_id: None,
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Music generation job could not be marked running.".to_owned(),
        details: Some(error.to_string()),
    })?;

    let lyrics_for_api = if request.instrumental && lyrics.is_none() {
        "[Instrumental]".to_owned()
    } else {
        lyrics.clone().unwrap_or_default()
    };
    let mut release_payload = serde_json::json!({
        "task_type": "text2music",
        "prompt": style_prompt.clone(),
        "lyrics": lyrics_for_api,
        "instrumental": request.instrumental,
        "vocal_language": vocal_language,
        "audio_duration": duration_seconds,
        "audio_format": output_format.clone(),
        "batch_size": candidate_count,
        "use_random_seed": false,
        "seed": seed,
        "inference_steps": inference_steps,
        "thinking": thinking
    });
    if let (Some(payload), Some(model)) = (release_payload.as_object_mut(), model.as_ref()) {
        payload.insert("model".to_owned(), serde_json::json!(model));
    }

    let submit = match submit_ace_step_music_task(
        &request.server_url,
        release_payload,
        ACE_STEP_API_TIMEOUT_MS,
    )
    .await
    {
        Ok(submit) => submit,
        Err(error) => {
            job = mark_job_failed(
                &catalog,
                &job.id,
                "ENGINE_UNAVAILABLE",
                "ACE-Step API is not reachable",
                "Start ACE-Step API with `uv run acestep-api`, confirm it is reachable, then generate again.",
                Some(error),
            )?;
            emit_music_generation_progress(
                &app,
                &job,
                "failed",
                100,
                "ACE-Step API could not accept the music task.",
            );
            return Ok(GenerateAceStepMusicResult {
                ok: false,
                title: "ACE-Step API is not reachable".to_owned(),
                message: "Start ACE-Step API with `uv run acestep-api`, confirm the Settings URL, then generate again.".to_owned(),
                job,
                outputs: Vec::new(),
                adapter_mode: "ace_step_api".to_owned(),
                technical_details: None,
            });
        }
    };

    emit_music_generation_progress(
        &app,
        &job,
        "submitted",
        25,
        "ACE-Step accepted the music task. Waiting for completion.",
    );
    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "running".to_owned(),
            progress: 25,
            comfy_prompt_id: Some(submit.task_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Music generation job could not record the ACE-Step task.".to_owned(),
        details: Some(error.to_string()),
    })?;

    let mut poll_result = None;
    for attempt in 0..ACE_STEP_MAX_POLL_ATTEMPTS {
        tokio::time::sleep(std::time::Duration::from_millis(ACE_STEP_POLL_INTERVAL_MS)).await;
        match query_ace_step_music_task(
            &request.server_url,
            &submit.task_id,
            ACE_STEP_API_TIMEOUT_MS,
        )
        .await
        {
            Ok(result) if result.status == 1 => {
                poll_result = Some(result);
                break;
            }
            Ok(result) if result.status == 2 => {
                let message = result.error.unwrap_or_else(|| {
                    "ACE-Step reported that music generation failed.".to_owned()
                });
                job = mark_job_failed(
                    &catalog,
                    &job.id,
                    "ENGINE_FAILED",
                    "ACE-Step generation failed",
                    &message,
                    None,
                )?;
                emit_music_generation_progress(
                    &app,
                    &job,
                    "failed",
                    100,
                    "ACE-Step reported a failed music task.",
                );
                return Ok(GenerateAceStepMusicResult {
                    ok: false,
                    title: "ACE-Step generation failed".to_owned(),
                    message,
                    job,
                    outputs: Vec::new(),
                    adapter_mode: "ace_step_api".to_owned(),
                    technical_details: None,
                });
            }
            Ok(_) => {
                let progress = 25 + i64::from((attempt + 1).min(60));
                emit_music_generation_progress(
                    &app,
                    &job,
                    "waiting_result",
                    progress.min(85),
                    "ACE-Step is still generating music.",
                );
            }
            Err(error) => {
                job = mark_job_failed(
                    &catalog,
                    &job.id,
                    "ENGINE_UNAVAILABLE",
                    "ACE-Step result could not be queried",
                    "LocalCreator could not read the ACE-Step task status.",
                    Some(error),
                )?;
                emit_music_generation_progress(
                    &app,
                    &job,
                    "failed",
                    100,
                    "ACE-Step task status could not be read.",
                );
                return Ok(GenerateAceStepMusicResult {
                    ok: false,
                    title: "ACE-Step result could not be queried".to_owned(),
                    message: "LocalCreator could not read the ACE-Step task status.".to_owned(),
                    job,
                    outputs: Vec::new(),
                    adapter_mode: "ace_step_api".to_owned(),
                    technical_details: None,
                });
            }
        }
    }

    let Some(poll_result) = poll_result else {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "TIMEOUT",
            "ACE-Step generation timed out",
            "Music generation did not finish within the first polling window.",
            Some(format!(
                "{} attempts at {} ms intervals",
                ACE_STEP_MAX_POLL_ATTEMPTS, ACE_STEP_POLL_INTERVAL_MS
            )),
        )?;
        return Ok(GenerateAceStepMusicResult {
            ok: false,
            title: "ACE-Step generation timed out".to_owned(),
            message: "Music generation did not finish within the first polling window.".to_owned(),
            job,
            outputs: Vec::new(),
            adapter_mode: "ace_step_api".to_owned(),
            technical_details: None,
        });
    };

    let audio_records = poll_result.result.unwrap_or_default();
    if audio_records.is_empty() {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "OUTPUT_MISSING",
            "ACE-Step output was missing",
            "ACE-Step completed the task but did not return audio files.",
            None,
        )?;
        return Ok(GenerateAceStepMusicResult {
            ok: false,
            title: "ACE-Step output was missing".to_owned(),
            message: "ACE-Step completed the task but did not return audio files.".to_owned(),
            job,
            outputs: Vec::new(),
            adapter_mode: "ace_step_api".to_owned(),
            technical_details: None,
        });
    }

    emit_music_generation_progress(
        &app,
        &job,
        "copying_outputs",
        90,
        "ACE-Step completed generation. Copying audio into the project.",
    );

    let mut outputs = Vec::new();
    for (candidate_index, audio) in audio_records.into_iter().enumerate() {
        let bytes = download_ace_step_audio(
            &request.server_url,
            &audio.file,
            ACE_STEP_AUDIO_DOWNLOAD_TIMEOUT_MS,
        )
        .await
        .map_err(|error| CommandError {
            code: "OUTPUT_DOWNLOAD_FAILED",
            message: "Generated music could not be downloaded from ACE-Step.".to_owned(),
            details: Some(error),
        })?;
        let sha256 = sha256_hex(&bytes);
        let source_filename = ace_step_audio_filename(&audio.file, &output_format);
        let extension = Path::new(&source_filename)
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or(&output_format);
        let (absolute_path, relative_path) = reserve_project_music_path(
            Path::new(&project.directory_path),
            &job.id,
            candidate_index as u32,
            extension,
        );
        if let Some(parent) = absolute_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|error| CommandError {
                    code: "OUTPUT_DIR_CREATE_FAILED",
                    message: "Project music output directory could not be created.".to_owned(),
                    details: Some(error.to_string()),
                })?;
        }
        tokio::fs::write(&absolute_path, bytes)
            .await
            .map_err(|error| CommandError {
                code: "OUTPUT_WRITE_FAILED",
                message: "Generated music could not be written into the project.".to_owned(),
                details: Some(error.to_string()),
            })?;
        let artifact = register_output_artifact(
            &catalog,
            RegisterOutputArtifact {
                job_id: job.id.clone(),
                project_id: project.id.clone(),
                kind: "music".to_owned(),
                relative_path,
                sha256: Some(sha256),
            },
        )
        .map_err(|error| CommandError {
            code: "OUTPUT_REGISTER_FAILED",
            message: "Generated music metadata could not be registered.".to_owned(),
            details: Some(error.to_string()),
        })?;
        let filename = absolute_path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or(source_filename.as_str())
            .to_owned();
        outputs.push(GeneratedMusicOutput {
            artifact,
            absolute_path: absolute_path.to_string_lossy().to_string(),
            filename,
            duration_seconds,
            sample_rate: 48_000,
        });
    }

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "completed".to_owned(),
            progress: 100,
            comfy_prompt_id: None,
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Music generation job could not be marked completed.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_music_generation_progress(
        &app,
        &job,
        "completed",
        100,
        "Music output was saved and registered.",
    );

    Ok(GenerateAceStepMusicResult {
        ok: true,
        title: "Music generated".to_owned(),
        message: "ACE-Step generated music and LocalCreator copied it into the project.".to_owned(),
        job,
        outputs,
        adapter_mode: "ace_step_api".to_owned(),
        technical_details: Some(format!("ACE-Step task ID: {}", submit.task_id)),
    })
}

#[tauri::command]
async fn generate_comfy_hunyuan3d_model<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: GenerateComfyHunyuan3dModelRequest,
) -> CommandResult<GenerateHunyuan3dModelResult> {
    if request.output_format.trim().to_ascii_lowercase() != "glb" {
        return Err(CommandError {
            code: "OUTPUT_FORMAT_UNSUPPORTED",
            message: "The Hunyuan3D ComfyUI workflow outputs GLB files only.".to_owned(),
            details: Some(request.output_format),
        });
    }

    let source_image_path = request.source_image_path.trim().to_owned();
    if source_image_path.is_empty() {
        return Err(CommandError {
            code: "SOURCE_IMAGE_MISSING",
            message: "Select a source image before generating a 3D model.".to_owned(),
            details: None,
        });
    }
    let source_image = PathBuf::from(&source_image_path);
    validate_source_image_path(&source_image)?;
    let source_bytes = tokio::fs::read(&source_image)
        .await
        .map_err(|error| CommandError {
            code: "SOURCE_IMAGE_UNREADABLE",
            message: "Selected source image could not be read.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if source_bytes.len() as u64 > SOURCE_IMAGE_MAX_BYTES {
        return Err(CommandError {
            code: "SOURCE_IMAGE_TOO_LARGE",
            message: "Selected source image is too large for Hunyuan3D input staging.".to_owned(),
            details: Some(format!(
                "{} bytes > {} bytes",
                source_bytes.len(),
                SOURCE_IMAGE_MAX_BYTES
            )),
        });
    }

    let source_image_sha256 = sha256_hex(&source_bytes);
    let catalog = catalog_path(&app)?;
    let project =
        get_catalog_project_by_id(&catalog, &request.project_id).map_err(|error| CommandError {
            code: "PROJECT_NOT_FOUND",
            message: "Selected project could not be found in the metadata catalog.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let checkpoint = request.checkpoint.trim().to_owned();
    let quality_preset = normalize_choice(
        &request.quality_preset,
        &["draft", "standard", "high"],
        "standard",
    );
    let simplification = normalize_choice(
        &request.simplification,
        &["none", "medium", "strong"],
        "medium",
    );
    let seed = resolve_generation_seed(
        request.seed,
        &format!(
            "comfy-hunyuan3d|{}|{}|{}",
            project.id, source_image_sha256, checkpoint
        ),
    );

    let mut job = create_catalog_job(
        &catalog,
        CreateCatalogJob {
            project_id: project.id.clone(),
            job_type: "3d".to_owned(),
            plugin_id: "hunyuan3d-2-1".to_owned(),
            plugin_version: "0.1.0".to_owned(),
            capability: "image-to-mesh".to_owned(),
            original_prompt: "Hunyuan3D 2.1 image-to-GLB".to_owned(),
            accepted_prompt: "Hunyuan3D 2.1 image-to-GLB".to_owned(),
            seed: Some(seed),
            settings: serde_json::json!({
                "adapter_mode": "comfyui_workflow",
                "engine": "comfyui",
                "server_url": request.server_url,
                "checkpoint": checkpoint.clone(),
                "source_image_path": source_image_path,
                "source_image_sha256": source_image_sha256,
                "quality_preset": quality_preset.clone(),
                "simplification": simplification.clone(),
                "output_format": "glb",
                "requested_seed": request.seed,
                "resolved_seed": seed
            }),
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_CREATE_FAILED",
        message: "3D generation job could not be created.".to_owned(),
        details: Some(error.to_string()),
    })?;

    emit_model_generation_progress(
        &app,
        &job,
        "validating",
        5,
        "Checking the Existing ComfyUI Hunyuan3D workflow requirements.",
    );
    let options = fetch_comfy_hunyuan3d_options(&request.server_url, 10_000).await;
    if !options.ok {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "COMFY_HUNYUAN3D_UNAVAILABLE",
            &options.title,
            &options.message,
            options.technical_details,
        )?;
        emit_model_generation_progress(
            &app,
            &job,
            "failed",
            100,
            "ComfyUI Hunyuan3D requirements were not available.",
        );
        return Ok(GenerateHunyuan3dModelResult {
            ok: false,
            title: options.title,
            message: options.message,
            job,
            outputs: Vec::new(),
            adapter_mode: "comfyui_workflow".to_owned(),
            technical_details: None,
        });
    }
    if checkpoint.is_empty() || !options.checkpoints.contains(&checkpoint) {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "HUNYUAN3D_CHECKPOINT_UNAVAILABLE",
            "Selected Hunyuan3D checkpoint was not reported by ComfyUI",
            "Load Hunyuan3D models again and select a checkpoint recognized by the configured ComfyUI server.",
            Some(checkpoint),
        )?;
        emit_model_generation_progress(
            &app,
            &job,
            "failed",
            100,
            "The selected Hunyuan3D checkpoint was not available in ComfyUI.",
        );
        return Ok(GenerateHunyuan3dModelResult {
            ok: false,
            title: "Selected Hunyuan3D checkpoint was not reported by ComfyUI".to_owned(),
            message: "Load Hunyuan3D models again and select a checkpoint recognized by the configured ComfyUI server.".to_owned(),
            job,
            outputs: Vec::new(),
            adapter_mode: "comfyui_workflow".to_owned(),
            technical_details: None,
        });
    }

    let staged_image = match stage_source_media_for_comfy_input(
        &app,
        &project.id,
        &job.id,
        &source_image_path,
        SourceMediaKind::Image,
    )
    .await
    {
        Ok(staged_image) => staged_image,
        Err(error) => {
            job = mark_job_failed(
                &catalog,
                &job.id,
                "SOURCE_STAGE_FAILED",
                "Source image could not be prepared for ComfyUI",
                &error.message,
                error.details,
            )?;
            emit_model_generation_progress(
                &app,
                &job,
                "failed",
                100,
                "The selected source image could not be staged for ComfyUI.",
            );
            return Ok(GenerateHunyuan3dModelResult {
                ok: false,
                title: "Source image could not be prepared for ComfyUI".to_owned(),
                message: "LocalCreator could not copy the selected image into ComfyUI input."
                    .to_owned(),
                job,
                outputs: Vec::new(),
                adapter_mode: "comfyui_workflow".to_owned(),
                technical_details: None,
            });
        }
    };

    let (resolution, steps, base_octree_resolution) = match quality_preset.as_str() {
        "draft" => (3072_u32, 20_u32, 192_u32),
        "high" => (4096_u32, 36_u32, 320_u32),
        _ => (4096_u32, 30_u32, 256_u32),
    };
    let (octree_resolution, mesh_threshold) = match simplification.as_str() {
        "none" => (base_octree_resolution, 0.55_f64),
        "strong" => (160_u32, 0.65_f64),
        _ => (
            base_octree_resolution.min(256).saturating_sub(32).max(160),
            0.60_f64,
        ),
    };
    let filename_prefix = format!(
        "3d/LocalCreator_{}_{}",
        safe_component(&project.id),
        short_id(&job.id)
    );
    let workflow = build_comfy_hunyuan3d_workflow(&ComfyHunyuan3dWorkflowInput {
        checkpoint,
        source_image: staged_image.input_filename,
        seed,
        resolution,
        steps,
        cfg: 5.0,
        octree_resolution,
        num_chunks: 8_000,
        mesh_algorithm: "surface net".to_owned(),
        mesh_threshold,
        filename_prefix,
    });

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "running".to_owned(),
            progress: 15,
            comfy_prompt_id: None,
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "3D generation job could not be marked running.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_model_generation_progress(
        &app,
        &job,
        "submitting",
        15,
        "Submitting the Hunyuan3D workflow to ComfyUI.",
    );
    let submit = submit_comfy_prompt(
        &request.server_url,
        workflow,
        Some(format!("localcreator-{}", job.id)),
        30_000,
    )
    .await;
    if !submit.ok {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "COMFY_SUBMISSION_FAILED",
            &submit.title,
            &submit.message,
            submit.technical_details.clone(),
        )?;
        emit_model_generation_progress(
            &app,
            &job,
            "failed",
            100,
            "ComfyUI did not accept the Hunyuan3D workflow.",
        );
        return Ok(GenerateHunyuan3dModelResult {
            ok: false,
            title: submit.title,
            message: submit.message,
            job,
            outputs: Vec::new(),
            adapter_mode: "comfyui_workflow".to_owned(),
            technical_details: submit.technical_details,
        });
    }
    let Some(prompt_id) = submit.prompt_id.clone() else {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "INVALID_WORKFLOW",
            "ComfyUI submission response was not recognized",
            "The /prompt response did not include prompt_id.",
            submit.technical_details.clone(),
        )?;
        return Ok(GenerateHunyuan3dModelResult {
            ok: false,
            title: "ComfyUI submission response was not recognized".to_owned(),
            message: "The /prompt response did not include prompt_id.".to_owned(),
            job,
            outputs: Vec::new(),
            adapter_mode: "comfyui_workflow".to_owned(),
            technical_details: submit.technical_details,
        });
    };
    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "running".to_owned(),
            progress: 30,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "3D generation job could not record the ComfyUI prompt ID.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_model_generation_progress(
        &app,
        &job,
        "waiting_history",
        35,
        "Waiting for ComfyUI to report a generated GLB model.",
    );

    let history =
        wait_for_comfy_history_outputs(&request.server_url, &prompt_id, 15 * 60 * 1000, 1500).await;
    if !history.ok {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "OUTPUT_MISSING",
            &history.title,
            &history.message,
            history.technical_details.clone(),
        )?;
        emit_model_generation_progress(
            &app,
            &job,
            "failed",
            100,
            "ComfyUI did not report a completed Hunyuan3D GLB output.",
        );
        return Ok(GenerateHunyuan3dModelResult {
            ok: false,
            title: history.title,
            message: history.message,
            job,
            outputs: Vec::new(),
            adapter_mode: "comfyui_workflow".to_owned(),
            technical_details: history.technical_details,
        });
    }

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "finalizing".to_owned(),
            progress: 90,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "3D generation job could not be marked finalizing.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_model_generation_progress(
        &app,
        &job,
        "copying_outputs",
        90,
        "Copying the ComfyUI GLB model into the project.",
    );

    let mut outputs = Vec::new();
    for output in history
        .outputs
        .iter()
        .filter(|output| is_model3d_output(output))
    {
        let bytes = match download_comfy_output(&request.server_url, output, 120_000).await {
            Ok(bytes) => bytes,
            Err(error) => {
                job = mark_job_failed(
                    &catalog,
                    &job.id,
                    "OUTPUT_DOWNLOAD_FAILED",
                    "ComfyUI 3D output could not be downloaded",
                    "ComfyUI reported a GLB model, but /view did not return the file.",
                    Some(error),
                )?;
                return Ok(GenerateHunyuan3dModelResult {
                    ok: false,
                    title: "ComfyUI 3D output could not be downloaded".to_owned(),
                    message: "ComfyUI reported a GLB model, but /view did not return the file."
                        .to_owned(),
                    job,
                    outputs,
                    adapter_mode: "comfyui_workflow".to_owned(),
                    technical_details: None,
                });
            }
        };
        let triangle_count = match glb_triangle_count(&bytes) {
            Ok(triangle_count) => triangle_count,
            Err(error) => {
                job = mark_job_failed(
                    &catalog,
                    &job.id,
                    "INVALID_GLB_OUTPUT",
                    "ComfyUI returned an invalid GLB model",
                    "The generated 3D file could not be validated as a GLB model.",
                    Some(error),
                )?;
                return Ok(GenerateHunyuan3dModelResult {
                    ok: false,
                    title: "ComfyUI returned an invalid GLB model".to_owned(),
                    message: "The generated 3D file could not be validated as a GLB model."
                        .to_owned(),
                    job,
                    outputs,
                    adapter_mode: "comfyui_workflow".to_owned(),
                    technical_details: None,
                });
            }
        };
        let (absolute_path, relative_path) =
            reserve_project_model3d_path(Path::new(&project.directory_path), &job.id, "glb");
        if let Some(parent) = absolute_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|error| CommandError {
                    code: "OUTPUT_DIR_CREATE_FAILED",
                    message: "Project 3D output directory could not be created.".to_owned(),
                    details: Some(error.to_string()),
                })?;
        }
        tokio::fs::write(&absolute_path, &bytes)
            .await
            .map_err(|error| CommandError {
                code: "OUTPUT_WRITE_FAILED",
                message: "Generated 3D model could not be written into the project.".to_owned(),
                details: Some(error.to_string()),
            })?;
        let artifact = register_output_artifact(
            &catalog,
            RegisterOutputArtifact {
                job_id: job.id.clone(),
                project_id: project.id.clone(),
                kind: "3d".to_owned(),
                relative_path,
                sha256: Some(sha256_hex(&bytes)),
            },
        )
        .map_err(|error| CommandError {
            code: "OUTPUT_REGISTER_FAILED",
            message: "Generated 3D model metadata could not be registered.".to_owned(),
            details: Some(error.to_string()),
        })?;
        let filename = absolute_path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("model.glb")
            .to_owned();
        outputs.push(GeneratedModel3dOutput {
            artifact,
            absolute_path: absolute_path.to_string_lossy().to_string(),
            filename,
            triangle_count,
            source_image_sha256: Some(source_image_sha256.clone()),
        });
    }

    if outputs.is_empty() {
        job = mark_job_failed(
            &catalog,
            &job.id,
            "OUTPUT_MISSING",
            "ComfyUI history did not include GLB outputs",
            "The Hunyuan3D workflow completed, but LocalCreator did not find a GLB output entry.",
            Some(history.technical_details.unwrap_or_default()),
        )?;
        return Ok(GenerateHunyuan3dModelResult {
            ok: false,
            title: "ComfyUI history did not include GLB outputs".to_owned(),
            message: "The Hunyuan3D workflow completed, but LocalCreator did not find a GLB output entry."
                .to_owned(),
            job,
            outputs,
            adapter_mode: "comfyui_workflow".to_owned(),
            technical_details: None,
        });
    }

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "completed".to_owned(),
            progress: 100,
            comfy_prompt_id: Some(prompt_id.clone()),
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "3D generation job could not be marked completed.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_model_generation_progress(
        &app,
        &job,
        "completed",
        100,
        "Hunyuan3D generation completed and the GLB model was registered.",
    );

    Ok(GenerateHunyuan3dModelResult {
        ok: true,
        title: "3D model generated".to_owned(),
        message:
            "ComfyUI Hunyuan3D generated a GLB model and LocalCreator copied it into the project."
                .to_owned(),
        job,
        outputs,
        adapter_mode: "comfyui_workflow".to_owned(),
        technical_details: Some(format!("ComfyUI prompt ID: {prompt_id}")),
    })
}

#[tauri::command]
async fn generate_hunyuan3d_model<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: GenerateHunyuan3dModelRequest,
) -> CommandResult<GenerateHunyuan3dModelResult> {
    if request.output_format != "glb" {
        return Err(CommandError {
            code: "OUTPUT_FORMAT_UNSUPPORTED",
            message: "The 3D smoke adapter currently writes GLB output only.".to_owned(),
            details: Some(request.output_format),
        });
    }
    let source_image_path = request.source_image_path.trim();
    if source_image_path.is_empty() {
        return Err(CommandError {
            code: "SOURCE_IMAGE_MISSING",
            message: "Select a source image before generating a 3D model.".to_owned(),
            details: None,
        });
    }
    let source_image = PathBuf::from(source_image_path);
    validate_source_image_path(&source_image)?;
    let source_bytes = tokio::fs::read(&source_image)
        .await
        .map_err(|error| CommandError {
            code: "SOURCE_IMAGE_UNREADABLE",
            message: "Selected source image could not be read.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if source_bytes.len() as u64 > SOURCE_IMAGE_MAX_BYTES {
        return Err(CommandError {
            code: "SOURCE_IMAGE_TOO_LARGE",
            message: "Selected source image is too large for 3D generation staging.".to_owned(),
            details: Some(format!(
                "{} bytes > {} bytes",
                source_bytes.len(),
                SOURCE_IMAGE_MAX_BYTES
            )),
        });
    }
    let source_image_sha256 = sha256_hex(&source_bytes);
    let catalog = catalog_path(&app)?;
    let project =
        get_catalog_project_by_id(&catalog, &request.project_id).map_err(|error| CommandError {
            code: "PROJECT_NOT_FOUND",
            message: "Selected project could not be found in the metadata catalog.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let quality_preset = normalize_choice(
        &request.quality_preset,
        &["draft", "standard", "high"],
        "draft",
    );
    let simplification = normalize_choice(
        &request.simplification,
        &["none", "medium", "strong"],
        "medium",
    );
    let prompt = normalize_optional_text(&request.prompt);
    let seed = resolve_generation_seed(
        request.seed,
        &format!(
            "3d|{}|{}|{}",
            project.id, source_image_sha256, source_image_path
        ),
    );

    let mut job = create_catalog_job(
        &catalog,
        CreateCatalogJob {
            project_id: project.id.clone(),
            job_type: "3d".to_owned(),
            plugin_id: "hunyuan3d-2-1".to_owned(),
            plugin_version: "0.1.0".to_owned(),
            capability: "image-to-mesh".to_owned(),
            original_prompt: prompt
                .clone()
                .unwrap_or_else(|| "Image to GLB geometry".to_owned()),
            accepted_prompt: prompt
                .clone()
                .unwrap_or_else(|| "Image to GLB geometry".to_owned()),
            seed: Some(seed),
            settings: serde_json::json!({
                "adapter_mode": "local_smoke",
                "engine": "hunyuan3d",
                "engine_connection_status": "not_connected",
                "source_image_path": source_image_path,
                "source_image_sha256": source_image_sha256,
                "prompt": prompt,
                "remove_background": request.remove_background,
                "quality_preset": quality_preset.clone(),
                "simplification": simplification.clone(),
                "output_format": "glb",
                "requested_seed": request.seed
            }),
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_CREATE_FAILED",
        message: "3D generation job could not be created.".to_owned(),
        details: Some(error.to_string()),
    })?;

    emit_model_generation_progress(
        &app,
        &job,
        "running",
        15,
        "3D smoke adapter is creating a project-local GLB preview.",
    );
    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "running".to_owned(),
            progress: 15,
            comfy_prompt_id: None,
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "3D generation job could not be marked running.".to_owned(),
        details: Some(error.to_string()),
    })?;

    let (bytes, triangle_count) = build_smoke_glb(
        seed,
        request.remove_background,
        &quality_preset,
        &simplification,
    );
    let sha256 = sha256_hex(&bytes);
    let (absolute_path, relative_path) =
        reserve_project_model3d_path(Path::new(&project.directory_path), &job.id, "glb");
    if let Some(parent) = absolute_path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|error| CommandError {
                code: "OUTPUT_DIR_CREATE_FAILED",
                message: "Project 3D output directory could not be created.".to_owned(),
                details: Some(error.to_string()),
            })?;
    }
    tokio::fs::write(&absolute_path, bytes)
        .await
        .map_err(|error| CommandError {
            code: "OUTPUT_WRITE_FAILED",
            message: "Generated 3D model could not be written into the project.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let artifact = register_output_artifact(
        &catalog,
        RegisterOutputArtifact {
            job_id: job.id.clone(),
            project_id: project.id.clone(),
            kind: "3d".to_owned(),
            relative_path,
            sha256: Some(sha256),
        },
    )
    .map_err(|error| CommandError {
        code: "OUTPUT_REGISTER_FAILED",
        message: "Generated 3D model metadata could not be registered.".to_owned(),
        details: Some(error.to_string()),
    })?;
    let filename = absolute_path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("model.glb")
        .to_owned();
    let outputs = vec![GeneratedModel3dOutput {
        artifact,
        absolute_path: absolute_path.to_string_lossy().to_string(),
        filename,
        triangle_count,
        source_image_sha256: Some(source_image_sha256),
    }];

    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id.clone(),
            status: "completed".to_owned(),
            progress: 100,
            comfy_prompt_id: None,
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "3D generation job could not be marked completed.".to_owned(),
        details: Some(error.to_string()),
    })?;
    emit_model_generation_progress(
        &app,
        &job,
        "completed",
        100,
        "GLB output was saved and registered.",
    );

    Ok(GenerateHunyuan3dModelResult {
        ok: true,
        title: "3D model generated".to_owned(),
        message: "LocalCreator created a project-local GLB smoke output.".to_owned(),
        job,
        outputs,
        adapter_mode: "local_smoke".to_owned(),
        technical_details: Some(
            "Hunyuan3D process inference is not connected in this slice; this validates the UI, catalog, and GLB preview path."
                .to_owned(),
        ),
    })
}

#[tauri::command]
async fn submit_comfy_workflow<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: SubmitComfyWorkflowRequest,
) -> CommandResult<ComfyPromptSubmitResult> {
    let result = submit_comfy_prompt(
        &request.server_url,
        request.workflow,
        request.client_id,
        30_000,
    )
    .await;

    if let (true, Some(job_id), Some(prompt_id)) = (
        result.ok,
        request.job_id.as_deref(),
        result.prompt_id.as_deref(),
    ) {
        let _ = update_catalog_job_status(
            &catalog_path(&app)?,
            UpdateCatalogJobStatus {
                job_id: job_id.to_owned(),
                status: "running".to_owned(),
                progress: 5,
                comfy_prompt_id: Some(prompt_id.to_owned()),
                error: None,
            },
        );
    }

    Ok(result)
}

#[tauri::command]
async fn collect_comfy_history<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: CollectComfyHistoryRequest,
) -> CommandResult<ComfyHistoryResult> {
    let result = fetch_comfy_history(&request.server_url, &request.prompt_id, 30_000).await;
    if result.ok {
        if let Some(job_id) = request.job_id.as_deref() {
            let catalog = catalog_path(&app)?;
            if let Ok(job) = get_catalog_job_by_id(&catalog, job_id) {
                for output in &result.outputs {
                    let relative_path = comfy_output_relative_path(output);
                    let _ = register_output_artifact(
                        &catalog,
                        RegisterOutputArtifact {
                            job_id: job.id.clone(),
                            project_id: job.project_id.clone(),
                            kind: comfy_output_kind(&output.kind),
                            relative_path,
                            sha256: None,
                        },
                    );
                }
                let _ = update_catalog_job_status(
                    &catalog,
                    UpdateCatalogJobStatus {
                        job_id: job.id,
                        status: "completed".to_owned(),
                        progress: 100,
                        comfy_prompt_id: Some(request.prompt_id),
                        error: None,
                    },
                );
            }
        }
    }

    Ok(result)
}

#[tauri::command]
async fn interrupt_comfyui<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: InterruptComfyRequest,
) -> CommandResult<ComfyInterruptResult> {
    let result = interrupt_comfy(&request.server_url, 10_000).await;
    if result.ok {
        if let Some(job_id) = request.job_id {
            let _ = update_catalog_job_status(
                &catalog_path(&app)?,
                UpdateCatalogJobStatus {
                    job_id,
                    status: "cancelled".to_owned(),
                    progress: 0,
                    comfy_prompt_id: None,
                    error: None,
                },
            );
        }
    }

    Ok(result)
}

#[tauri::command]
async fn create_project<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: CreateProjectRequest,
) -> CommandResult<ProjectSummary> {
    let root = projects_root(&app)?;
    let project = create_project_in_root(&root, request)
        .await
        .map_err(|error| CommandError {
            code: "PROJECT_CREATE_FAILED",
            message: "Project could not be created. Check the project name and local permissions."
                .to_owned(),
            details: Some(error.to_string()),
        })?;
    let catalog_path = catalog_path(&app)?;
    upsert_project(&catalog_path, &project).map_err(|error| CommandError {
        code: "CATALOG_PROJECT_SYNC_FAILED",
        message: "Project was created, but metadata could not be synced.".to_owned(),
        details: Some(error.to_string()),
    })?;

    Ok(project)
}

#[tauri::command]
async fn list_projects<R: Runtime>(app: tauri::AppHandle<R>) -> CommandResult<Vec<ProjectSummary>> {
    let root = projects_root(&app)?;
    let mut projects = list_projects_in_root(&root)
        .await
        .map_err(|error| CommandError {
            code: "PROJECT_LIST_FAILED",
            message: "Projects could not be loaded from the app data directory.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let catalog_path = catalog_path(&app)?;
    for project in &projects {
        let _ = upsert_project(&catalog_path, project);
    }

    let active_ids = list_catalog_projects(&catalog_path, false)
        .map_err(|error| CommandError {
            code: "CATALOG_PROJECT_LIST_FAILED",
            message: "Active project metadata could not be loaded.".to_owned(),
            details: Some(error.to_string()),
        })?
        .into_iter()
        .map(|project| project.id)
        .collect::<std::collections::HashSet<_>>();
    projects.retain(|project| active_ids.contains(&project.manifest.id));

    Ok(projects)
}

#[tauri::command]
async fn rename_project<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: RenameProjectRequest,
) -> CommandResult<ProjectSummary> {
    let project_directory = trusted_project_directory(&app, &request.project_id).await?;
    let name = request.name;
    let project = tauri::async_runtime::spawn_blocking(move || {
        rename_project_manifest(&project_directory, &name)
    })
    .await
    .map_err(|error| CommandError {
        code: "PROJECT_RENAME_FAILED",
        message: "Project rename could not be completed.".to_owned(),
        details: Some(error.to_string()),
    })?
    .map_err(|error| CommandError {
        code: "PROJECT_RENAME_FAILED",
        message: "Project rename could not be completed. Check the new name and project files."
            .to_owned(),
        details: Some(error.to_string()),
    })?;
    upsert_project(&catalog_path(&app)?, &project).map_err(|error| CommandError {
        code: "CATALOG_PROJECT_SYNC_FAILED",
        message: "The project was renamed, but its catalog metadata could not be synced."
            .to_owned(),
        details: Some(error.to_string()),
    })?;
    Ok(project)
}

#[tauri::command]
async fn duplicate_project<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: DuplicateProjectRequest,
) -> CommandResult<ProjectImportResult> {
    let source_directory = trusted_project_directory(&app, &request.project_id).await?;
    let root = projects_root(&app)?;
    let name = request.name;
    let project = tauri::async_runtime::spawn_blocking(move || {
        duplicate_project_in_root(&source_directory, &root, &name)
    })
    .await
    .map_err(|error| CommandError {
        code: "PROJECT_DUPLICATE_FAILED",
        message: "Project duplication could not be completed.".to_owned(),
        details: Some(error.to_string()),
    })?
    .map_err(|error| CommandError {
        code: "PROJECT_DUPLICATE_FAILED",
        message: "Project contents could not be duplicated safely.".to_owned(),
        details: Some(error.to_string()),
    })?;
    upsert_project(&catalog_path(&app)?, &project).map_err(|error| CommandError {
        code: "CATALOG_PROJECT_SYNC_FAILED",
        message: "The project copy was created, but its catalog metadata could not be synced."
            .to_owned(),
        details: Some(error.to_string()),
    })?;
    let imported_output_count = register_copied_project_outputs(&app, &project).await?;
    Ok(ProjectImportResult {
        ok: true,
        project,
        imported_output_count,
    })
}

#[tauri::command]
async fn set_project_archived<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: SetProjectArchivedRequest,
) -> CommandResult<CatalogProject> {
    let _ = trusted_project_directory(&app, &request.project_id).await?;
    set_catalog_project_archived(&catalog_path(&app)?, &request.project_id, request.archived)
        .map_err(|error| CommandError {
            code: "PROJECT_ARCHIVE_FAILED",
            message: "Project archive state could not be updated.".to_owned(),
            details: Some(error.to_string()),
        })
}

#[tauri::command]
async fn export_project<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: ExportProjectRequest,
) -> CommandResult<ProjectExportCommandResult> {
    let project_directory = trusted_project_directory(&app, &request.project_id).await?;
    let destination_parent = canonical_existing_directory(
        &request.destination_parent_path,
        "PROJECT_EXPORT_DESTINATION_INVALID",
        "Select an existing folder for the project export.",
    )
    .await?;
    let canonical_projects_root = tokio::fs::canonicalize(projects_root(&app)?)
        .await
        .map_err(|error| CommandError {
            code: "PROJECT_ROOT_UNAVAILABLE",
            message: "The LocalCreator project root could not be resolved.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if destination_parent.starts_with(&canonical_projects_root) {
        return Err(CommandError {
            code: "PROJECT_EXPORT_DESTINATION_INVALID",
            message: "Export projects outside the LocalCreator app-data project folder.".to_owned(),
            details: Some(destination_parent.to_string_lossy().to_string()),
        });
    }
    let export = tauri::async_runtime::spawn_blocking(move || {
        export_project_to_parent(&project_directory, &destination_parent)
    })
    .await
    .map_err(|error| CommandError {
        code: "PROJECT_EXPORT_FAILED",
        message: "Project export could not be completed.".to_owned(),
        details: Some(error.to_string()),
    })?
    .map_err(|error| CommandError {
        code: "PROJECT_EXPORT_FAILED",
        message: "Project export could not be completed without overwriting existing data."
            .to_owned(),
        details: Some(error.to_string()),
    })?;
    Ok(ProjectExportCommandResult {
        ok: true,
        project_id: export.project_id,
        export_path: export.export_path,
        file_count: export.file_count,
        total_bytes: export.total_bytes,
    })
}

#[tauri::command]
async fn import_project<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: ImportProjectRequest,
) -> CommandResult<ProjectImportResult> {
    let source_directory = canonical_existing_directory(
        &request.source_directory_path,
        "PROJECT_IMPORT_SOURCE_INVALID",
        "Select a valid LocalCreator project export folder.",
    )
    .await?;
    let root = projects_root(&app)?;
    tokio::fs::create_dir_all(&root)
        .await
        .map_err(|error| CommandError {
            code: "PROJECT_ROOT_UNAVAILABLE",
            message: "The LocalCreator project root could not be prepared.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let canonical_root = tokio::fs::canonicalize(&root)
        .await
        .map_err(|error| CommandError {
            code: "PROJECT_ROOT_UNAVAILABLE",
            message: "The LocalCreator project root could not be resolved.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if source_directory.starts_with(&canonical_root) {
        return Err(CommandError {
            code: "PROJECT_IMPORT_SOURCE_INVALID",
            message: "Use Duplicate for an existing LocalCreator project. Import expects an external export folder."
                .to_owned(),
            details: Some(source_directory.to_string_lossy().to_string()),
        });
    }
    let project = tauri::async_runtime::spawn_blocking(move || {
        import_project_from_bundle(&source_directory, &root)
    })
    .await
    .map_err(|error| CommandError {
        code: "PROJECT_IMPORT_FAILED",
        message: "Project import could not be completed.".to_owned(),
        details: Some(error.to_string()),
    })?
    .map_err(|error| CommandError {
        code: "PROJECT_IMPORT_FAILED",
        message: "The project export is invalid, unsafe, or has a checksum mismatch.".to_owned(),
        details: Some(error.to_string()),
    })?;
    upsert_project(&catalog_path(&app)?, &project).map_err(|error| CommandError {
        code: "CATALOG_PROJECT_SYNC_FAILED",
        message: "The project was imported, but its catalog metadata could not be synced."
            .to_owned(),
        details: Some(error.to_string()),
    })?;
    let imported_output_count = register_copied_project_outputs(&app, &project).await?;
    Ok(ProjectImportResult {
        ok: true,
        project,
        imported_output_count,
    })
}

#[tauri::command]
async fn import_project_assets<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: ImportProjectAssetsRequest,
) -> CommandResult<ImportProjectAssetsResult> {
    if request.source_paths.is_empty() {
        return Ok(ImportProjectAssetsResult {
            ok: true,
            project_id: request.project_id,
            assets: Vec::new(),
        });
    }
    let project_directory = trusted_project_directory(&app, &request.project_id).await?;
    let mut source_paths = Vec::new();
    for source in request.source_paths {
        let path = PathBuf::from(source.trim());
        if !path.is_absolute() {
            return Err(CommandError {
                code: "PROJECT_ASSET_SOURCE_INVALID",
                message: "Select source assets using the native file picker.".to_owned(),
                details: Some(source),
            });
        }
        source_paths.push(path);
    }
    let imported = tauri::async_runtime::spawn_blocking(move || {
        import_assets_into_project(&project_directory, &source_paths)
    })
    .await
    .map_err(|error| CommandError {
        code: "PROJECT_ASSET_IMPORT_FAILED",
        message: "Project assets could not be imported.".to_owned(),
        details: Some(error.to_string()),
    })?
    .map_err(|error| CommandError {
        code: "PROJECT_ASSET_IMPORT_FAILED",
        message: "One or more selected files are unsupported or could not be copied safely."
            .to_owned(),
        details: Some(error.to_string()),
    })?;
    let inputs = imported
        .into_iter()
        .map(|asset| RegisterSourceAsset {
            project_id: request.project_id.clone(),
            kind: asset.kind,
            original_name: asset.original_name,
            relative_path: asset.relative_path,
            sha256: asset.sha256,
            bytes: i64::try_from(asset.bytes).unwrap_or(i64::MAX),
        })
        .collect();
    let assets =
        register_source_assets(&catalog_path(&app)?, inputs).map_err(|error| CommandError {
            code: "PROJECT_ASSET_CATALOG_FAILED",
            message: "Assets were copied, but their catalog metadata could not be saved."
                .to_owned(),
            details: Some(error.to_string()),
        })?;
    Ok(ImportProjectAssetsResult {
        ok: true,
        project_id: request.project_id,
        assets,
    })
}

#[tauri::command]
async fn list_project_assets<R: Runtime>(
    app: tauri::AppHandle<R>,
    project_id: String,
) -> CommandResult<Vec<CatalogSourceAsset>> {
    let _ = trusted_project_directory(&app, &project_id).await?;
    list_source_assets(&catalog_path(&app)?, &project_id).map_err(|error| CommandError {
        code: "PROJECT_ASSET_LIST_FAILED",
        message: "Project assets could not be loaded.".to_owned(),
        details: Some(error.to_string()),
    })
}

async fn trusted_project_directory<R: Runtime>(
    app: &tauri::AppHandle<R>,
    project_id: &str,
) -> CommandResult<PathBuf> {
    let project_id = project_id.trim();
    if project_id.is_empty() {
        return Err(CommandError {
            code: "PROJECT_ID_INVALID",
            message: "Select a LocalCreator project first.".to_owned(),
            details: None,
        });
    }
    let project = get_catalog_project_by_id(&catalog_path(app)?, project_id).map_err(|error| {
        CommandError {
            code: "PROJECT_NOT_FOUND",
            message: "The selected project could not be found in the LocalCreator catalog."
                .to_owned(),
            details: Some(error.to_string()),
        }
    })?;
    let root = projects_root(app)?;
    tokio::fs::create_dir_all(&root)
        .await
        .map_err(|error| CommandError {
            code: "PROJECT_ROOT_UNAVAILABLE",
            message: "The LocalCreator project root could not be prepared.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let canonical_root = tokio::fs::canonicalize(&root)
        .await
        .map_err(|error| CommandError {
            code: "PROJECT_ROOT_UNAVAILABLE",
            message: "The LocalCreator project root could not be resolved.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let project_path = PathBuf::from(&project.directory_path);
    let project_metadata = tokio::fs::symlink_metadata(&project_path)
        .await
        .map_err(|error| CommandError {
            code: "PROJECT_DIRECTORY_UNAVAILABLE",
            message: "The selected project folder could not be inspected.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if is_link_like(&project_metadata) || !project_metadata.is_dir() {
        return Err(CommandError {
            code: "PROJECT_DIRECTORY_INVALID",
            message: "The selected project folder is not a supported regular directory.".to_owned(),
            details: Some(project_path.to_string_lossy().to_string()),
        });
    }
    let canonical_project = tokio::fs::canonicalize(&project_path)
        .await
        .map_err(|error| CommandError {
            code: "PROJECT_DIRECTORY_UNAVAILABLE",
            message: "The selected project folder is missing or unavailable.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if !canonical_project.starts_with(&canonical_root) || canonical_project == canonical_root {
        return Err(CommandError {
            code: "PROJECT_DIRECTORY_OUTSIDE_APP_ROOT",
            message: "The selected project is outside LocalCreator-owned storage.".to_owned(),
            details: Some(canonical_project.to_string_lossy().to_string()),
        });
    }
    Ok(canonical_project)
}

async fn canonical_existing_directory(
    raw_path: &str,
    code: &'static str,
    message: &'static str,
) -> CommandResult<PathBuf> {
    let path = PathBuf::from(raw_path.trim());
    if !path.is_absolute() {
        return Err(CommandError {
            code,
            message: message.to_owned(),
            details: Some(raw_path.to_owned()),
        });
    }
    let metadata = tokio::fs::symlink_metadata(&path)
        .await
        .map_err(|error| CommandError {
            code,
            message: message.to_owned(),
            details: Some(error.to_string()),
        })?;
    if is_link_like(&metadata) || !metadata.is_dir() {
        return Err(CommandError {
            code,
            message: message.to_owned(),
            details: Some(path.to_string_lossy().to_string()),
        });
    }
    tokio::fs::canonicalize(path)
        .await
        .map_err(|error| CommandError {
            code,
            message: message.to_owned(),
            details: Some(error.to_string()),
        })
}

fn is_link_like(metadata: &std::fs::Metadata) -> bool {
    if metadata.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        return metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0;
    }
    #[cfg(not(windows))]
    false
}

async fn register_copied_project_outputs<R: Runtime>(
    app: &tauri::AppHandle<R>,
    project: &ProjectSummary,
) -> CommandResult<usize> {
    let directory = PathBuf::from(&project.directory_path);
    let (outputs, assets) = tauri::async_runtime::spawn_blocking(move || {
        Ok::<_, localcreator_orchestrator::projects::ProjectError>((
            discover_project_outputs(&directory)?,
            discover_project_assets(&directory)?,
        ))
    })
    .await
    .map_err(|error| CommandError {
        code: "PROJECT_IMPORT_SCAN_FAILED",
        message: "Imported project files could not be cataloged.".to_owned(),
        details: Some(error.to_string()),
    })?
    .map_err(|error| CommandError {
        code: "PROJECT_IMPORT_SCAN_FAILED",
        message: "Imported project files could not be validated.".to_owned(),
        details: Some(error.to_string()),
    })?;
    let catalog = catalog_path(app)?;
    if !assets.is_empty() {
        register_source_assets(
            &catalog,
            assets
                .into_iter()
                .map(|asset| RegisterSourceAsset {
                    project_id: project.manifest.id.clone(),
                    kind: asset.kind,
                    original_name: asset.original_name,
                    relative_path: asset.relative_path,
                    sha256: asset.sha256,
                    bytes: i64::try_from(asset.bytes).unwrap_or(i64::MAX),
                })
                .collect(),
        )
        .map_err(|error| CommandError {
            code: "PROJECT_IMPORT_CATALOG_FAILED",
            message: "Imported source asset metadata could not be registered.".to_owned(),
            details: Some(error.to_string()),
        })?;
    }
    if outputs.is_empty() {
        return Ok(0);
    }
    let mut job = create_catalog_job(
        &catalog,
        CreateCatalogJob {
            project_id: project.manifest.id.clone(),
            job_type: "utility".to_owned(),
            plugin_id: "project-import".to_owned(),
            plugin_version: "0.1.0".to_owned(),
            capability: "imported-output".to_owned(),
            original_prompt: String::new(),
            accepted_prompt: String::new(),
            seed: None,
            settings: serde_json::json!({
                "source": "project-import",
                "output_count": outputs.len()
            }),
        },
    )
    .map_err(|error| CommandError {
        code: "PROJECT_IMPORT_CATALOG_FAILED",
        message: "An imported-output catalog job could not be created.".to_owned(),
        details: Some(error.to_string()),
    })?;
    job = update_catalog_job_status(
        &catalog,
        UpdateCatalogJobStatus {
            job_id: job.id,
            status: "completed".to_owned(),
            progress: 100,
            comfy_prompt_id: None,
            error: None,
        },
    )
    .map_err(|error| CommandError {
        code: "PROJECT_IMPORT_CATALOG_FAILED",
        message: "The imported-output catalog job could not be completed.".to_owned(),
        details: Some(error.to_string()),
    })?;
    let output_count = outputs.len();
    for output in outputs {
        register_output_artifact(
            &catalog,
            RegisterOutputArtifact {
                job_id: job.id.clone(),
                project_id: project.manifest.id.clone(),
                kind: output.kind,
                relative_path: output.relative_path,
                sha256: Some(output.sha256),
            },
        )
        .map_err(|error| CommandError {
            code: "PROJECT_IMPORT_CATALOG_FAILED",
            message: "An imported output could not be registered in Gallery.".to_owned(),
            details: Some(error.to_string()),
        })?;
    }
    Ok(output_count)
}

#[tauri::command]
async fn initialize_metadata_catalog<R: Runtime>(app: tauri::AppHandle<R>) -> CommandResult<()> {
    initialize_catalog(&catalog_path(&app)?).map_err(|error| CommandError {
        code: "CATALOG_INIT_FAILED",
        message: "Metadata catalog could not be initialized.".to_owned(),
        details: Some(error.to_string()),
    })
}

#[tauri::command]
async fn list_catalog_project_records<R: Runtime>(
    app: tauri::AppHandle<R>,
    include_archived: bool,
) -> CommandResult<Vec<CatalogProject>> {
    list_catalog_projects(&catalog_path(&app)?, include_archived).map_err(|error| CommandError {
        code: "CATALOG_PROJECT_LIST_FAILED",
        message: "Project metadata could not be loaded.".to_owned(),
        details: Some(error.to_string()),
    })
}

#[tauri::command]
async fn create_generation_job<R: Runtime>(
    app: tauri::AppHandle<R>,
    input: CreateCatalogJob,
) -> CommandResult<CatalogJob> {
    create_catalog_job(&catalog_path(&app)?, input).map_err(|error| CommandError {
        code: "JOB_CREATE_FAILED",
        message: "Generation job could not be created.".to_owned(),
        details: Some(error.to_string()),
    })
}

#[tauri::command]
async fn list_generation_jobs<R: Runtime>(
    app: tauri::AppHandle<R>,
    project_id: Option<String>,
) -> CommandResult<Vec<CatalogJob>> {
    list_catalog_jobs(&catalog_path(&app)?, project_id.as_deref()).map_err(|error| CommandError {
        code: "JOB_LIST_FAILED",
        message: "Generation jobs could not be loaded.".to_owned(),
        details: Some(error.to_string()),
    })
}

#[tauri::command]
async fn update_generation_job_status<R: Runtime>(
    app: tauri::AppHandle<R>,
    input: UpdateCatalogJobStatus,
) -> CommandResult<CatalogJob> {
    update_catalog_job_status(&catalog_path(&app)?, input).map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Generation job status could not be updated.".to_owned(),
        details: Some(error.to_string()),
    })
}

#[tauri::command]
async fn register_job_output<R: Runtime>(
    app: tauri::AppHandle<R>,
    input: RegisterOutputArtifact,
) -> CommandResult<OutputArtifactRecord> {
    register_output_artifact(&catalog_path(&app)?, input).map_err(|error| CommandError {
        code: "OUTPUT_REGISTER_FAILED",
        message: "Output artifact could not be registered.".to_owned(),
        details: Some(error.to_string()),
    })
}

#[tauri::command]
async fn list_gallery_outputs<R: Runtime>(
    app: tauri::AppHandle<R>,
    project_id: Option<String>,
) -> CommandResult<Vec<GalleryOutputRecord>> {
    let records =
        list_output_artifacts(&catalog_path(&app)?, project_id.as_deref()).map_err(|error| {
            CommandError {
                code: "OUTPUT_LIST_FAILED",
                message: "Generated output metadata could not be loaded.".to_owned(),
                details: Some(error.to_string()),
            }
        })?;

    Ok(records.into_iter().map(gallery_output_record).collect())
}

#[tauri::command]
async fn download_project_output<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: DownloadProjectOutputRequest,
) -> CommandResult<DownloadProjectOutputResult> {
    let requested_source = PathBuf::from(request.source_path.trim());
    if !requested_source.is_absolute() {
        return Err(CommandError {
            code: "DOWNLOAD_SOURCE_INVALID",
            message: "The generated output path is not an absolute local path.".to_owned(),
            details: Some(request.source_path),
        });
    }

    let canonical_root = tokio::fs::canonicalize(projects_root(&app)?)
        .await
        .map_err(|error| CommandError {
            code: "PROJECT_DIR_UNAVAILABLE",
            message: "LocalCreator's project directory could not be read.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let canonical_source = tokio::fs::canonicalize(&requested_source)
        .await
        .map_err(|error| CommandError {
            code: "DOWNLOAD_SOURCE_UNREADABLE",
            message: "The generated output could not be read from the project.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if project_output_media_kind(&canonical_root, &canonical_source).is_none() {
        return Err(CommandError {
            code: "DOWNLOAD_SOURCE_NOT_OWNED",
            message:
                "Only generated images, videos, music, or 3D models inside a LocalCreator project can be downloaded."
                    .to_owned(),
            details: Some(canonical_source.to_string_lossy().to_string()),
        });
    }

    let metadata = tokio::fs::metadata(&canonical_source)
        .await
        .map_err(|error| CommandError {
            code: "DOWNLOAD_SOURCE_UNREADABLE",
            message: "The generated output could not be read from the project.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if !metadata.is_file() {
        return Err(CommandError {
            code: "DOWNLOAD_SOURCE_NOT_FILE",
            message: "The selected generated output is not a file.".to_owned(),
            details: Some(canonical_source.to_string_lossy().to_string()),
        });
    }

    let downloads_dir = app.path().download_dir().map_err(|error| CommandError {
        code: "DOWNLOAD_DIR_UNAVAILABLE",
        message: "The Windows Downloads folder could not be resolved.".to_owned(),
        details: Some(error.to_string()),
    })?;
    tokio::fs::create_dir_all(&downloads_dir)
        .await
        .map_err(|error| CommandError {
            code: "DOWNLOAD_DIR_CREATE_FAILED",
            message: "The Windows Downloads folder could not be prepared.".to_owned(),
            details: Some(error.to_string()),
        })?;

    let source_filename = canonical_source
        .file_name()
        .and_then(|value| value.to_str())
        .map(safe_component)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "LocalCreator-output".to_owned());
    let destination =
        copy_to_downloads_without_overwrite(&canonical_source, &downloads_dir, &source_filename)
            .await
            .map_err(|error| CommandError {
                code: "DOWNLOAD_COPY_FAILED",
                message: "The generated output could not be copied into Downloads.".to_owned(),
                details: Some(error.to_string()),
            })?;

    let destination_path = destination.to_string_lossy().to_string();
    Ok(DownloadProjectOutputResult {
        ok: true,
        title: "Output downloaded".to_owned(),
        message: "A copy of the generated output was saved in Downloads.".to_owned(),
        destination_path,
    })
}

#[tauri::command]
async fn delete_project_output<R: Runtime>(
    app: tauri::AppHandle<R>,
    request: DeleteProjectOutputRequest,
) -> CommandResult<DeleteProjectOutputResult> {
    let artifact_id = request.artifact_id.trim().to_owned();
    if artifact_id.is_empty() {
        return Err(CommandError {
            code: "OUTPUT_DELETE_ID_INVALID",
            message: "The generated output record was not identified.".to_owned(),
            details: None,
        });
    }

    let catalog = catalog_path(&app)?;
    let artifact =
        begin_output_artifact_deletion(&catalog, &artifact_id).map_err(|error| CommandError {
            code: "OUTPUT_DELETE_NOT_FOUND",
            message: "The generated output record could not be found.".to_owned(),
            details: Some(error.to_string()),
        })?;

    let file_deleted = match remove_project_output_file(&app, &artifact).await {
        Ok(file_deleted) => file_deleted,
        Err(error) => {
            let _ = fail_output_artifact_deletion(&catalog, &artifact_id, &error.message);
            return Err(error);
        }
    };

    complete_output_artifact_deletion(&catalog, &artifact_id).map_err(|error| CommandError {
        code: "OUTPUT_DELETE_METADATA_FAILED",
        message: "The output file was removed, but its Gallery record could not be deleted. Retry deletion to clear the record.".to_owned(),
        details: Some(error.to_string()),
    })?;

    Ok(DeleteProjectOutputResult {
        ok: true,
        title: "Output deleted".to_owned(),
        message: if file_deleted {
            "The LocalCreator project output and its Gallery record were deleted.".to_owned()
        } else {
            "The missing output's stale Gallery record was deleted.".to_owned()
        },
        artifact_id,
        file_deleted,
    })
}

#[tauri::command]
async fn list_interrupted_jobs<R: Runtime>(
    app: tauri::AppHandle<R>,
) -> CommandResult<Vec<CatalogJob>> {
    interrupted_jobs(&catalog_path(&app)?).map_err(|error| CommandError {
        code: "JOB_RECOVERY_LIST_FAILED",
        message: "Interrupted jobs could not be loaded.".to_owned(),
        details: Some(error.to_string()),
    })
}

#[tauri::command]
async fn reconcile_interrupted_jobs<R: Runtime>(
    app: tauri::AppHandle<R>,
) -> CommandResult<RecoverInterruptedJobsResult> {
    let recovered_jobs =
        recover_interrupted_jobs(&catalog_path(&app)?).map_err(|error| CommandError {
            code: "JOB_RECOVERY_FAILED",
            message: "Interrupted LocalCreator jobs could not be reconciled.".to_owned(),
            details: Some(error.to_string()),
        })?;
    Ok(RecoverInterruptedJobsResult { recovered_jobs })
}

fn managed_ace_step_snapshot(
    state: &AceStepProcessManager,
) -> CommandResult<AceStepProcessSnapshot> {
    let mut managed = state.process.lock().map_err(|_| CommandError {
        code: "ACE_STEP_PROCESS_STATE_FAILED",
        message: "ACE-Step process state could not be read.".to_owned(),
        details: None,
    })?;
    let Some(process) = managed.as_mut() else {
        return Ok(AceStepProcessSnapshot {
            running: false,
            process_id: None,
            root_path: None,
            log_path: None,
            exit_details: None,
        });
    };

    let exited = process.child.try_wait().map_err(|error| CommandError {
        code: "ACE_STEP_PROCESS_STATE_FAILED",
        message: "ACE-Step process state could not be read.".to_owned(),
        details: Some(error.to_string()),
    })?;
    if let Some(status) = exited {
        let process = managed.take().expect("managed ACE-Step process exists");
        return Ok(AceStepProcessSnapshot {
            running: false,
            process_id: Some(process.child.id()),
            root_path: Some(process.root_path.to_string_lossy().to_string()),
            log_path: Some(process.log_path.to_string_lossy().to_string()),
            exit_details: Some(format!("ACE-Step process exited with {status}.")),
        });
    }

    Ok(AceStepProcessSnapshot {
        running: true,
        process_id: Some(process.child.id()),
        root_path: Some(process.root_path.to_string_lossy().to_string()),
        log_path: Some(process.log_path.to_string_lossy().to_string()),
        exit_details: None,
    })
}

fn managed_ace_step_bind_settings(server_url: &str) -> CommandResult<(String, u16)> {
    let url = validate_ace_step_url(server_url).map_err(|error| CommandError {
        code: "ACE_STEP_URL_INVALID",
        message: "ACE-Step API URL is invalid.".to_owned(),
        details: Some(error.to_string()),
    })?;
    if url.scheme() != "http" {
        return Err(CommandError {
            code: "ACE_STEP_MANAGED_URL_UNSUPPORTED",
            message: "A LocalCreator-managed ACE-Step API must use an HTTP loopback URL."
                .to_owned(),
            details: Some(url.to_string()),
        });
    }
    if !matches!(url.path(), "" | "/") {
        return Err(CommandError {
            code: "ACE_STEP_MANAGED_URL_UNSUPPORTED",
            message: "A LocalCreator-managed ACE-Step API URL cannot include a path.".to_owned(),
            details: Some(url.to_string()),
        });
    }
    let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
    if !matches!(host.as_str(), "127.0.0.1" | "localhost" | "[::1]" | "::1") {
        return Err(CommandError {
            code: "ACE_STEP_MANAGED_URL_UNSUPPORTED",
            message: "A LocalCreator-managed ACE-Step API must stay on the local computer."
                .to_owned(),
            details: Some(url.to_string()),
        });
    }
    Ok((host, url.port().unwrap_or(8001)))
}

fn ace_step_process_log_path<R: Runtime>(app: &tauri::AppHandle<R>) -> CommandResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|error| CommandError {
        code: "ACE_STEP_LOG_DIR_UNAVAILABLE",
        message: "ACE-Step startup log directory could not be resolved.".to_owned(),
        details: Some(error.to_string()),
    })?;
    let log_dir = dir.join("engine-logs");
    std::fs::create_dir_all(&log_dir).map_err(|error| CommandError {
        code: "ACE_STEP_LOG_DIR_UNAVAILABLE",
        message: "ACE-Step startup log directory could not be created.".to_owned(),
        details: Some(error.to_string()),
    })?;
    Ok(log_dir.join("ace-step-api.log"))
}

fn ace_step_launch_root(spec: &AceStepLaunchSpec) -> PathBuf {
    match spec {
        AceStepLaunchSpec::EmbeddedPython { root_path, .. }
        | AceStepLaunchSpec::UvProject { root_path }
        | AceStepLaunchSpec::WindowsBatch { root_path, .. } => root_path.clone(),
    }
}

fn spawn_ace_step_process(
    spec: &AceStepLaunchSpec,
    host: &str,
    port: u16,
    log_path: &Path,
) -> Result<Child, String> {
    let root_path = ace_step_launch_root(spec);
    let port = port.to_string();
    let mut command = match spec {
        AceStepLaunchSpec::EmbeddedPython {
            python_path,
            api_server_path,
            ..
        } => {
            let mut command = Command::new(python_path);
            command
                .arg(api_server_path)
                .arg("--host")
                .arg(host)
                .arg("--port")
                .arg(&port);
            command
        }
        AceStepLaunchSpec::UvProject { .. } => {
            let mut command = Command::new("uv");
            command
                .arg("run")
                .arg("acestep-api")
                .arg("--host")
                .arg(host)
                .arg("--port")
                .arg(&port);
            command
        }
        AceStepLaunchSpec::WindowsBatch { launcher_path, .. } => {
            if host != "127.0.0.1" || port != "8001" {
                return Err(
                    "start_api_server.bat only supports the default http://127.0.0.1:8001 URL."
                        .to_owned(),
                );
            }
            let mut command = Command::new("cmd.exe");
            command.arg("/C").arg(launcher_path);
            command
        }
    };
    let log_file = File::create(log_path)
        .map_err(|error| format!("ACE-Step log could not be created: {error}"))?;
    let error_log = log_file
        .try_clone()
        .map_err(|error| format!("ACE-Step log could not be opened: {error}"))?;
    command
        .current_dir(root_path)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log_file))
        .stderr(Stdio::from(error_log));
    hide_spawned_process_window(&mut command);
    command
        .spawn()
        .map_err(|error| format!("ACE-Step process could not be started: {error}"))
}

#[cfg(target_os = "windows")]
fn hide_spawned_process_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x08000000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(target_os = "windows"))]
fn hide_spawned_process_window(_command: &mut Command) {}

fn stop_ace_step_child_process(child: &mut Child, process_id: u32) {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("taskkill.exe")
            .args(["/PID", &process_id.to_string(), "/T", "/F"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = child.kill();
    }
    let _ = child.wait();
}

fn config_path<R: Runtime>(app: &tauri::AppHandle<R>) -> CommandResult<PathBuf> {
    let dir = app.path().app_config_dir().map_err(|error| CommandError {
        code: "CONFIG_DIR_UNAVAILABLE",
        message: "設定ディレクトリを解決できませんでした。".to_owned(),
        details: Some(error.to_string()),
    })?;

    Ok(dir.join("settings.json"))
}

fn projects_root<R: Runtime>(app: &tauri::AppHandle<R>) -> CommandResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|error| CommandError {
        code: "PROJECT_DIR_UNAVAILABLE",
        message: "Project data directory could not be resolved.".to_owned(),
        details: Some(error.to_string()),
    })?;

    Ok(dir.join("projects"))
}

fn catalog_path<R: Runtime>(app: &tauri::AppHandle<R>) -> CommandResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|error| CommandError {
        code: "CATALOG_DIR_UNAVAILABLE",
        message: "Catalog data directory could not be resolved.".to_owned(),
        details: Some(error.to_string()),
    })?;

    Ok(dir.join("metadata").join("catalog.sqlite3"))
}

fn browser_source_image_staging_directory<R: Runtime>(
    app: &tauri::AppHandle<R>,
) -> CommandResult<PathBuf> {
    let dir = app.path().app_data_dir().map_err(|error| CommandError {
        code: "BROWSER_SOURCE_IMAGE_STAGE_DIR_UNAVAILABLE",
        message: "LocalCreator could not prepare the selected source image.".to_owned(),
        details: Some(error.to_string()),
    })?;

    Ok(dir.join("source-staging"))
}

fn gallery_output_record(artifact: CatalogOutputArtifact) -> GalleryOutputRecord {
    let absolute_path = safe_project_output_path(
        Path::new(&artifact.project_directory_path),
        &artifact.relative_path,
    );
    let file_exists = absolute_path.as_ref().is_some_and(|path| path.exists());
    let filename = Path::new(&artifact.relative_path)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("output")
        .to_owned();

    GalleryOutputRecord {
        artifact,
        absolute_path: absolute_path.map(|path| path.to_string_lossy().to_string()),
        filename,
        file_exists,
    }
}

fn safe_project_output_path(project_dir: &Path, relative_path: &str) -> Option<PathBuf> {
    let relative = Path::new(relative_path);
    if relative.is_absolute() {
        return None;
    }

    let mut output = project_dir.to_path_buf();
    for component in relative.components() {
        match component {
            std::path::Component::Normal(value) => output.push(value),
            std::path::Component::CurDir => {}
            _ => return None,
        }
    }

    Some(output)
}

fn comfy_output_kind(kind: &str) -> String {
    match kind {
        "images" => "image",
        "videos" | "gifs" => "video",
        "audio" => "audio",
        _ => "utility",
    }
    .to_owned()
}

fn comfy_output_relative_path(output: &localcreator_orchestrator::ComfyOutputReference) -> String {
    let folder = match output.kind.as_str() {
        "images" => "images",
        "videos" | "gifs" => "video",
        "audio" => "audio",
        _ => "misc",
    };
    if output.subfolder.is_empty() {
        format!("outputs/{folder}/{}", output.filename)
    } else {
        format!("outputs/{folder}/{}/{}", output.subfolder, output.filename)
    }
}

fn mark_job_failed(
    catalog: &Path,
    job_id: &str,
    code: &str,
    title: &str,
    message: &str,
    technical_details: Option<String>,
) -> CommandResult<CatalogJob> {
    update_catalog_job_status(
        catalog,
        UpdateCatalogJobStatus {
            job_id: job_id.to_owned(),
            status: "failed".to_owned(),
            progress: 100,
            comfy_prompt_id: None,
            error: Some(serde_json::json!({
                "code": code,
                "title": title,
                "message": message,
                "technical_details": technical_details
            })),
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_UPDATE_FAILED",
        message: "Generation job could not be marked failed.".to_owned(),
        details: Some(error.to_string()),
    })
}

fn cancelled_catalog_job(catalog: &Path, job_id: &str) -> Option<CatalogJob> {
    get_catalog_job_by_id(catalog, job_id)
        .ok()
        .filter(|job| job.status == "cancelled")
}

fn emit_image_generation_progress<R: Runtime>(
    app: &tauri::AppHandle<R>,
    job: &CatalogJob,
    prompt_id: Option<&str>,
    stage: &str,
    progress: i64,
    message: &str,
) {
    let event = ComfyImageGenerationProgressEvent {
        job_id: job.id.clone(),
        prompt_id: prompt_id.map(str::to_owned),
        stage: stage.to_owned(),
        progress,
        message: message.to_owned(),
    };
    let _ = app.emit("comfy-image-generation-progress", event);
}

fn emit_upscale_generation_progress<R: Runtime>(
    app: &tauri::AppHandle<R>,
    job: &CatalogJob,
    prompt_id: Option<&str>,
    stage: &str,
    progress: i64,
    message: &str,
) {
    let event = ComfyImageGenerationProgressEvent {
        job_id: job.id.clone(),
        prompt_id: prompt_id.map(str::to_owned),
        stage: stage.to_owned(),
        progress,
        message: message.to_owned(),
    };
    let _ = app.emit("image-upscale-generation-progress", event);
}

fn emit_video_generation_progress<R: Runtime>(
    app: &tauri::AppHandle<R>,
    job: &CatalogJob,
    prompt_id: Option<&str>,
    stage: &str,
    progress: i64,
    message: &str,
) {
    let event = ComfyImageGenerationProgressEvent {
        job_id: job.id.clone(),
        prompt_id: prompt_id.map(str::to_owned),
        stage: stage.to_owned(),
        progress,
        message: message.to_owned(),
    };
    let _ = app.emit("comfy-video-generation-progress", event);
}

fn emit_music_generation_progress<R: Runtime>(
    app: &tauri::AppHandle<R>,
    job: &CatalogJob,
    stage: &str,
    progress: i64,
    message: &str,
) {
    let event = ComfyImageGenerationProgressEvent {
        job_id: job.id.clone(),
        prompt_id: None,
        stage: stage.to_owned(),
        progress,
        message: message.to_owned(),
    };
    let _ = app.emit("music-generation-progress", event);
}

fn emit_model_generation_progress<R: Runtime>(
    app: &tauri::AppHandle<R>,
    job: &CatalogJob,
    stage: &str,
    progress: i64,
    message: &str,
) {
    let event = ComfyImageGenerationProgressEvent {
        job_id: job.id.clone(),
        prompt_id: None,
        stage: stage.to_owned(),
        progress,
        message: message.to_owned(),
    };
    let _ = app.emit("model3d-generation-progress", event);
}

fn normalize_dimension(value: u32) -> u32 {
    let clamped = value.clamp(64, 2048);
    (clamped / 8) * 8
}

fn normalize_ltx_official_dimension(value: u32) -> u32 {
    let clamped = value.clamp(512, 1920);
    ((clamped.saturating_add(32)) / 64) * 64
}

fn normalize_ltx_frame_count(duration_seconds: u32, fps: u32) -> u32 {
    let raw = duration_seconds
        .clamp(
            LTX_VIDEO_MIN_DURATION_SECONDS,
            LTX_VIDEO_MAX_DURATION_SECONDS,
        )
        .saturating_mul(fps.clamp(8, 60));
    ((raw.max(9) - 1 + 4) / 8) * 8 + 1
}

fn require_image_model_field(value: Option<String>, label: &str) -> CommandResult<String> {
    let normalized = value.unwrap_or_default().trim().to_owned();
    if normalized.is_empty() {
        return Err(CommandError {
            code: "MODEL_MISSING",
            message: format!("Select a {label} before generating an image."),
            details: None,
        });
    }

    Ok(normalized)
}

fn require_video_model_field(value: &str, label: &str) -> CommandResult<String> {
    let normalized = value.trim().to_owned();
    if normalized.is_empty() {
        return Err(CommandError {
            code: "MODEL_MISSING",
            message: format!("Select a {label} before generating a video."),
            details: None,
        });
    }

    Ok(normalized)
}

fn require_video_source_path(value: &Option<String>, label: &str) -> CommandResult<String> {
    let normalized = normalize_optional_text(value).ok_or_else(|| CommandError {
        code: "SOURCE_MEDIA_MISSING",
        message: format!("Select a {label} file before generating this video mode."),
        details: None,
    })?;

    Ok(normalized)
}

fn normalize_optional_text(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn normalize_choice(value: &str, allowed: &[&str], fallback: &str) -> String {
    let normalized = value.trim().to_ascii_lowercase();
    if allowed.iter().any(|candidate| *candidate == normalized) {
        normalized
    } else {
        fallback.to_owned()
    }
}

fn validate_source_image_path(path: &Path) -> CommandResult<()> {
    if !path.is_absolute() {
        return Err(CommandError {
            code: "SOURCE_PATH_NOT_ABSOLUTE",
            message: "Selected source image must be an absolute local file path.".to_owned(),
            details: Some(path.to_string_lossy().to_string()),
        });
    }
    source_media_extension(path, SourceMediaKind::Image)?;
    let metadata = std::fs::metadata(path).map_err(|error| CommandError {
        code: "SOURCE_IMAGE_UNREADABLE",
        message: "Selected source image could not be inspected.".to_owned(),
        details: Some(error.to_string()),
    })?;
    if !metadata.is_file() {
        return Err(CommandError {
            code: "SOURCE_IMAGE_NOT_FILE",
            message: "Selected source image is not a file.".to_owned(),
            details: Some(path.to_string_lossy().to_string()),
        });
    }

    Ok(())
}

#[derive(Debug, Clone, Copy)]
enum SourceMediaKind {
    Image,
    Audio,
}

struct StagedComfySource {
    input_filename: String,
}

async fn stage_source_media_for_comfy_input<R: Runtime>(
    app: &tauri::AppHandle<R>,
    project_id: &str,
    job_id: &str,
    source_path: &str,
    kind: SourceMediaKind,
) -> CommandResult<StagedComfySource> {
    let source = PathBuf::from(source_path);
    let extension = source_media_extension(&source, kind)?;
    let max_bytes = match kind {
        SourceMediaKind::Image => SOURCE_IMAGE_MAX_BYTES,
        SourceMediaKind::Audio => SOURCE_AUDIO_MAX_BYTES,
    };
    let config = load_config_from_path(&config_path(app)?)
        .await
        .map_err(|error| CommandError {
            code: "CONFIG_LOAD_FAILED",
            message: "Settings could not be loaded for ComfyUI input staging.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let input_dir = comfy_input_directory(&config)?;

    if !source.is_absolute() {
        if !is_safe_comfy_input_relative_path(&source) {
            return Err(CommandError {
                code: "SOURCE_RELATIVE_PATH_UNSAFE",
                message: "Selected ComfyUI input filename is not safe.".to_owned(),
                details: Some(source_path.to_owned()),
            });
        }

        let canonical_input =
            tokio::fs::canonicalize(&input_dir)
                .await
                .map_err(|error| CommandError {
                    code: "COMFY_INPUT_UNREADABLE",
                    message: "The configured ComfyUI input folder could not be read.".to_owned(),
                    details: Some(error.to_string()),
                })?;
        let canonical_source = tokio::fs::canonicalize(input_dir.join(&source))
            .await
            .map_err(|error| CommandError {
                code: "SOURCE_MEDIA_UNREADABLE",
                message: "Selected source media could not be found in the ComfyUI input folder."
                    .to_owned(),
                details: Some(error.to_string()),
            })?;
        if !canonical_source.starts_with(&canonical_input) {
            return Err(CommandError {
                code: "SOURCE_RELATIVE_PATH_UNSAFE",
                message: "Selected source media is outside the configured ComfyUI input folder."
                    .to_owned(),
                details: Some(source_path.to_owned()),
            });
        }
        let metadata = tokio::fs::metadata(&canonical_source)
            .await
            .map_err(|error| CommandError {
                code: "SOURCE_MEDIA_UNREADABLE",
                message: "Selected source media could not be read.".to_owned(),
                details: Some(error.to_string()),
            })?;
        if !metadata.is_file() {
            return Err(CommandError {
                code: "SOURCE_MEDIA_NOT_FILE",
                message: "Selected source media is not a file.".to_owned(),
                details: Some(source_path.to_owned()),
            });
        }
        if metadata.len() > max_bytes {
            return Err(CommandError {
                code: "SOURCE_MEDIA_TOO_LARGE",
                message:
                    "Selected source media is larger than LocalCreator will stage for ComfyUI."
                        .to_owned(),
                details: Some(format!("{} bytes > {} bytes", metadata.len(), max_bytes)),
            });
        }

        return Ok(StagedComfySource {
            input_filename: source.to_string_lossy().replace('\\', "/"),
        });
    }

    let metadata = tokio::fs::metadata(&source)
        .await
        .map_err(|error| CommandError {
            code: "SOURCE_MEDIA_UNREADABLE",
            message: "Selected source media could not be read.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if !metadata.is_file() {
        return Err(CommandError {
            code: "SOURCE_MEDIA_NOT_FILE",
            message: "Selected source media is not a file.".to_owned(),
            details: Some(source_path.to_owned()),
        });
    }
    if metadata.len() > max_bytes {
        return Err(CommandError {
            code: "SOURCE_MEDIA_TOO_LARGE",
            message: "Selected source media is larger than LocalCreator will stage for ComfyUI."
                .to_owned(),
            details: Some(format!("{} bytes > {} bytes", metadata.len(), max_bytes)),
        });
    }

    let localcreator_dir = input_dir.join("LocalCreator");
    tokio::fs::create_dir_all(&localcreator_dir)
        .await
        .map_err(|error| CommandError {
            code: "COMFY_INPUT_CREATE_FAILED",
            message: "ComfyUI input staging directory could not be created.".to_owned(),
            details: Some(error.to_string()),
        })?;

    let kind_label = match kind {
        SourceMediaKind::Image => "image",
        SourceMediaKind::Audio => "audio",
    };
    let base_name = format!(
        "{}_{}_{}.{}",
        safe_component(project_id),
        short_id(job_id),
        kind_label,
        extension
    );
    let mut target = localcreator_dir.join(&base_name);
    let mut input_filename = format!("LocalCreator/{base_name}");
    let mut suffix = 1;
    while target.exists() {
        let next_name = append_suffix(&base_name, suffix);
        target = localcreator_dir.join(&next_name);
        input_filename = format!("LocalCreator/{next_name}");
        suffix += 1;
    }

    tokio::fs::copy(&source, &target)
        .await
        .map_err(|error| CommandError {
            code: "SOURCE_MEDIA_STAGE_FAILED",
            message: "Selected source media could not be copied into ComfyUI input staging."
                .to_owned(),
            details: Some(error.to_string()),
        })?;

    Ok(StagedComfySource { input_filename })
}

fn is_safe_comfy_input_relative_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
}

fn comfy_input_directory(config: &AppConfig) -> CommandResult<PathBuf> {
    let explicit_input = config.comfy_ui.input_path.trim();
    if !explicit_input.is_empty() {
        return Ok(PathBuf::from(explicit_input));
    }

    let root = config.comfy_ui.root_path.trim();
    if !root.is_empty() {
        return Ok(PathBuf::from(root).join("input"));
    }

    Err(CommandError {
        code: "COMFY_INPUT_NOT_CONFIGURED",
        message: "ComfyUI input folder is not configured.".to_owned(),
        details: Some(
            "Set the ComfyUI root folder or input folder in Settings before using I2V/IA2V."
                .to_owned(),
        ),
    })
}

fn source_media_extension(path: &Path, kind: SourceMediaKind) -> CommandResult<String> {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| CommandError {
            code: "SOURCE_MEDIA_EXTENSION_MISSING",
            message: "Selected source media does not have a supported file extension.".to_owned(),
            details: Some(path.to_string_lossy().to_string()),
        })?;

    let supported = match kind {
        SourceMediaKind::Image => matches!(
            extension.as_str(),
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp"
        ),
        SourceMediaKind::Audio => matches!(
            extension.as_str(),
            "wav" | "mp3" | "flac" | "m4a" | "ogg" | "aac"
        ),
    };

    if supported {
        Ok(extension)
    } else {
        Err(CommandError {
            code: "SOURCE_MEDIA_EXTENSION_UNSUPPORTED",
            message: "Selected source media type is not supported for this video mode.".to_owned(),
            details: Some(path.to_string_lossy().to_string()),
        })
    }
}

fn video_mode_id(mode: ComfyVideoMode) -> &'static str {
    match mode {
        ComfyVideoMode::T2v => "t2v",
        ComfyVideoMode::I2v => "i2v",
        ComfyVideoMode::Ia2v => "ia2v",
    }
}

fn video_mode_metadata(mode: ComfyVideoMode) -> (&'static str, &'static str, &'static str) {
    match mode {
        ComfyVideoMode::T2v => (
            "ltx-2-3-t2v",
            "text-to-video",
            "ltx-2.3-t2v-official-two-stage-av-local",
        ),
        ComfyVideoMode::I2v => (
            "ltx-2-3-i2v",
            "image-to-video",
            "ltx-2.3-i2v-official-two-stage-av-local",
        ),
        ComfyVideoMode::Ia2v => (
            "ltx-2-3-ia2v",
            "image-audio-to-video",
            "ltx-2.3-ia2v-official-two-stage-av-local",
        ),
    }
}

fn infer_preview_mime_type(path: &Path) -> Option<&'static str> {
    match path
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("png") => Some("image/png"),
        Some("jpg") | Some("jpeg") => Some("image/jpeg"),
        Some("webp") => Some("image/webp"),
        Some("gif") => Some("image/gif"),
        Some("bmp") => Some("image/bmp"),
        Some("wav") => Some("audio/wav"),
        Some("mp3") => Some("audio/mpeg"),
        Some("flac") => Some("audio/flac"),
        Some("m4a") => Some("audio/mp4"),
        Some("ogg") => Some("audio/ogg"),
        Some("aac") => Some("audio/aac"),
        _ => None,
    }
}

fn decode_browser_source_image_data_url(data_url: &str) -> CommandResult<(String, Vec<u8>)> {
    let (header, encoded) = data_url.split_once(',').ok_or_else(|| CommandError {
        code: "BROWSER_SOURCE_IMAGE_DATA_INVALID",
        message: "Selected source image could not be read.".to_owned(),
        details: Some("Browser image Data URL is missing its encoded content.".to_owned()),
    })?;
    let metadata = header.strip_prefix("data:").ok_or_else(|| CommandError {
        code: "BROWSER_SOURCE_IMAGE_DATA_INVALID",
        message: "Selected source image could not be read.".to_owned(),
        details: Some("Browser image Data URL is missing its data prefix.".to_owned()),
    })?;
    let (mime_type, encoding) = metadata.split_once(';').ok_or_else(|| CommandError {
        code: "BROWSER_SOURCE_IMAGE_DATA_INVALID",
        message: "Selected source image could not be read.".to_owned(),
        details: Some("Browser image Data URL is missing its encoding metadata.".to_owned()),
    })?;
    if encoding != "base64" || !mime_type.starts_with("image/") {
        return Err(CommandError {
            code: "BROWSER_SOURCE_IMAGE_DATA_INVALID",
            message: "Choose a PNG, JPEG, WebP, GIF, or BMP image.".to_owned(),
            details: Some(format!("Unsupported browser image metadata: {metadata}")),
        });
    }
    let bytes = general_purpose::STANDARD
        .decode(encoded)
        .map_err(|error| CommandError {
            code: "BROWSER_SOURCE_IMAGE_DATA_INVALID",
            message: "Selected source image could not be read.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if bytes.is_empty() {
        return Err(CommandError {
            code: "BROWSER_SOURCE_IMAGE_DATA_EMPTY",
            message: "Selected source image is empty.".to_owned(),
            details: None,
        });
    }

    Ok((mime_type.to_ascii_lowercase(), bytes))
}

fn decode_browser_source_audio_data_url(data_url: &str) -> CommandResult<Vec<u8>> {
    let (header, encoded) = data_url.split_once(',').ok_or_else(|| CommandError {
        code: "BROWSER_SOURCE_AUDIO_DATA_INVALID",
        message: "Selected source audio could not be read.".to_owned(),
        details: Some("Browser audio Data URL is missing its encoded content.".to_owned()),
    })?;
    let metadata = header.strip_prefix("data:").ok_or_else(|| CommandError {
        code: "BROWSER_SOURCE_AUDIO_DATA_INVALID",
        message: "Selected source audio could not be read.".to_owned(),
        details: Some("Browser audio Data URL is missing its data prefix.".to_owned()),
    })?;
    let (mime_type, encoding) = metadata.split_once(';').ok_or_else(|| CommandError {
        code: "BROWSER_SOURCE_AUDIO_DATA_INVALID",
        message: "Selected source audio could not be read.".to_owned(),
        details: Some("Browser audio Data URL is missing its encoding metadata.".to_owned()),
    })?;
    let supported_mime = mime_type.is_empty()
        || mime_type.starts_with("audio/")
        || mime_type == "video/mp4"
        || mime_type == "application/octet-stream";
    if encoding != "base64" || !supported_mime {
        return Err(CommandError {
            code: "BROWSER_SOURCE_AUDIO_DATA_INVALID",
            message: "Choose a WAV, MP3, FLAC, M4A, OGG, or AAC audio file.".to_owned(),
            details: Some(format!("Unsupported browser audio metadata: {metadata}")),
        });
    }
    let bytes = general_purpose::STANDARD
        .decode(encoded)
        .map_err(|error| CommandError {
            code: "BROWSER_SOURCE_AUDIO_DATA_INVALID",
            message: "Selected source audio could not be read.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if bytes.is_empty() {
        return Err(CommandError {
            code: "BROWSER_SOURCE_AUDIO_DATA_EMPTY",
            message: "Selected source audio is empty.".to_owned(),
            details: None,
        });
    }

    Ok(bytes)
}

fn local_file_preview_error(
    path: String,
    title: &str,
    message: &str,
    technical_details: Option<String>,
) -> LocalFilePreviewResult {
    LocalFilePreviewResult {
        ok: false,
        title: title.to_owned(),
        message: message.to_owned(),
        path,
        mime_type: None,
        data_url: None,
        technical_details,
    }
}

fn infer_z_image_workflow_profile(model_name: &str) -> ComfyZImageWorkflowProfile {
    if model_name.to_ascii_lowercase().contains("turbo") {
        ComfyZImageWorkflowProfile::Turbo
    } else {
        ComfyZImageWorkflowProfile::Base
    }
}

fn z_image_workflow_profile_id(profile: ComfyZImageWorkflowProfile) -> &'static str {
    match profile {
        ComfyZImageWorkflowProfile::Base => "z_image_base",
        ComfyZImageWorkflowProfile::Turbo => "z_image_turbo",
    }
}

fn short_id(value: &str) -> String {
    value.chars().take(8).collect()
}

fn safe_component(value: &str) -> String {
    let sanitized = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_owned();

    if sanitized.is_empty() {
        "output".to_owned()
    } else {
        sanitized
    }
}

fn infer_upscale_model_scale(model: &str) -> f64 {
    let normalized = model.to_ascii_lowercase();
    if normalized.contains("x8") {
        8.0
    } else if normalized.contains("x2") {
        2.0
    } else if normalized.contains("x1.5") || normalized.contains("x1_5") {
        1.5
    } else {
        4.0
    }
}

fn reserve_project_image_path(
    project_dir: &Path,
    job_id: &str,
    source_filename: &str,
) -> (PathBuf, String) {
    let safe_source = safe_component(source_filename);
    let base_name = format!("{}-{safe_source}", short_id(job_id));
    let output_dir = project_dir.join("outputs").join("images");
    let mut candidate = output_dir.join(&base_name);
    let mut relative = format!("outputs/images/{base_name}");
    let mut suffix = 1;

    while candidate.exists() {
        let next_name = append_suffix(&base_name, suffix);
        candidate = output_dir.join(&next_name);
        relative = format!("outputs/images/{next_name}");
        suffix += 1;
    }

    (candidate, relative)
}

fn project_output_media_kind<'a>(project_root: &Path, source: &'a Path) -> Option<&'static str> {
    let relative = source.strip_prefix(project_root).ok()?;
    let mut components = relative.components();
    match components.next()? {
        Component::Normal(_) => {}
        _ => return None,
    }
    output_media_kind_for_relative_path(components.as_path())
}

fn output_media_kind_for_relative_path(relative: &Path) -> Option<&'static str> {
    let mut components = relative.components();
    match components.next()? {
        Component::Normal(value) if value == "outputs" => {}
        _ => return None,
    }
    let category = match components.next()? {
        Component::Normal(value) => value.to_string_lossy().to_ascii_lowercase(),
        _ => return None,
    };
    let remaining = components.as_path();
    if remaining.as_os_str().is_empty()
        || remaining
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return None;
    }

    let extension = relative
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase)?;
    match category.as_str() {
        "images"
            if matches!(
                extension.as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp"
            ) =>
        {
            Some("image")
        }
        "video" | "videos"
            if matches!(extension.as_str(), "mp4" | "webm" | "mov" | "mkv" | "gif") =>
        {
            Some("video")
        }
        "music" | "audio"
            if matches!(
                extension.as_str(),
                "mp3" | "wav" | "flac" | "m4a" | "ogg" | "aac"
            ) =>
        {
            Some("music")
        }
        "models3d" if extension == "glb" => Some("3d"),
        _ => None,
    }
}

async fn remove_project_output_file<R: Runtime>(
    app: &tauri::AppHandle<R>,
    artifact: &CatalogOutputArtifact,
) -> CommandResult<bool> {
    let expected_kind = output_media_kind_for_relative_path(Path::new(&artifact.relative_path));
    if expected_kind != Some(artifact.kind.as_str()) {
        return Err(CommandError {
            code: "OUTPUT_DELETE_KIND_UNSUPPORTED",
            message:
                "Only registered image, video, music, and 3D model outputs can be deleted from Gallery."
                    .to_owned(),
            details: None,
        });
    }

    let canonical_root = tokio::fs::canonicalize(projects_root(app)?)
        .await
        .map_err(|error| CommandError {
            code: "PROJECT_DIR_UNAVAILABLE",
            message: "LocalCreator's project directory could not be read.".to_owned(),
            details: Some(error.to_string()),
        })?;
    let canonical_project = tokio::fs::canonicalize(&artifact.project_directory_path)
        .await
        .map_err(|error| CommandError {
            code: "OUTPUT_DELETE_PROJECT_UNAVAILABLE",
            message: "The output's LocalCreator project directory could not be read.".to_owned(),
            details: Some(error.to_string()),
        })?;
    if !canonical_project.starts_with(&canonical_root) {
        return Err(CommandError {
            code: "OUTPUT_DELETE_NOT_OWNED",
            message: "The selected output is outside LocalCreator's project directory.".to_owned(),
            details: None,
        });
    }

    let source =
        safe_project_output_path(&canonical_project, &artifact.relative_path).ok_or_else(|| {
            CommandError {
                code: "OUTPUT_DELETE_PATH_INVALID",
                message: "The selected output path is not a safe project-relative path.".to_owned(),
                details: None,
            }
        })?;
    let metadata = match tokio::fs::symlink_metadata(&source).await {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(CommandError {
                code: "OUTPUT_DELETE_UNREADABLE",
                message: "The selected output could not be inspected before deletion.".to_owned(),
                details: Some(error.to_string()),
            })
        }
    };
    if is_link_like(&metadata) || !metadata.is_file() {
        return Err(CommandError {
            code: "OUTPUT_DELETE_NOT_FILE",
            message: "Gallery deletion accepts only regular project output files.".to_owned(),
            details: None,
        });
    }

    let canonical_source =
        tokio::fs::canonicalize(&source)
            .await
            .map_err(|error| CommandError {
                code: "OUTPUT_DELETE_UNREADABLE",
                message: "The selected output could not be resolved before deletion.".to_owned(),
                details: Some(error.to_string()),
            })?;
    if project_output_media_kind(&canonical_root, &canonical_source) != expected_kind {
        return Err(CommandError {
            code: "OUTPUT_DELETE_NOT_OWNED",
            message: "The selected output is not a supported LocalCreator project media file."
                .to_owned(),
            details: None,
        });
    }

    tokio::fs::remove_file(&canonical_source)
        .await
        .map_err(|error| CommandError {
            code: "OUTPUT_DELETE_FAILED",
            message: "The LocalCreator project output could not be deleted.".to_owned(),
            details: Some(error.to_string()),
        })?;
    Ok(true)
}

async fn copy_to_downloads_without_overwrite(
    source: &Path,
    downloads_dir: &Path,
    filename: &str,
) -> std::io::Result<PathBuf> {
    let mut suffix = 0_u32;
    loop {
        let candidate_name = if suffix == 0 {
            filename.to_owned()
        } else {
            append_suffix(filename, suffix)
        };
        let candidate = downloads_dir.join(candidate_name);
        match tokio::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
            .await
        {
            Ok(reservation) => {
                drop(reservation);
                if let Err(error) = tokio::fs::copy(source, &candidate).await {
                    let _ = tokio::fs::remove_file(&candidate).await;
                    return Err(error);
                }
                return Ok(candidate);
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                suffix = suffix.checked_add(1).ok_or_else(|| {
                    std::io::Error::other("No collision-safe download filename is available.")
                })?;
            }
            Err(error) => return Err(error),
        }
    }
}

fn reserve_project_video_path(
    project_dir: &Path,
    job_id: &str,
    source_filename: &str,
) -> (PathBuf, String) {
    let safe_source = safe_component(source_filename);
    let base_name = format!("{}-{safe_source}", short_id(job_id));
    let output_dir = project_dir.join("outputs").join("videos");
    let mut candidate = output_dir.join(&base_name);
    let mut relative = format!("outputs/videos/{base_name}");
    let mut suffix = 1;

    while candidate.exists() {
        let next_name = append_suffix(&base_name, suffix);
        candidate = output_dir.join(&next_name);
        relative = format!("outputs/videos/{next_name}");
        suffix += 1;
    }

    (candidate, relative)
}

fn reserve_project_music_path(
    project_dir: &Path,
    job_id: &str,
    candidate_index: u32,
    extension: &str,
) -> (PathBuf, String) {
    let base_name = format!(
        "{}-ace-step-smoke-{:02}.{}",
        short_id(job_id),
        candidate_index + 1,
        extension
    );
    let output_dir = project_dir.join("outputs").join("music");
    let mut candidate = output_dir.join(&base_name);
    let mut relative = format!("outputs/music/{base_name}");
    let mut suffix = 1;

    while candidate.exists() {
        let next_name = append_suffix(&base_name, suffix);
        candidate = output_dir.join(&next_name);
        relative = format!("outputs/music/{next_name}");
        suffix += 1;
    }

    (candidate, relative)
}

fn reserve_project_model3d_path(
    project_dir: &Path,
    job_id: &str,
    extension: &str,
) -> (PathBuf, String) {
    let base_name = format!("{}-hunyuan3d.{}", short_id(job_id), extension);
    let output_dir = project_dir.join("outputs").join("models3d");
    let mut candidate = output_dir.join(&base_name);
    let mut relative = format!("outputs/models3d/{base_name}");
    let mut suffix = 1;

    while candidate.exists() {
        let next_name = append_suffix(&base_name, suffix);
        candidate = output_dir.join(&next_name);
        relative = format!("outputs/models3d/{next_name}");
        suffix += 1;
    }

    (candidate, relative)
}

fn is_video_output(output: &ComfyOutputReference) -> bool {
    let filename = output.filename.to_ascii_lowercase();
    filename.ends_with(".mp4")
        || filename.ends_with(".webm")
        || filename.ends_with(".mov")
        || filename.ends_with(".mkv")
}

fn is_audio_output(output: &ComfyOutputReference) -> bool {
    if output.kind == "audio" {
        return true;
    }
    let filename = output.filename.to_ascii_lowercase();
    filename.ends_with(".mp3")
        || filename.ends_with(".wav")
        || filename.ends_with(".flac")
        || filename.ends_with(".ogg")
        || filename.ends_with(".opus")
        || filename.ends_with(".m4a")
}

fn is_model3d_output(output: &ComfyOutputReference) -> bool {
    if output.kind == "3d" {
        return true;
    }
    output.filename.to_ascii_lowercase().ends_with(".glb")
}

fn glb_triangle_count(bytes: &[u8]) -> Result<u32, String> {
    if bytes.len() < 20 || &bytes[0..4] != b"glTF" {
        return Err("Missing GLB header.".to_owned());
    }
    if u32::from_le_bytes(bytes[4..8].try_into().map_err(|_| "Invalid GLB version.")?) != 2 {
        return Err("Unsupported GLB version.".to_owned());
    }
    let declared_length =
        u32::from_le_bytes(bytes[8..12].try_into().map_err(|_| "Invalid GLB length.")?) as usize;
    if declared_length > bytes.len() {
        return Err("GLB declares more bytes than were returned.".to_owned());
    }

    let mut offset = 12_usize;
    let mut document = None;
    while offset + 8 <= declared_length {
        let chunk_length = u32::from_le_bytes(
            bytes[offset..offset + 4]
                .try_into()
                .map_err(|_| "Invalid GLB chunk length.")?,
        ) as usize;
        let chunk_type = &bytes[offset + 4..offset + 8];
        let chunk_start = offset + 8;
        let chunk_end = chunk_start.saturating_add(chunk_length);
        if chunk_end > declared_length {
            return Err("GLB chunk exceeds the declared length.".to_owned());
        }
        if chunk_type == b"JSON" {
            document = Some(
                serde_json::from_slice::<serde_json::Value>(&bytes[chunk_start..chunk_end])
                    .map_err(|error| format!("GLB JSON could not be parsed: {error}"))?,
            );
            break;
        }
        offset = chunk_end;
    }

    let document = document.ok_or_else(|| "GLB JSON chunk was not found.".to_owned())?;
    let accessors = document
        .get("accessors")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "GLB accessors were not found.".to_owned())?;
    let meshes = document
        .get("meshes")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| "GLB meshes were not found.".to_owned())?;
    let mut triangle_count = 0_u64;
    for mesh in meshes {
        let Some(primitives) = mesh.get("primitives").and_then(serde_json::Value::as_array) else {
            continue;
        };
        for primitive in primitives {
            let Some(accessor_index) = primitive
                .get("indices")
                .and_then(serde_json::Value::as_u64)
                .and_then(|index| usize::try_from(index).ok())
            else {
                continue;
            };
            let index_count = accessors
                .get(accessor_index)
                .and_then(|accessor| accessor.get("count"))
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| "GLB index accessor was invalid.".to_owned())?;
            triangle_count = triangle_count.saturating_add(index_count / 3);
        }
    }
    if triangle_count == 0 {
        return Err("GLB did not contain indexed triangles.".to_owned());
    }
    u32::try_from(triangle_count).map_err(|_| "GLB triangle count is too large.".to_owned())
}

fn music_extension_from_filename(filename: &str) -> &str {
    match Path::new(filename)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("mp3") => "mp3",
        Some("wav") => "wav",
        Some("flac") => "flac",
        Some("ogg") => "ogg",
        Some("opus") => "opus",
        Some("m4a") => "m4a",
        _ => "mp3",
    }
}

fn comfy_ace_step_language(requested_language: &str, lyrics: &str) -> String {
    match normalize_choice(requested_language, &["ja", "en", "auto"], "auto").as_str() {
        "ja" => "ja".to_owned(),
        "en" => "en".to_owned(),
        _ if lyrics.chars().any(
            |character| matches!(character, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}'),
        ) =>
        {
            "ja".to_owned()
        }
        _ => "en".to_owned(),
    }
}

fn resolve_comfy_ace_step_vocal_input(
    requested_instrumental: bool,
    requested_lyrics: Option<String>,
) -> (bool, String) {
    match requested_lyrics {
        Some(lyrics) => (false, lyrics),
        None => (requested_instrumental, String::new()),
    }
}

fn append_suffix(filename: &str, suffix: u32) -> String {
    let path = Path::new(filename);
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("output");
    match path.extension().and_then(|value| value.to_str()) {
        Some(extension) if !extension.is_empty() => format!("{stem}-{suffix}.{extension}"),
        _ => format!("{stem}-{suffix}"),
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn resolve_generation_seed(requested_seed: i64, entropy: &str) -> i64 {
    if requested_seed >= 0 {
        return requested_seed;
    }

    let now_nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let mixed = deterministic_hash(&format!("{entropy}|{now_nanos}"));
    (mixed & 0x7fff_ffff_ffff_ffff) as i64
}

fn build_smoke_glb(
    seed: i64,
    remove_background: bool,
    quality_preset: &str,
    simplification: &str,
) -> (Vec<u8>, u32) {
    let hash = deterministic_hash(&format!(
        "{seed}|{remove_background}|{quality_preset}|{simplification}"
    ));
    let scale_x = 0.65 + (hash % 18) as f32 / 100.0;
    let scale_y = 0.85 + ((hash >> 8) % 24) as f32 / 100.0;
    let scale_z = 0.55 + ((hash >> 16) % 18) as f32 / 100.0;
    let positions = cube_positions(scale_x, scale_y, scale_z);
    let normals = cube_normals();
    let indices: [u16; 36] = [
        0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7, 8, 9, 10, 8, 10, 11, 12, 13, 14, 12, 14, 15, 16, 17,
        18, 16, 18, 19, 20, 21, 22, 20, 22, 23,
    ];
    let mut bin = Vec::new();
    for value in positions {
        bin.extend_from_slice(&value.to_le_bytes());
    }
    let normal_offset = bin.len();
    for value in normals {
        bin.extend_from_slice(&value.to_le_bytes());
    }
    let index_offset = bin.len();
    for value in indices {
        bin.extend_from_slice(&value.to_le_bytes());
    }

    let json = serde_json::json!({
        "asset": {
            "version": "2.0",
            "generator": "LocalCreator Studio Hunyuan3D smoke adapter"
        },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0, "name": "LocalCreator smoke mesh" }],
        "meshes": [{
            "name": "Hunyuan3D smoke geometry",
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1 },
                "indices": 2,
                "mode": 4
            }]
        }],
        "buffers": [{ "byteLength": bin.len() }],
        "bufferViews": [
            { "buffer": 0, "byteOffset": 0, "byteLength": normal_offset, "target": 34962 },
            { "buffer": 0, "byteOffset": normal_offset, "byteLength": index_offset - normal_offset, "target": 34962 },
            { "buffer": 0, "byteOffset": index_offset, "byteLength": bin.len() - index_offset, "target": 34963 }
        ],
        "accessors": [
            {
                "bufferView": 0,
                "componentType": 5126,
                "count": 24,
                "type": "VEC3",
                "min": [-scale_x, -scale_y, -scale_z],
                "max": [scale_x, scale_y, scale_z]
            },
            {
                "bufferView": 1,
                "componentType": 5126,
                "count": 24,
                "type": "VEC3"
            },
            {
                "bufferView": 2,
                "componentType": 5123,
                "count": 36,
                "type": "SCALAR"
            }
        ]
    });

    let mut json_bytes = serde_json::to_vec(&json).unwrap_or_default();
    pad_to_four(&mut json_bytes, b' ');
    pad_to_four(&mut bin, 0);

    let total_len = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let mut glb = Vec::with_capacity(total_len);
    glb.extend_from_slice(b"glTF");
    glb.extend_from_slice(&2u32.to_le_bytes());
    glb.extend_from_slice(&(total_len as u32).to_le_bytes());
    glb.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    glb.extend_from_slice(b"JSON");
    glb.extend_from_slice(&json_bytes);
    glb.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    glb.extend_from_slice(b"BIN\0");
    glb.extend_from_slice(&bin);
    (glb, 12)
}

fn deterministic_hash(input: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in input.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn pad_to_four(bytes: &mut Vec<u8>, padding: u8) {
    while bytes.len() % 4 != 0 {
        bytes.push(padding);
    }
}

fn cube_positions(scale_x: f32, scale_y: f32, scale_z: f32) -> [f32; 72] {
    [
        -scale_x, -scale_y, scale_z, scale_x, -scale_y, scale_z, scale_x, scale_y, scale_z,
        -scale_x, scale_y, scale_z, scale_x, -scale_y, -scale_z, -scale_x, -scale_y, -scale_z,
        -scale_x, scale_y, -scale_z, scale_x, scale_y, -scale_z, -scale_x, scale_y, scale_z,
        scale_x, scale_y, scale_z, scale_x, scale_y, -scale_z, -scale_x, scale_y, -scale_z,
        -scale_x, -scale_y, -scale_z, scale_x, -scale_y, -scale_z, scale_x, -scale_y, scale_z,
        -scale_x, -scale_y, scale_z, scale_x, -scale_y, scale_z, scale_x, -scale_y, -scale_z,
        scale_x, scale_y, -scale_z, scale_x, scale_y, scale_z, -scale_x, -scale_y, -scale_z,
        -scale_x, -scale_y, scale_z, -scale_x, scale_y, scale_z, -scale_x, scale_y, -scale_z,
    ]
}

fn cube_normals() -> [f32; 72] {
    [
        0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, -1.0,
        0.0, 0.0, -1.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0,
        0.0, -1.0, 0.0, 0.0, -1.0, 0.0, 0.0, -1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0,
        0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, -1.0, 0.0, 0.0, -1.0, 0.0, 0.0, -1.0, 0.0, 0.0, -1.0,
        0.0, 0.0,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_seed_resolves_to_non_negative_seed() {
        assert_eq!(resolve_generation_seed(42, "fixed"), 42);
        assert!(resolve_generation_seed(-1, "random") >= 0);
    }

    #[test]
    fn comfy_ace_step_lyrics_override_stale_instrumental_state() {
        let (instrumental, lyrics) = resolve_comfy_ace_step_vocal_input(
            true,
            Some("[Verse]\nSing until daybreak".to_owned()),
        );

        assert!(!instrumental);
        assert_eq!(lyrics, "[Verse]\nSing until daybreak");
        assert_eq!(
            resolve_comfy_ace_step_vocal_input(true, None),
            (true, String::new())
        );
    }

    #[test]
    fn ltx_frame_count_preserves_supported_long_durations() {
        assert_eq!(normalize_ltx_frame_count(10, 24), 241);
        assert_eq!(normalize_ltx_frame_count(20, 24), 481);
        assert_eq!(normalize_ltx_frame_count(35, 24), 841);
        assert_eq!(normalize_ltx_frame_count(60, 24), 841);
    }

    #[test]
    fn smoke_glb_has_glb2_header() {
        let (glb, triangle_count) = build_smoke_glb(7, true, "draft", "medium");
        assert_eq!(&glb[0..4], b"glTF");
        assert_eq!(u32::from_le_bytes(glb[4..8].try_into().unwrap()), 2);
        assert_eq!(
            u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize,
            glb.len()
        );
        assert_eq!(&glb[16..20], b"JSON");
        assert_eq!(triangle_count, 12);
        assert_eq!(glb_triangle_count(&glb).unwrap(), 12);
        assert!(glb_triangle_count(b"not-a-glb").is_err());
    }

    #[test]
    fn decodes_browser_selected_image_data_url() {
        let (mime_type, bytes) =
            decode_browser_source_image_data_url("data:image/png;base64,aGVsbG8=").unwrap();

        assert_eq!(mime_type, "image/png");
        assert_eq!(bytes, b"hello");
    }

    #[test]
    fn rejects_non_image_browser_data_url() {
        let error = decode_browser_source_image_data_url("data:text/plain;base64,aGVsbG8=")
            .expect_err("non-image data must not be staged as a source image");

        assert_eq!(error.code, "BROWSER_SOURCE_IMAGE_DATA_INVALID");
    }

    #[test]
    fn decodes_browser_selected_audio_data_url() {
        let bytes = decode_browser_source_audio_data_url("data:audio/mpeg;base64,aGVsbG8=")
            .expect("audio data URL should decode");

        assert_eq!(bytes, b"hello");
    }

    #[test]
    fn decodes_browser_audio_when_windows_omits_the_mime_type() {
        let bytes = decode_browser_source_audio_data_url("data:;base64,aGVsbG8=")
            .expect("extension validation already guards an empty browser MIME type");

        assert_eq!(bytes, b"hello");
    }

    #[test]
    fn infers_supported_source_audio_preview_mime_types() {
        assert_eq!(
            infer_preview_mime_type(Path::new("voice.mp3")),
            Some("audio/mpeg")
        );
        assert_eq!(
            infer_preview_mime_type(Path::new("voice.m4a")),
            Some("audio/mp4")
        );
        assert_eq!(
            infer_preview_mime_type(Path::new("voice.flac")),
            Some("audio/flac")
        );
    }

    #[test]
    fn rejects_non_audio_browser_data_url() {
        let error = decode_browser_source_audio_data_url("data:text/plain;base64,aGVsbG8=")
            .expect_err("non-audio data must not be staged as source audio");

        assert_eq!(error.code, "BROWSER_SOURCE_AUDIO_DATA_INVALID");
    }

    #[test]
    fn accepts_only_normal_relative_comfy_input_paths() {
        assert!(is_safe_comfy_input_relative_path(Path::new(
            "zimage-source.png"
        )));
        assert!(is_safe_comfy_input_relative_path(Path::new(
            "LocalCreator/source.wav"
        )));
        assert!(!is_safe_comfy_input_relative_path(Path::new(
            "../outside.png"
        )));
        assert!(!is_safe_comfy_input_relative_path(Path::new(
            "C:\\outside.png"
        )));
    }

    #[test]
    fn accepts_only_supported_project_media_for_download() {
        let root = Path::new("C:\\LocalCreator\\projects");

        assert_eq!(
            project_output_media_kind(
                root,
                Path::new("C:\\LocalCreator\\projects\\demo\\outputs\\images\\result.png")
            ),
            Some("image")
        );
        assert_eq!(
            project_output_media_kind(
                root,
                Path::new("C:\\LocalCreator\\projects\\demo\\outputs\\videos\\result.mp4")
            ),
            Some("video")
        );
        assert_eq!(
            project_output_media_kind(
                root,
                Path::new("C:\\LocalCreator\\projects\\demo\\outputs\\music\\result.mp3")
            ),
            Some("music")
        );
        assert_eq!(
            project_output_media_kind(root, Path::new("C:\\Users\\Public\\result.png")),
            None
        );
        assert_eq!(
            project_output_media_kind(
                root,
                Path::new("C:\\LocalCreator\\projects\\demo\\outputs\\models3d\\result.glb")
            ),
            Some("3d")
        );
        assert_eq!(append_suffix("result.png", 2), "result-2.png");
    }

    #[test]
    fn rejects_mismatched_gallery_artifact_kinds() {
        assert_eq!(
            output_media_kind_for_relative_path(Path::new("outputs/images/result.png")),
            Some("image")
        );
        assert_ne!(
            output_media_kind_for_relative_path(Path::new("outputs/videos/result.mp4")),
            Some("music")
        );
        assert_eq!(
            output_media_kind_for_relative_path(Path::new("outputs/models3d/result.glb")),
            Some("3d")
        );
        assert_eq!(
            output_media_kind_for_relative_path(Path::new("outputs/models3d/result.obj")),
            None
        );
        assert_eq!(
            output_media_kind_for_relative_path(Path::new("../outputs/images/result.png")),
            None
        );
    }

    #[tokio::test]
    async fn download_copy_preserves_an_existing_filename() {
        let root = std::env::temp_dir().join(format!(
            "localcreator-download-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock is after Unix epoch")
                .as_nanos()
        ));
        let downloads = root.join("downloads");
        let source = root.join("source.png");
        tokio::fs::create_dir_all(&downloads)
            .await
            .expect("test Downloads directory is created");
        tokio::fs::write(&source, b"new-image")
            .await
            .expect("test source is written");
        tokio::fs::write(downloads.join("result.png"), b"existing-image")
            .await
            .expect("existing download is written");

        let destination = copy_to_downloads_without_overwrite(&source, &downloads, "result.png")
            .await
            .expect("copy succeeds");

        assert_eq!(destination, downloads.join("result-1.png"));
        assert_eq!(
            tokio::fs::read(downloads.join("result.png"))
                .await
                .expect("existing download remains readable"),
            b"existing-image"
        );
        assert_eq!(
            tokio::fs::read(&destination)
                .await
                .expect("new download is readable"),
            b"new-image"
        );

        tokio::fs::remove_dir_all(root)
            .await
            .expect("test directory is removed");
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AceStepProcessManager::default())
        .invoke_handler(tauri::generate_handler![
            load_app_config,
            save_app_config,
            test_comfyui_connection,
            inspect_comfyui_runtime,
            list_comfy_image_options,
            list_comfy_upscale_options,
            list_comfy_video_options,
            list_comfy_ace_step_music_options,
            list_comfy_hunyuan3d_options,
            test_ace_step_api_connection,
            list_ace_step_music_options,
            get_ace_step_process_status,
            start_ace_step_process,
            stop_ace_step_process,
            read_local_file_preview,
            stage_browser_source_image,
            stage_browser_source_audio,
            generate_comfy_checkpoint_image,
            generate_comfy_upscale,
            generate_comfy_ltx_video,
            generate_comfy_ace_step_music,
            generate_comfy_hunyuan3d_model,
            generate_ace_step_music,
            generate_hunyuan3d_model,
            submit_comfy_workflow,
            collect_comfy_history,
            interrupt_comfyui,
            create_project,
            list_projects,
            rename_project,
            duplicate_project,
            set_project_archived,
            export_project,
            import_project,
            import_project_assets,
            list_project_assets,
            initialize_metadata_catalog,
            list_catalog_project_records,
            create_generation_job,
            list_generation_jobs,
            update_generation_job_status,
            register_job_output,
            list_gallery_outputs,
            download_project_output,
            delete_project_output,
            list_interrupted_jobs,
            reconcile_interrupted_jobs
        ])
        .run(tauri::generate_context!())
        .expect("error while running LocalCreator Studio");
}
