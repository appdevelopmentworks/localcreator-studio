import { invoke } from "@tauri-apps/api/core";

import {
  defaultAppConfig,
  type AppConfig,
  type AceStepConnectionResult,
  type AceStepMusicOptions,
  type AceStepProcessStatus,
  type CatalogJob,
  type CatalogProject,
  type CatalogSourceAsset,
  type CollectComfyHistoryRequest,
  type ComfyConnectionResult,
  type ComfyAceStepMusicOptions,
  type ComfyHunyuan3dOptions,
  type ComfyHistoryResult,
  type ComfyImageGenerationOptions,
  type ComfyInterruptResult,
  type ComfyUpscaleOptions,
  type ComfyPromptSubmitResult,
  type ComfyRuntimeInspectionResult,
  type ComfyVideoGenerationOptions,
  type CreateCatalogJob,
  type CreateProjectRequest,
  type DeleteProjectOutputRequest,
  type DeleteProjectOutputResult,
  type DownloadProjectOutputRequest,
  type DownloadProjectOutputResult,
  type DuplicateProjectRequest,
  type ExportProjectRequest,
  type GenerateComfyCheckpointImageRequest,
  type GenerateComfyCheckpointImageResult,
  type GenerateComfyUpscaleRequest,
  type GenerateComfyUpscaleResult,
  type GenerateComfyAceStepMusicRequest,
  type GenerateComfyHunyuan3dModelRequest,
  type GenerateComfyLtxVideoRequest,
  type GenerateComfyLtxVideoResult,
  type GenerateAceStepMusicRequest,
  type GenerateAceStepMusicResult,
  type GenerateHunyuan3dModelRequest,
  type GenerateHunyuan3dModelResult,
  type GalleryOutputRecord,
  type ImportProjectAssetsRequest,
  type ImportProjectAssetsResult,
  type ImportProjectRequest,
  type InterruptComfyRequest,
  type LocalFilePreviewRequest,
  type LocalFilePreviewResult,
  type OutputArtifactRecord,
  type ProjectSummary,
  type ProjectExportResult,
  type ProjectImportResult,
  type RecoverInterruptedJobsResult,
  type RenameProjectRequest,
  type RegisterOutputArtifact,
  type StageBrowserSourceImageRequest,
  type StagedBrowserSourceImageResult,
  type StageBrowserSourceAudioRequest,
  type StagedBrowserSourceAudioResult,
  type SubmitComfyWorkflowRequest,
  type SetProjectArchivedRequest,
  type UpdateCatalogJobStatus,
} from "@localcreator/shared-types";

export async function loadAppConfig(): Promise<AppConfig> {
  try {
    return await invoke<AppConfig>("load_app_config");
  } catch (error) {
    console.warn(
      "Using default config because desktop config could not be loaded.",
      safeError(error),
    );
    return defaultAppConfig();
  }
}

export async function saveAppConfig(config: AppConfig): Promise<AppConfig> {
  return invoke<AppConfig>("save_app_config", { config });
}

export async function testComfyUiConnection(
  serverUrl: string,
): Promise<ComfyConnectionResult> {
  return invoke<ComfyConnectionResult>("test_comfyui_connection", {
    serverUrl,
  });
}

export async function inspectComfyUiRuntime(
  serverUrl: string,
  requiredNodes: string[],
): Promise<ComfyRuntimeInspectionResult> {
  return invoke<ComfyRuntimeInspectionResult>("inspect_comfyui_runtime", {
    serverUrl,
    requiredNodes,
  });
}

export async function listComfyImageOptions(
  serverUrl: string,
): Promise<ComfyImageGenerationOptions> {
  return invoke<ComfyImageGenerationOptions>("list_comfy_image_options", {
    serverUrl,
  });
}

export async function listComfyUpscaleOptions(
  serverUrl: string,
): Promise<ComfyUpscaleOptions> {
  return invoke<ComfyUpscaleOptions>("list_comfy_upscale_options", {
    serverUrl,
  });
}

export async function listComfyVideoOptions(
  serverUrl: string,
): Promise<ComfyVideoGenerationOptions> {
  return invoke<ComfyVideoGenerationOptions>("list_comfy_video_options", {
    serverUrl,
  });
}

