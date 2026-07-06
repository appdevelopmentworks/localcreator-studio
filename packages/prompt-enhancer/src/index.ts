import Ajv2020 from "ajv/dist/2020";

import {
  PROMPT_ENHANCER_MODES,
  PROMPT_PROFILE_IDS,
  type PromptEnhancementRequest,
  type PromptEnhancementResult,
  type PromptEnhancerMode,
  type PromptProfileId,
  type PromptProviderId,
} from "@localcreator/shared-types";
import promptEnhancementSchema from "../../../docs/schemas/prompt-enhancement.schema.json" assert { type: "json" };

export interface PromptProfile {
  id: PromptProfileId;
  version: string;
  label: string;
  defaultMode: PromptEnhancerMode;
  target: "image" | "video" | "music" | "3d";
  guidance: string;
}

export interface ProviderModelRef {
  provider_id: Exclude<PromptProviderId, "mock">;
  model_id: string;
}

export interface SecretStore {
  save(
    providerId: Exclude<PromptProviderId, "mock">,
    value: string,
  ): Promise<void>;
  get(providerId: Exclude<PromptProviderId, "mock">): Promise<string | null>;
  delete(providerId: Exclude<PromptProviderId, "mock">): Promise<void>;
  exists(providerId: Exclude<PromptProviderId, "mock">): Promise<boolean>;
  mask(providerId: Exclude<PromptProviderId, "mock">): Promise<string | null>;
}

export type PromptProviderErrorCode =
  | "AUTH_FAILED"
  | "RATE_LIMITED"
  | "TIMEOUT"
  | "INVALID_RESPONSE"
  | "UNIMPLEMENTED"
  | "UNKNOWN";

export class PromptProviderError extends Error {
  readonly code: PromptProviderErrorCode;
  readonly safeDetails?: string;

  constructor(
    code: PromptProviderErrorCode,
    message: string,
    safeDetails?: string,
  ) {
    super(message);
    this.name = "PromptProviderError";
    this.code = code;
    this.safeDetails = safeDetails;
  }
}

export interface PromptProviderAdapter {
  readonly providerId: PromptProviderId;
  enhance(
    request: PromptEnhancementRequest,
    options?: ProviderCallOptions,
  ): Promise<PromptEnhancementResult>;
}

export interface ProviderCallOptions {
  timeoutMs: number;
  retryCount: number;
  structuredOutput: boolean;
  signal?: AbortSignal;
}

export interface ProviderRuntimeConfig {
  providerId: Exclude<PromptProviderId, "mock">;
  modelId: string;
  timeoutMs: number;
  retryCount: number;
  secretStore: SecretStore;
}

export const promptProfiles: PromptProfile[] = [
  {
    id: "z-image",
    version: "1.0.0",
    label: "Z-Image",
    defaultMode: "enhance",
    target: "image",
    guidance:
      "Keep important subject and composition details first for image generation.",
  },
  {
    id: "flux-2",
    version: "1.0.0",
    label: "FLUX.2",
    defaultMode: "enhance",
    target: "image",
    guidance:
      "Order subject, action, style, environment, and lighting with concise wording.",
  },
  {
    id: "ltx-2.3-t2v",
    version: "1.0.0",
    label: "LTX-2.3 T2V",
    defaultMode: "enhance",
    target: "video",
    guidance:
      "Describe scene, subject action, camera movement, lighting, ambience, and continuity.",
  },
  {
    id: "ltx-2.3-i2v",
    version: "1.0.0",
    label: "LTX-2.3 I2V",
    defaultMode: "strict_preserve",
    target: "video",
    guidance:
      "Focus on motion, expression changes, environmental motion, camera, and audio.",
  },
  {
    id: "ltx-2.3-ia2v",
    version: "1.0.0",
    label: "LTX-2.3 IA2V",
    defaultMode: "strict_preserve",
    target: "video",
    guidance:
      "Keep prompts short and align motion with audio timing and restrained camera behavior.",
  },
  {
    id: "ace-step-1.5",
    version: "1.0.0",
    label: "ACE-Step 1.5",
    defaultMode: "translate",
    target: "music",
    guidance:
      "Keep lyrics, genre, mood, language, and duration constraints explicit.",
  },
  {
    id: "hunyuan3d",
    version: "1.0.0",
    label: "Hunyuan3D",
    defaultMode: "translate",
    target: "3d",
    guidance:
      "Preserve object identity, material, silhouette, and geometry-relevant details.",
  },
];

const ajv = new Ajv2020({ allErrors: true, strict: false });
const validateResultSchema = ajv.compile(promptEnhancementSchema);

export function getPromptProfile(profileId: PromptProfileId): PromptProfile {
  const profile = promptProfiles.find(
    (candidate) => candidate.id === profileId,
  );
  if (profile === undefined) {
    throw new PromptProviderError(
      "INVALID_RESPONSE",
      `Unknown prompt profile: ${profileId}`,
    );
  }
  return profile;
}

export function isPromptEnhancerMode(
  value: string,
): value is PromptEnhancerMode {
  return PROMPT_ENHANCER_MODES.includes(value as PromptEnhancerMode);
}

export function isPromptProfileId(value: string): value is PromptProfileId {
  return PROMPT_PROFILE_IDS.includes(value as PromptProfileId);
}

export function validatePromptEnhancementResult(
  result: PromptEnhancementResult,
): PromptEnhancementResult {
  if (!validateResultSchema(result)) {
    const details = (validateResultSchema.errors ?? [])
      .map(
        (error) =>
          `${error.instancePath || "/"} ${error.message ?? "is invalid"}`,
      )
      .join("; ");
    throw new PromptProviderError(
      "INVALID_RESPONSE",
      "Prompt Enhancer returned invalid structured output.",
      details,
    );
  }

  return result;
}

