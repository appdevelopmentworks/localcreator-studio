pub mod ace_step;
pub mod catalog;
pub mod comfy;
pub mod logging;
pub mod paths;
pub mod projects;
pub mod settings;

pub use ace_step::{
    ace_step_audio_filename, download_ace_step_audio, fetch_ace_step_music_options,
    query_ace_step_music_task, resolve_ace_step_launch_spec, submit_ace_step_music_task,
    test_ace_step_connection, validate_ace_step_url, AceStepConnectionResult,
    AceStepGeneratedAudio, AceStepLaunchSpec, AceStepMusicOptions, AceStepTaskPollResult,
    AceStepTaskSubmitResult,
};
pub use catalog::{
    begin_output_artifact_deletion, complete_output_artifact_deletion, create_catalog_job,
    fail_output_artifact_deletion, get_catalog_job_by_id, get_catalog_project_by_id,
    initialize_catalog, interrupted_jobs, list_catalog_jobs, list_catalog_projects,
    list_output_artifacts, list_source_assets, recover_interrupted_jobs, register_output_artifact,
    register_source_asset, register_source_assets, set_catalog_project_archived,
    update_catalog_job_status, upsert_project, CatalogJob, CatalogOutputArtifact, CatalogProject,
    CatalogSourceAsset, CreateCatalogJob, OutputArtifactRecord, RegisterOutputArtifact,
    RegisterSourceAsset, UpdateCatalogJobStatus,
};
pub use comfy::{
    build_checkpoint_text_to_image_workflow, build_comfy_ace_step_music_workflow,
    build_comfy_faithful_upscale_workflow, build_comfy_hunyuan3d_workflow, build_ltx_ia2v_workflow,
    build_ltx_image_to_video_workflow, build_ltx_text_to_video_workflow,
    build_z_image_integrated_upscale_workflow, build_z_image_text_to_image_workflow,
    comfy_ace_step_required_nodes, comfy_hunyuan3d_required_nodes, download_comfy_output,
    fetch_comfy_ace_step_music_options, fetch_comfy_history, fetch_comfy_hunyuan3d_options,
    fetch_comfy_image_generation_options, fetch_comfy_upscale_options,
    fetch_comfy_video_generation_options, inspect_comfy_runtime, interrupt_comfy,
    ltx_i2v_required_nodes, ltx_ia2v_required_nodes, ltx_t2v_required_nodes, missing_comfy_nodes,
    submit_comfy_prompt, test_comfy_connection, validate_comfy_url, wait_for_comfy_history_outputs,
    ComfyAceStepMusicOptions, ComfyAceStepMusicWorkflowInput, ComfyCheckpointWorkflowInput,
    ComfyConnectionResult, ComfyConnectionStatus, ComfyHistoryResult, ComfyHunyuan3dOptions,
    ComfyHunyuan3dWorkflowInput, ComfyImageGenerationOptions, ComfyInterruptResult,
    ComfyLtxIa2vWorkflowInput, ComfyLtxImageToVideoWorkflowInput, ComfyLtxTextToVideoWorkflowInput,
    ComfyObjectInfoInspection, ComfyOutputReference, ComfyPromptSubmitResult, ComfyQueueInspection,
    ComfyRuntimeInspectionResult, ComfyUpscaleOptions, ComfyUpscaleWorkflowInput,
    ComfyVideoGenerationOptions, ComfyZImageIntegratedWorkflowInput, ComfyZImageWorkflowInput,
    ComfyZImageWorkflowProfile,
};
pub use logging::redact_secrets;
pub use paths::normalize_user_path;
pub use projects::{
    create_project_in_root, discover_project_assets, discover_project_outputs,
    duplicate_project_in_root, export_project_to_parent, import_assets_into_project,
    import_project_from_bundle, list_projects_in_root, rename_project_manifest,
    CreateProjectRequest, DiscoveredProjectOutput, ImportedProjectAsset, PortableProjectFile,
    PortableProjectManifest, ProjectExportResult, ProjectManifest, ProjectSummary,
    PROJECT_DIRECTORIES,
};
pub use settings::{
    load_config_from_path, save_config_to_path, AceStepSettings, AppConfig, ComfyUiSettings,
    GenerationPreferences, ImageGenerationPreferences, Model3dGenerationPreferences,
    MusicGenerationPreferences, VideoGenerationPreferences, DEFAULT_ACE_STEP_URL,
};
