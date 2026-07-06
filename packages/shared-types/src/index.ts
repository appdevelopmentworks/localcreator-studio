export const PROMPT_ENHANCER_MODES = [
  "off",
  "translate",
  "enhance",
  "strict_preserve",
] as const;

export type PromptEnhancerMode = (typeof PROMPT_ENHANCER_MODES)[number];

export const PROMPT_PROFILE_IDS = [
  "z-image",
  "flux-2",
  "ltx-2.3-t2v",
  "ltx-2.3-i2v",
  "ltx-2.3-ia2v",
  "ace-step-1.5",
  "hunyuan3d",
] as const;

export type PromptProfileId = (typeof PROMPT_PROFILE_IDS)[number];

export const PROMPT_PROVIDER_IDS = ["mock", "openrouter", "groq"] as const;
export type PromptProviderId = (typeof PROMPT_PROVIDER_IDS)[number];

export type PluginCategory =
  "image" | "video" | "audio" | "music" | "3d" | "utility";

export type PluginStatus =
  | "available"
  | "not_configured"
  | "missing_engine"
  | "missing_model"
  | "disabled"
  | "invalid_manifest";

export interface PromptEnhancementResult {
  schema_version: 1;
  detected_language: string;
  faithful_translation: string;
  enhanced_prompt: string;
  negative_prompt?: string;
  preserved_literals: string[];
  warnings: string[];
  profile_id: PromptProfileId | string;
  profile_version: string;
  confidence?: number;
}

export interface PromptEnhancementRequest {
  mode: PromptEnhancerMode;
  profile_id: PromptProfileId;
  original_prompt: string;
  input_language: "ja" | "en" | "auto";
  protected_literals: string[];
  provider: PromptProviderId;
  model_id: string;
}

export interface ComfyUiSettings {
  root_path: string;
  server_url: string;
  input_path: string;
  output_path: string;
  auto_start: boolean;
}

export interface AppConfig {
  schema_version: 1;
  language: "ja" | "en";
  appearance: "system" | "light" | "dark";
  prompt_enhancer: {
    enabled: boolean;
    provider: "openrouter" | "groq";
    model: string | null;
    mode: Exclude<PromptEnhancerMode, never>;
    secret_present: boolean;
  };
  engine_profiles: Array<Record<string, unknown>>;
  comfy_ui: ComfyUiSettings;
  ui: {
    active_view: string;
  };
}

export interface TauriErrorEnvelope {
  code: string;
  message: string;
  details?: string;
}

export interface ComfyConnectionResult {
  ok: boolean;
  status:
    | "connected"
    | "timeout"
    | "connection_refused"
    | "invalid_url"
    | "unexpected_response"
    | "http_error";
  title: string;
  message: string;
  technical_details?: string;
  server_url: string;
  elapsed_ms: number;
}

export interface ComfyObjectInfoInspection {
  ok: boolean;
  title: string;
  message: string;
  node_count: number;
  required_nodes: string[];
  missing_nodes: string[];
  sample_nodes: string[];
  technical_details?: string;
}

export interface ComfyQueueInspection {
  ok: boolean;
  title: string;
  message: string;
  running_count: number;
  pending_count: number;
  technical_details?: string;
}

export interface ComfyRuntimeInspectionResult {
  ok: boolean;
  server_url: string;
  elapsed_ms: number;
  connection: ComfyConnectionResult;
  object_info: ComfyObjectInfoInspection;
  queue: ComfyQueueInspection;
}

export interface ComfyPromptSubmitResult {
  ok: boolean;
  title: string;
  message: string;
  prompt_id?: string | null;
  client_id: string;
  server_url: string;
  elapsed_ms: number;
  node_errors?: unknown;
  technical_details?: string;
}

export interface ComfyOutputReference {
  node_id: string;
  kind: string;
  filename: string;
  subfolder: string;
  output_type: string;
}

export interface ComfyHistoryResult {
  ok: boolean;
  title: string;
  message: string;
  prompt_id: string;
  outputs: ComfyOutputReference[];
  raw_output_count: number;
  technical_details?: string;
}

export interface ComfyInterruptResult {
  ok: boolean;
  title: string;
  message: string;
  server_url: string;
  elapsed_ms: number;
  technical_details?: string;
}

export interface ComfyImageGenerationOptions {
  ok: boolean;
  title: string;
  message: string;
  checkpoints: string[];
  samplers: string[];
  schedulers: string[];
  required_nodes: string[];
  missing_nodes: string[];
  technical_details?: string;
}

export interface SubmitComfyWorkflowRequest {
  server_url: string;
  workflow: unknown;
  job_id?: string | null;
  client_id?: string | null;
}

export interface CollectComfyHistoryRequest {
  server_url: string;
  prompt_id: string;
  job_id?: string | null;
}

export interface InterruptComfyRequest {
  server_url: string;
  job_id?: string | null;
}

export interface CreateProjectRequest {
  name: string;
}

