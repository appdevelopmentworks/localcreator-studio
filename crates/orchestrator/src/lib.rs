pub mod catalog;
pub mod comfy;
pub mod logging;
pub mod paths;
pub mod projects;
pub mod settings;

pub use catalog::{
    create_catalog_job, get_catalog_job_by_id, get_catalog_project_by_id, initialize_catalog,
    interrupted_jobs, list_catalog_jobs, list_catalog_projects, register_output_artifact,
    update_catalog_job_status, upsert_project, CatalogJob, CatalogProject, CreateCatalogJob,
    OutputArtifactRecord, RegisterOutputArtifact, UpdateCatalogJobStatus,
};
pub use comfy::{
    build_checkpoint_text_to_image_workflow, download_comfy_output, fetch_comfy_history,
    fetch_comfy_image_generation_options, inspect_comfy_runtime, interrupt_comfy,
    submit_comfy_prompt, test_comfy_connection, validate_comfy_url, wait_for_comfy_history_outputs,
    ComfyCheckpointWorkflowInput, ComfyConnectionResult, ComfyConnectionStatus, ComfyHistoryResult,
    ComfyImageGenerationOptions, ComfyInterruptResult, ComfyObjectInfoInspection,
    ComfyOutputReference, ComfyPromptSubmitResult, ComfyQueueInspection,
    ComfyRuntimeInspectionResult,
};
pub use logging::redact_secrets;
pub use paths::normalize_user_path;
pub use projects::{
    create_project_in_root, list_projects_in_root, CreateProjectRequest, ProjectManifest,
    ProjectSummary, PROJECT_DIRECTORIES,
};
pub use settings::{load_config_from_path, save_config_to_path, AppConfig, ComfyUiSettings};