export async function listComfyAceStepMusicOptions(
  serverUrl: string,
): Promise<ComfyAceStepMusicOptions> {
  return invoke<ComfyAceStepMusicOptions>("list_comfy_ace_step_music_options", {
    serverUrl,
  });
}

export async function listComfyHunyuan3dOptions(
  serverUrl: string,
): Promise<ComfyHunyuan3dOptions> {
  return invoke<ComfyHunyuan3dOptions>("list_comfy_hunyuan3d_options", {
    serverUrl,
  });
}

export async function testAceStepApiConnection(
  serverUrl: string,
): Promise<AceStepConnectionResult> {
  return invoke<AceStepConnectionResult>("test_ace_step_api_connection", {
    serverUrl,
  });
}

export async function listAceStepMusicOptions(
  serverUrl: string,
): Promise<AceStepMusicOptions> {
  return invoke<AceStepMusicOptions>("list_ace_step_music_options", {
    serverUrl,
  });
}

export async function getAceStepProcessStatus(
  serverUrl: string,
): Promise<AceStepProcessStatus> {
  return invoke<AceStepProcessStatus>("get_ace_step_process_status", {
    serverUrl,
  });
}

export async function startAceStepProcess(
  serverUrl: string,
  rootPath: string,
): Promise<AceStepProcessStatus> {
  return invoke<AceStepProcessStatus>("start_ace_step_process", {
    serverUrl,
    rootPath,
  });
}

export async function stopAceStepProcess(
  serverUrl: string,
): Promise<AceStepProcessStatus> {
  return invoke<AceStepProcessStatus>("stop_ace_step_process", {
    serverUrl,
  });
}

export async function generateComfyCheckpointImage(
  request: GenerateComfyCheckpointImageRequest,
): Promise<GenerateComfyCheckpointImageResult> {
  return invoke<GenerateComfyCheckpointImageResult>(
    "generate_comfy_checkpoint_image",
    { request },
  );
}

export async function downloadProjectOutput(
  request: DownloadProjectOutputRequest,
): Promise<DownloadProjectOutputResult> {
  return invoke<DownloadProjectOutputResult>("download_project_output", {
    request,
  });
}

export async function deleteProjectOutput(
  request: DeleteProjectOutputRequest,
): Promise<DeleteProjectOutputResult> {
  return invoke<DeleteProjectOutputResult>("delete_project_output", {
    request,
  });
}

export async function generateComfyUpscale(
  request: GenerateComfyUpscaleRequest,
): Promise<GenerateComfyUpscaleResult> {
  return invoke<GenerateComfyUpscaleResult>("generate_comfy_upscale", {
    request,
  });
}

export async function generateComfyLtxVideo(
  request: GenerateComfyLtxVideoRequest,
): Promise<GenerateComfyLtxVideoResult> {
  return invoke<GenerateComfyLtxVideoResult>("generate_comfy_ltx_video", {
    request,
  });
}

export async function generateComfyAceStepMusic(
  request: GenerateComfyAceStepMusicRequest,
): Promise<GenerateAceStepMusicResult> {
  return invoke<GenerateAceStepMusicResult>("generate_comfy_ace_step_music", {
    request,
  });
}

export async function generateComfyHunyuan3dModel(
  request: GenerateComfyHunyuan3dModelRequest,
): Promise<GenerateHunyuan3dModelResult> {
  return invoke<GenerateHunyuan3dModelResult>(
    "generate_comfy_hunyuan3d_model",
    { request },
  );
}

export async function generateAceStepMusic(
  request: GenerateAceStepMusicRequest,
): Promise<GenerateAceStepMusicResult> {
  return invoke<GenerateAceStepMusicResult>("generate_ace_step_music", {
    request,
  });
}

export async function generateHunyuan3dModel(
  request: GenerateHunyuan3dModelRequest,
): Promise<GenerateHunyuan3dModelResult> {
  return invoke<GenerateHunyuan3dModelResult>("generate_hunyuan3d_model", {
    request,
  });
}

export async function readLocalFilePreview(
  request: LocalFilePreviewRequest,
): Promise<LocalFilePreviewResult> {
  return invoke<LocalFilePreviewResult>("read_local_file_preview", {
    request,
  });
}

export async function stageBrowserSourceImage(
  request: StageBrowserSourceImageRequest,
): Promise<StagedBrowserSourceImageResult> {
  return invoke<StagedBrowserSourceImageResult>("stage_browser_source_image", {
    request,
  });
}

