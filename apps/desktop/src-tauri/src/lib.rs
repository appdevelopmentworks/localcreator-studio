use std::path::{Path, PathBuf};

use localcreator_orchestrator::{
    build_checkpoint_text_to_image_workflow, create_catalog_job, create_project_in_root,
    download_comfy_output, fetch_comfy_history, fetch_comfy_image_generation_options,
    get_catalog_job_by_id, get_catalog_project_by_id, initialize_catalog, inspect_comfy_runtime,
    interrupt_comfy, interrupted_jobs, list_catalog_jobs, list_catalog_projects,
    list_projects_in_root, load_config_from_path, register_output_artifact, save_config_to_path,
    submit_comfy_prompt, test_comfy_connection, update_catalog_job_status, upsert_project,
    wait_for_comfy_history_outputs, AppConfig, CatalogJob, CatalogProject,
    ComfyCheckpointWorkflowInput, ComfyConnectionResult, ComfyHistoryResult,
    ComfyImageGenerationOptions, ComfyInterruptResult, ComfyOutputReference,
    ComfyPromptSubmitResult, ComfyRuntimeInspectionResult, CreateCatalogJob, CreateProjectRequest,
    OutputArtifactRecord, ProjectSummary, RegisterOutputArtifact, UpdateCatalogJobStatus,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{Manager, Runtime};

#[derive(Debug, Serialize)]
struct CommandError {
    code: &'static str,
    message: String,
    details: Option<String>,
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
struct GenerateComfyCheckpointImageRequest {
    server_url: String,
    project_id: String,
    checkpoint: String,
    prompt: String,
    negative_prompt: Option<String>,
    seed: i64,
    width: u32,
    height: u32,
    steps: u32,
    cfg: f64,
    sampler_name: String,
    scheduler: String,
}

#[derive(Debug, Serialize)]
struct GeneratedImageOutput {
    artifact: OutputArtifactRecord,
    source: ComfyOutputReference,
    absolute_path: String,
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
    let seed = request.seed.max(0);
    let width = normalize_dimension(request.width);
    let height = normalize_dimension(request.height);
    let steps = request.steps.clamp(1, 150);
    let cfg = request.cfg.clamp(1.0, 30.0);
    let negative_prompt = request.negative_prompt.unwrap_or_default();

    let mut job = create_catalog_job(
        &catalog,
        CreateCatalogJob {
            project_id: project.id.clone(),
            job_type: "image".to_owned(),
            plugin_id: "comfy-standard-checkpoint".to_owned(),
            plugin_version: "0.1.0".to_owned(),
            capability: "checkpoint-text-to-image".to_owned(),
            original_prompt: request.prompt.clone(),
            accepted_prompt: request.prompt.clone(),
            seed: Some(seed),
            settings: serde_json::json!({
                "checkpoint": request.checkpoint.clone(),
                "negative_prompt": negative_prompt.clone(),
                "width": width,
                "height": height,
                "steps": steps,
                "cfg": cfg,
                "sampler_name": request.sampler_name.clone(),
                "scheduler": request.scheduler.clone()
            }),
        },
    )
    .map_err(|error| CommandError {
        code: "JOB_CREATE_FAILED",
        message: "Image generation job could not be created.".to_owned(),
        details: Some(error.to_string()),
    })?;

    let filename_prefix = format!(
        "LocalCreator_{}_{}",
        safe_component(&project.id),
        short_id(&job.id)
    );
    let workflow = build_checkpoint_text_to_image_workflow(&ComfyCheckpointWorkflowInput {
        checkpoint: request.checkpoint.clone(),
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

    let history =
        wait_for_comfy_history_outputs(&request.server_url, &prompt_id, 10 * 60 * 1000, 1500).await;
    if !history.ok {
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

    let mut outputs = Vec::new();
    for output in history
        .outputs
        .iter()
        .filter(|output| output.kind == "images")
    {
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
    let projects = list_projects_in_root(&root)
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

    Ok(projects)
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
async fn list_interrupted_jobs<R: Runtime>(
    app: tauri::AppHandle<R>,
) -> CommandResult<Vec<CatalogJob>> {
    interrupted_jobs(&catalog_path(&app)?).map_err(|error| CommandError {
        code: "JOB_RECOVERY_LIST_FAILED",
        message: "Interrupted jobs could not be loaded.".to_owned(),
        details: Some(error.to_string()),
    })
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
        message: "Image generation job could not be marked failed.".to_owned(),
        details: Some(error.to_string()),
    })
}

fn normalize_dimension(value: u32) -> u32 {
    let clamped = value.clamp(64, 2048);
    (clamped / 8) * 8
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

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            load_app_config,
            save_app_config,
            test_comfyui_connection,
            inspect_comfyui_runtime,
            list_comfy_image_options,
            generate_comfy_checkpoint_image,
            submit_comfy_workflow,
            collect_comfy_history,
            interrupt_comfyui,
            create_project,
            list_projects,
            initialize_metadata_catalog,
            list_catalog_project_records,
            create_generation_job,
            list_generation_jobs,
            update_generation_job_status,
            register_job_output,
            list_interrupted_jobs
        ])
        .run(tauri::generate_context!())
        .expect("error while running LocalCreator Studio");
}
