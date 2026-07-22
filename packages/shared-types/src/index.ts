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
  diffusion_models_path: string;
  auto_start: boolean;
}

export interface AceStepSettings {
  server_url: string;
  root_path: string;
}

export interface ImageGenerationPreferences {
  project_id: string;
  model_source: "diffusion_model" | "checkpoint";
  diffusion_model: string;
  turbo_model: string;
  upscale_model: string;
  checkpoint: string;
  text_encoder: string;
  vae_model: string;
  prompt: string;
  negative_prompt: string;
  seed: number;
  width: number;
  height: number;
  steps: number;
  cfg: number;
  sampler_name: string;
  scheduler: string;
}

export interface VideoGenerationPreferences {
  project_id: string;
  mode: "t2v" | "i2v" | "ia2v";
  prompt: string;
  checkpoint: string;
  text_encoder: string;
  vae_model: string;
  lora_model: string;
  upscale_model: string;
  negative_prompt: string;
  source_image_path: string;
  source_audio_path: string;
  duration_seconds: number;
  width: number;
  height: number;
  fps: number;
  seed: number;
  output_format: "mp4" | "webm";
  camera_intensity: "none" | "subtle" | "normal" | "dynamic";
  motion_intensity: "low" | "medium" | "high";
  identity_preservation: "standard" | "strong";
}

export interface MusicGenerationPreferences {
  project_id: string;
  model: string;
  style_prompt: string;
  lyrics: string;
  instrumental: boolean;
  duration_seconds: number;
  language: "ja" | "en" | "auto";
  seed: number;
  quality_preset: "draft" | "balanced" | "high";
  candidate_count: number;
  output_format: "wav" | "mp3";
}

export interface Model3dGenerationPreferences {
  project_id: string;
  model: string;
  source_image_path: string;
  quality_preset: "draft" | "standard" | "high";
  simplification: "none" | "medium" | "strong";
  seed: number;
  output_format: "glb";
}

export interface GenerationPreferences {
  image: ImageGenerationPreferences;
  video: VideoGenerationPreferences;
  music: MusicGenerationPreferences;
  model3d: Model3dGenerationPreferences;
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
  ace_step: AceStepSettings;
  generation_preferences: GenerationPreferences;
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
  diffusion_models: string[];
  checkpoints: string[];
  text_encoders: string[];
  vae_models: string[];
  upscale_models: string[];
  samplers: string[];
  schedulers: string[];
  required_nodes: string[];
  missing_nodes: string[];
  technical_details?: string;
}

export interface ComfyUpscaleOptions {
  ok: boolean;
  title: string;
  message: string;
  models: string[];
  required_nodes: string[];
  missing_nodes: string[];
  detected_nodes: string[];
  technical_details?: string;
}

export interface ComfyVideoGenerationOptions {
  ok: boolean;
  title: string;
  message: string;
  checkpoints: string[];
  text_encoders: string[];
  vae_models: string[];
  loras: string[];
  upscale_models: string[];
  required_nodes: string[];
  missing_nodes: string[];
  detected_nodes: string[];
  technical_details?: string;
}

export type ComfyImageModelSource = "diffusion_model" | "checkpoint";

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

export interface LocalFilePreviewRequest {
  path: string;
  kind?: "image" | "audio" | null;
}

export interface LocalFilePreviewResult {
  ok: boolean;
  title: string;
  message: string;
  path: string;
  mime_type?: string | null;
  data_url?: string | null;
  technical_details?: string | null;
}

export interface StageBrowserSourceImageRequest {
  filename: string;
  data_url: string;
}

export interface StagedBrowserSourceImageResult {
  path: string;
}

export interface StageBrowserSourceAudioRequest {
  filename: string;
  data_url: string;
}