export async function stageBrowserSourceAudio(
  request: StageBrowserSourceAudioRequest,
): Promise<StagedBrowserSourceAudioResult> {
  return invoke<StagedBrowserSourceAudioResult>("stage_browser_source_audio", {
    request,
  });
}

export async function submitComfyWorkflow(
  request: SubmitComfyWorkflowRequest,
): Promise<ComfyPromptSubmitResult> {
  return invoke<ComfyPromptSubmitResult>("submit_comfy_workflow", { request });
}

export async function collectComfyHistory(
  request: CollectComfyHistoryRequest,
): Promise<ComfyHistoryResult> {
  return invoke<ComfyHistoryResult>("collect_comfy_history", { request });
}

export async function interruptComfyUi(
  request: InterruptComfyRequest,
): Promise<ComfyInterruptResult> {
  return invoke<ComfyInterruptResult>("interrupt_comfyui", { request });
}

export async function createProject(
  request: CreateProjectRequest,
): Promise<ProjectSummary> {
  return invoke<ProjectSummary>("create_project", { request });
}

export async function listProjects(): Promise<ProjectSummary[]> {
  return invoke<ProjectSummary[]>("list_projects");
}

export async function renameProject(
  request: RenameProjectRequest,
): Promise<ProjectSummary> {
  return invoke<ProjectSummary>("rename_project", { request });
}

export async function duplicateProject(
  request: DuplicateProjectRequest,
): Promise<ProjectImportResult> {
  return invoke<ProjectImportResult>("duplicate_project", { request });
}

export async function setProjectArchived(
  request: SetProjectArchivedRequest,
): Promise<CatalogProject> {
  return invoke<CatalogProject>("set_project_archived", { request });
}

export async function exportProject(
  request: ExportProjectRequest,
): Promise<ProjectExportResult> {
  return invoke<ProjectExportResult>("export_project", { request });
}

export async function importProject(
  request: ImportProjectRequest,
): Promise<ProjectImportResult> {
  return invoke<ProjectImportResult>("import_project", { request });
}

export async function importProjectAssets(
  request: ImportProjectAssetsRequest,
): Promise<ImportProjectAssetsResult> {
  return invoke<ImportProjectAssetsResult>("import_project_assets", {
    request,
  });
}

export async function listProjectAssets(
  projectId: string,
): Promise<CatalogSourceAsset[]> {
  return invoke<CatalogSourceAsset[]>("list_project_assets", { projectId });
}

export async function initializeMetadataCatalog(): Promise<void> {
  return invoke<void>("initialize_metadata_catalog");
}

export async function listCatalogProjectRecords(
  includeArchived = false,
): Promise<CatalogProject[]> {
  return invoke<CatalogProject[]>("list_catalog_project_records", {
    includeArchived,
  });
}

export async function createGenerationJob(
  input: CreateCatalogJob,
): Promise<CatalogJob> {
  return invoke<CatalogJob>("create_generation_job", { input });
}

export async function listGenerationJobs(
  projectId?: string,
): Promise<CatalogJob[]> {
  return invoke<CatalogJob[]>("list_generation_jobs", {
    projectId: projectId ?? null,
  });
}

export async function updateGenerationJobStatus(
  input: UpdateCatalogJobStatus,
): Promise<CatalogJob> {
  return invoke<CatalogJob>("update_generation_job_status", { input });
}

export async function registerJobOutput(
  input: RegisterOutputArtifact,
): Promise<OutputArtifactRecord> {
  return invoke<OutputArtifactRecord>("register_job_output", { input });
}

export async function listGalleryOutputs(
  projectId?: string,
): Promise<GalleryOutputRecord[]> {
  return invoke<GalleryOutputRecord[]>("list_gallery_outputs", {
    projectId: projectId ?? null,
  });
}

export async function listInterruptedJobs(): Promise<CatalogJob[]> {
  return invoke<CatalogJob[]>("list_interrupted_jobs");
}

export async function reconcileInterruptedJobs(): Promise<RecoverInterruptedJobsResult> {
  return invoke<RecoverInterruptedJobsResult>("reconcile_interrupted_jobs");
}

function safeError(error: unknown): string {
  if (typeof error === "string") {
    return error;
  }

  if (error instanceof Error) {
    return error.message;
  }

  return "Unknown error";
}
