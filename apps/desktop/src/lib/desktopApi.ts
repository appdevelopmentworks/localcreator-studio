import { invoke } from "@tauri-apps/api/core";

import {
  defaultAppConfig,
  type AppConfig,
  type CatalogJob,
  type CatalogProject,
  type CollectComfyHistoryRequest,
  type ComfyConnectionResult,
  type ComfyHistoryResult,
  type ComfyImageGenerationOptions,
  type ComfyInterruptResult,
  type ComfyPromptSubmitResult,
  type ComfyRuntimeInspectionResult,
  type CreateCatalogJob,
  type CreateProjectRequest,
  type GenerateComfyCheckpointImageRequest,
  type GenerateComfyCheckpointImageResult,
  type InterruptComfyRequest,
  type OutputArtifactRecord,
  type ProjectSummary,
  type RegisterOutputArtifact,
  type SubmitComfyWorkflowRequest,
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

export async function generateComfyCheckpointImage(
  request: GenerateComfyCheckpointImageRequest,
): Promise<GenerateComfyCheckpointImageResult> {
  return invoke<GenerateComfyCheckpointImageResult>(
    "generate_comfy_checkpoint_image",
    { request },
  );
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

export async function listInterruptedJobs(): Promise<CatalogJob[]> {
  return invoke<CatalogJob[]>("list_interrupted_jobs");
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