export interface ProjectManifest {
  schema_version: 1;
  id: string;
  name: string;
  created_at: string;
  updated_at: string;
  default_prompt_provider?: string | null;
  default_prompt_model?: string | null;
  settings?: Record<string, unknown>;
}

export interface ProjectSummary {
  manifest: ProjectManifest;
  directory_path: string;
  project_file_path: string;
}

export interface CatalogProject {
  id: string;
  name: string;
  directory_path: string;
  project_file_path: string;
  created_at: string;
  updated_at: string;
  archived_at?: string | null;
}

export const GENERATION_JOB_STATES = [
  "draft",
  "validating",
  "enhancing_prompt",
  "queued",
  "starting_engine",
  "running",
  "finalizing",
  "completed",
  "cancel_requested",
  "cancelled",
  "failed",
  "interrupted",
] as const;

export type GenerationJobState = (typeof GENERATION_JOB_STATES)[number];

export type GenerationJobType = "image" | "video" | "music" | "3d" | "utility";

export type NormalizedJobErrorCode =
  | "ENGINE_UNAVAILABLE"
  | "MODEL_MISSING"
  | "NODE_MISSING"
  | "OUT_OF_MEMORY"
  | "INVALID_WORKFLOW"
  | "INPUT_UNREADABLE"
  | "RATE_LIMITED"
  | "AUTH_FAILED"
  | "CANCEL_FAILED"
  | "OUTPUT_MISSING"
  | "MOCK_FAILURE";

export interface NormalizedJobError {
  code: NormalizedJobErrorCode;
  title: string;
  message: string;
  technical_details?: string;
}

export interface OutputArtifact {
  id: string;
  kind: GenerationJobType;
  relative_path: string;
  sha256?: string;
}

export interface GenerationJob {
  id: string;
  project_id: string;
  job_type: GenerationJobType;
  plugin_id: string;
  plugin_version: string;
  capability: string;
  original_prompt: string;
  accepted_prompt: string;
  seed: number | null;
  settings: Record<string, unknown>;
  status: GenerationJobState;
  progress: number;
  attempt: number;
  correlation_id: string;
  created_at: string;
  updated_at: string;
  queued_at?: string;
  started_at?: string;
  completed_at?: string;
  cancelled_at?: string;
  failed_at?: string;
  error?: NormalizedJobError;
  outputs: OutputArtifact[];
}

export interface CatalogJob {
  id: string;
  project_id: string;
  job_type: string;
  plugin_id: string;
  plugin_version: string;
  capability: string;
  original_prompt: string;
  accepted_prompt: string;
  seed?: number | null;
  settings: Record<string, unknown>;
  status: string;
  progress: number;
  attempt: number;
  correlation_id: string;
  comfy_prompt_id?: string | null;
  created_at: string;
  updated_at: string;
  queued_at?: string | null;
  started_at?: string | null;
  completed_at?: string | null;
  cancelled_at?: string | null;
  failed_at?: string | null;
  error?: unknown;
}

export interface CreateCatalogJob {
  project_id: string;
  job_type: string;
  plugin_id: string;
  plugin_version: string;
  capability: string;
  original_prompt: string;
  accepted_prompt: string;
  seed?: number | null;
  settings: Record<string, unknown>;
}

export interface UpdateCatalogJobStatus {
  job_id: string;
  status: string;
  progress: number;
  comfy_prompt_id?: string | null;
  error?: unknown;
}

export interface RegisterOutputArtifact {
  job_id: string;
  project_id: string;
  kind: string;
  relative_path: string;
  sha256?: string | null;
}

export interface OutputArtifactRecord {
  id: string;
  job_id: string;
  project_id: string;
  kind: string;
  relative_path: string;
  sha256?: string | null;
  created_at: string;
}

export interface GenerateComfyCheckpointImageRequest {
  server_url: string;
  project_id: string;
  checkpoint: string;
  prompt: string;
  negative_prompt?: string | null;
  seed: number;
  width: number;
  height: number;
  steps: number;
  cfg: number;
  sampler_name: string;
  scheduler: string;
}

export interface GeneratedImageOutput {
  artifact: OutputArtifactRecord;
  source: ComfyOutputReference;
  absolute_path: string;
}

export interface GenerateComfyCheckpointImageResult {
  ok: boolean;
  title: string;
  message: string;
  job: CatalogJob;
  prompt_id?: string | null;
  outputs: GeneratedImageOutput[];
  technical_details?: string | null;
}

export const DEFAULT_COMFY_URL = "http://127.0.0.1:8188";

export const defaultAppConfig = (): AppConfig => ({
  schema_version: 1,
  language: "ja",
  appearance: "system",
  prompt_enhancer: {
    enabled: false,
    provider: "openrouter",
    model: null,
    mode: "enhance",
    secret_present: false,
  },
  engine_profiles: [],
  comfy_ui: {
    root_path: "",
    server_url: DEFAULT_COMFY_URL,
    input_path: "",
    output_path: "",
    auto_start: false,
  },
  ui: {
    active_view: "home",
  },
});