export interface StagedBrowserSourceAudioResult {
  path: string;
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

export interface RenameProjectRequest {
  project_id: string;
  name: string;
}

export interface DuplicateProjectRequest {
  project_id: string;
  name: string;
}

export interface SetProjectArchivedRequest {
  project_id: string;
  archived: boolean;
}

export interface ExportProjectRequest {
  project_id: string;
  destination_parent_path: string;
}

export interface ProjectExportResult {
  ok: boolean;
  project_id: string;
  export_path: string;
  file_count: number;
  total_bytes: number;
}

export interface ImportProjectRequest {
  source_directory_path: string;
}

export interface ProjectImportResult {
  ok: boolean;
  project: ProjectSummary;
  imported_output_count: number;
}

export interface ImportProjectAssetsRequest {
  project_id: string;
  source_paths: string[];
}

export interface CatalogSourceAsset {
  id: string;
  project_id: string;
  kind: "image" | "audio" | "video" | "3d";
  original_name: string;
  relative_path: string;
  sha256: string;
  bytes: number;
  created_at: string;
}

export interface ImportProjectAssetsResult {
  ok: boolean;
  project_id: string;
  assets: CatalogSourceAsset[];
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

export interface RecoverInterruptedJobsResult {
  recovered_jobs: CatalogJob[];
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

export interface CatalogOutputArtifact {
  id: string;
  job_id: string;
  project_id: string;
  project_name: string;
  project_directory_path: string;
  kind: string;
  relative_path: string;
  sha256?: string | null;
  created_at: string;
  job_status: string;
  plugin_id: string;
  capability: string;
  accepted_prompt: string;
}

export interface GalleryOutputRecord {
  artifact: CatalogOutputArtifact;
  absolute_path?: string | null;
  filename: string;
  file_exists: boolean;
}

export interface GenerateComfyCheckpointImageRequest {
  server_url: string;
  project_id: string;
  model_source?: ComfyImageModelSource | null;
  diffusion_model?: string | null;
  checkpoint?: string | null;
  text_encoder?: string | null;
  vae_model?: string | null;
  prompt: string;
  negative_prompt?: string | null;
  seed: number;
  width: number;
  height: number;
  steps: number;
  cfg: number;
  sampler_name: string;
  scheduler: string;
  turbo_model?: string | null;
  upscale_model?: string | null;
  upscale_megapixels?: number | null;
  turbo_steps?: number | null;
  turbo_denoise?: number | null;
}

export interface GenerateComfyUpscaleRequest {
  server_url: string;
  project_id: string;
  model: string;
  source_image_path: string;
  scale: 2 | 4;
  output_format: "png";
}

export interface GeneratedImageOutput {
  artifact: OutputArtifactRecord;
  source: ComfyOutputReference;
  absolute_path: string;
}

export interface DownloadProjectOutputRequest {
  source_path: string;
}

export interface DownloadProjectOutputResult {
  ok: boolean;
  title: string;
  message: string;
  destination_path: string;
}

export interface DeleteProjectOutputRequest {
  artifact_id: string;
}

export interface DeleteProjectOutputResult {
  ok: boolean;
  title: string;
  message: string;
  artifact_id: string;
  file_deleted: boolean;
}

export interface GeneratedVideoOutput {
  artifact: OutputArtifactRecord;
  source: ComfyOutputReference;
  absolute_path: string;
}

export interface GeneratedMusicOutput {
  artifact: OutputArtifactRecord;
  absolute_path: string;
  filename: string;
  duration_seconds: number;
  sample_rate: number;
}

export interface GeneratedModel3dOutput {
  artifact: OutputArtifactRecord;
  absolute_path: string;
  filename: string;
  triangle_count: number;
  source_image_sha256?: string | null;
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

export interface GenerateComfyUpscaleResult {
  ok: boolean;
  title: string;
  message: string;
  job: CatalogJob;
  prompt_id?: string | null;
  outputs: GeneratedImageOutput[];
  technical_details?: string | null;
}

export interface GenerateComfyLtxVideoRequest {
  server_url: string;
  project_id: string;
  mode: "t2v" | "i2v" | "ia2v";
  checkpoint: string;
  text_encoder: string;
  lora_model?: string | null;
  upscale_model?: string | null;
  prompt: string;
  negative_prompt?: string | null;
  source_image_path?: string | null;
  source_audio_path?: string | null;
  seed: number;
  width: number;
  height: number;
  duration_seconds: number;
  fps: number;
  output_format: "mp4" | "webm";
  camera_intensity?: string | null;
  motion_intensity?: string | null;
  identity_preservation?: string | null;
}

export interface GenerateComfyLtxVideoResult {
  ok: boolean;
  title: string;
  message: string;
  job: CatalogJob;
  prompt_id?: string | null;
  outputs: GeneratedVideoOutput[];
  technical_details?: string | null;
}

export interface GenerateAceStepMusicRequest {
  server_url: string;
  project_id: string;
  model?: string | null;
  style_prompt: string;
  lyrics?: string | null;
  instrumental: boolean;
  duration_seconds: number;
  language: "ja" | "en" | "auto";
  seed: number;
  quality_preset: "draft" | "balanced" | "high";
  candidate_count: number;
  output_format: "wav" | "mp3";
}

export interface GenerateComfyAceStepMusicRequest {
  server_url: string;
  project_id: string;
  checkpoint: string;
  style_prompt: string;
  lyrics?: string | null;
  instrumental: boolean;
  duration_seconds: number;
  language: "ja" | "en" | "auto";
  seed: number;
  quality_preset: "draft" | "balanced" | "high";
  candidate_count: number;
  output_format: "mp3";
}

export interface AceStepMusicOptions {
  ok: boolean;
  title: string;
  message: string;
  server_url: string;
  models: string[];
  default_model?: string | null;
  technical_details?: string | null;
}

export interface ComfyAceStepMusicOptions {
  ok: boolean;
  title: string;
  message: string;
  checkpoints: string[];
  required_nodes: string[];
  missing_nodes: string[];
  technical_details?: string | null;
}

export interface ComfyHunyuan3dOptions {
  ok: boolean;
  title: string;
  message: string;
  checkpoints: string[];
  required_nodes: string[];
  missing_nodes: string[];
  technical_details?: string | null;
}

export interface AceStepConnectionResult {
  ok: boolean;
  title: string;
  message: string;
  server_url: string;
  elapsed_ms: number;
  service?: string | null;
  version?: string | null;
  technical_details?: string | null;
}

export type AceStepProcessState = "ready" | "starting" | "stopped" | "failed";

export interface AceStepProcessStatus {
  ok: boolean;
  state: AceStepProcessState;
  title: string;
  message: string;
  server_url: string;
  managed: boolean;
  process_id?: number | null;
  root_path?: string | null;
  log_path?: string | null;
  technical_details?: string | null;
}

export interface GenerateAceStepMusicResult {
  ok: boolean;
  title: string;
  message: string;
  job: CatalogJob;
  outputs: GeneratedMusicOutput[];
  adapter_mode:
    "local_smoke" | "ace_step_api" | "ace_step_process" | "comfyui_workflow";
  technical_details?: string | null;
}

export interface GenerateHunyuan3dModelRequest {
  project_id: string;
  source_image_path: string;
  prompt?: string | null;
  remove_background: boolean;
  quality_preset: "draft" | "standard" | "high";
  simplification: "none" | "medium" | "strong";
  seed: number;
  output_format: "glb";
}

export interface GenerateComfyHunyuan3dModelRequest {
  server_url: string;
  project_id: string;
  checkpoint: string;
  source_image_path: string;
  quality_preset: "draft" | "standard" | "high";
  simplification: "none" | "medium" | "strong";
  seed: number;
  output_format: "glb";
}

export interface GenerateHunyuan3dModelResult {
  ok: boolean;
  title: string;
  message: string;
  job: CatalogJob;
  outputs: GeneratedModel3dOutput[];
  adapter_mode: "local_smoke" | "hunyuan3d_process" | "comfyui_workflow";
  technical_details?: string | null;
}

export interface ComfyImageGenerationProgressEvent {
  job_id: string;
  prompt_id?: string | null;
  stage: string;
  progress: number;
  message: string;
}

export type ComfyVideoGenerationProgressEvent =
  ComfyImageGenerationProgressEvent;

export type CreatorGenerationProgressEvent = ComfyImageGenerationProgressEvent;

export const DEFAULT_COMFY_URL = "http://127.0.0.1:8188";
export const DEFAULT_ACE_STEP_URL = "http://127.0.0.1:8001";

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
    diffusion_models_path: "",
    auto_start: false,
  },
  ace_step: {
    server_url: DEFAULT_ACE_STEP_URL,
    root_path: "",
  },
  generation_preferences: {
    image: {
      project_id: "",
      model_source: "diffusion_model",
      diffusion_model: "",
      turbo_model: "",
      upscale_model: "",
      checkpoint: "",
      text_encoder: "",
      vae_model: "",
      prompt:
        "A calm creator studio desk, soft morning light, detailed illustration",
      negative_prompt: "blurry, low quality, distorted",
      seed: -1,
      width: 1024,
      height: 1024,
      steps: 30,
      cfg: 4,
      sampler_name: "res_multistep",
      scheduler: "simple",
    },
    video: {
      project_id: "",
      mode: "t2v",
      prompt:
        "A calm cinematic creator studio scene, slow camera push-in, soft practical lights, gentle motion.",
      checkpoint: "",
      text_encoder: "",
      vae_model: "",
      lora_model: "",
      upscale_model: "",
      negative_prompt:
        "blurry, low quality, still frame, frames, watermark, overlay, titles, has blurbox, has subtitles, flickering, morphing, distorted face, unnatural movement",
      source_image_path: "",
      source_audio_path: "",
      duration_seconds: 5,
      width: 1920,
      height: 1080,
      fps: 24,
      seed: -1,
      output_format: "mp4",
      camera_intensity: "subtle",
      motion_intensity: "medium",
      identity_preservation: "standard",
    },
    music: {
      project_id: "",
      model: "",
      style_prompt:
        "Warm cinematic pop instrumental, gentle piano, soft synth pad, hopeful mood",
      lyrics: "",
      instrumental: true,
      duration_seconds: 30,
      language: "auto",
      seed: -1,
      quality_preset: "draft",
      candidate_count: 1,
      output_format: "wav",
    },
    model3d: {
      project_id: "",
      model: "",
      source_image_path: "",
      quality_preset: "standard",
      simplification: "medium",
      seed: -1,
      output_format: "glb",
    },
  },
  ui: {
    active_view: "home",
  },
});