export class MockPromptProvider implements PromptProviderAdapter {
  readonly providerId = "mock" as const;

  async enhance(
    request: PromptEnhancementRequest,
  ): Promise<PromptEnhancementResult> {
    const profile = getPromptProfile(request.profile_id);
    const faithful = translateMock(request.original_prompt);
    const enhanced = enhanceMock(faithful, request.mode, profile);
    const result: PromptEnhancementResult = {
      schema_version: 1,
      detected_language:
        request.input_language === "auto"
          ? detectLanguage(request.original_prompt)
          : request.input_language,
      faithful_translation:
        request.mode === "off" ? request.original_prompt : faithful,
      enhanced_prompt:
        request.mode === "off" ? request.original_prompt : enhanced,
      negative_prompt:
        request.mode === "enhance"
          ? "low quality, distorted anatomy, unreadable text"
          : undefined,
      preserved_literals: request.protected_literals,
      warnings: [
        "Mock provider result only. No external API call was made.",
        request.mode === "strict_preserve"
          ? "Strict Preserve mode avoided adding new story facts."
          : "Review wording before using it for generation.",
      ],
      profile_id: profile.id,
      profile_version: profile.version,
      confidence: 0.72,
    };

    return validatePromptEnhancementResult(result);
  }
}

export class UnimplementedPromptProvider implements PromptProviderAdapter {
  readonly providerId: Exclude<PromptProviderId, "mock">;
  readonly config: ProviderRuntimeConfig;

  constructor(config: ProviderRuntimeConfig) {
    this.providerId = config.providerId;
    this.config = config;
  }

  async enhance(): Promise<PromptEnhancementResult> {
    throw new PromptProviderError(
      "UNIMPLEMENTED",
      `${this.providerId} adapter is intentionally not implemented in the foundation slice.`,
      "Exact provider endpoint behavior and release model recommendations must be confirmed before live calls.",
    );
  }
}

export class EnvironmentSecretStore implements SecretStore {
  async save(): Promise<void> {
    throw new PromptProviderError(
      "UNIMPLEMENTED",
      "Saving API keys requires the Tauri Stronghold boundary and is not enabled in this foundation slice.",
    );
  }

  async get(
    providerId: Exclude<PromptProviderId, "mock">,
  ): Promise<string | null> {
    const envName =
      providerId === "openrouter" ? "OPENROUTER_API_KEY" : "GROQ_API_KEY";
    const value =
      typeof process === "undefined" ? undefined : process.env[envName];
    return value && value.length > 0 ? value : null;
  }

  async delete(): Promise<void> {
    throw new PromptProviderError(
      "UNIMPLEMENTED",
      "Deleting API keys requires the Tauri Stronghold boundary and is not enabled in this foundation slice.",
    );
  }

  async exists(
    providerId: Exclude<PromptProviderId, "mock">,
  ): Promise<boolean> {
    return (await this.get(providerId)) !== null;
  }

  async mask(
    providerId: Exclude<PromptProviderId, "mock">,
  ): Promise<string | null> {
    const value = await this.get(providerId);
    return value === null ? null : maskSecret(value);
  }
}

export function createProviderAdapter(
  config: ProviderRuntimeConfig | { providerId: "mock" },
): PromptProviderAdapter {
  if (config.providerId === "mock") {
    return new MockPromptProvider();
  }

  return new UnimplementedPromptProvider(config);
}

export function maskSecret(value: string): string {
  if (value.length <= 8) {
    return "****";
  }

  return `${value.slice(0, 4)}...${value.slice(-4)}`;
}

export function redactSecrets(input: string): string {
  return input
    .replace(
      /Authorization:\s*Bearer\s+[^\s]+/gi,
      "Authorization: Bearer [REDACTED]",
    )
    .replace(/(OPENROUTER_API_KEY|GROQ_API_KEY)=([^\s]+)/g, "$1=[REDACTED]")
    .replace(/sk-or-v1-[A-Za-z0-9_-]+/g, "[REDACTED_OPENROUTER_KEY]")
    .replace(/gsk_[A-Za-z0-9_-]+/g, "[REDACTED_GROQ_KEY]");
}

function detectLanguage(value: string): "ja" | "en" {
  return /[ぁ-んァ-ン一-龯]/.test(value) ? "ja" : "en";
}

function translateMock(value: string): string {
  if (
    value.includes("雨の東京で女性がゆっくり振り返り、カメラが少しだけ近づく")
  ) {
    return "In rainy Tokyo, a woman slowly turns around as the camera moves slightly closer.";
  }

  if (detectLanguage(value) === "ja") {
    return "Faithful mock English translation of the Japanese prompt.";
  }

  return value;
}

function enhanceMock(
  faithful: string,
  mode: PromptEnhancerMode,
  profile: PromptProfile,
): string {
  if (mode === "translate") {
    return faithful;
  }

  if (mode === "strict_preserve") {
    return `${faithful} Preserve the described subject, timing, and camera movement without adding new actions.`;
  }

  if (profile.id.startsWith("ltx-2.3")) {
    return `${faithful} A restrained cinematic shot emphasizes wet city reflections, subtle facial emotion, and a gentle forward camera move while maintaining natural motion continuity.`;
  }

  return `${faithful} Clear subject focus, atmospheric rain reflections, natural lighting, and composition optimized for ${profile.label}.`;
}
