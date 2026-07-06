import Ajv2020 from "ajv/dist/2020";
import yaml from "js-yaml";
import semver from "semver";

import type {
  ComfyRuntimeInspectionResult,
  PluginCategory,
  PluginStatus,
} from "@localcreator/shared-types";
import pluginManifestSchema from "../../../docs/schemas/plugin-manifest.schema.json" assert { type: "json" };

export type PluginEngineType =
  "comfy_workflow" | "rest_engine" | "process_engine";

export interface PluginManifest {
  schema_version: 1;
  id: string;
  name: string;
  version: string;
  publisher: string;
  category: PluginCategory;
  engine: {
    type: PluginEngineType;
    [key: string]: unknown;
  };
  capabilities: string[];
  inputs: Array<Record<string, unknown>>;
  outputs: Array<Record<string, unknown>>;
  ui_schema: string | Record<string, unknown>;
  requirements: Record<string, unknown>;
  permissions: Record<string, unknown>;
  license: {
    id: string;
    source: string;
    [key: string]: unknown;
  };
  compatibility: Record<string, unknown>;
  health_check: Record<string, unknown>;
}

export interface PluginSource {
  path: string;
  content: string;
}

export interface LoadedPlugin {
  manifest: PluginManifest;
  path: string;
  status: PluginStatus;
  errors: string[];
}

export interface InvalidPlugin {
  id?: string;
  path: string;
  status: "invalid_manifest";
  errors: string[];
}

export interface PluginRegistryResult {
  valid: LoadedPlugin[];
  invalid: InvalidPlugin[];
}

export type PluginPreflightStatus =
  | "missing_engine"
  | "missing_node"
  | "pending_model_validation"
  | "ready_for_workflow_validation"
  | "non_comfy_engine";

export interface PluginPreflightSummary {
  status: PluginPreflightStatus;
  title: string;
  message: string;
  missing_nodes: string[];
  pending_models: string[];
}

const ajv = new Ajv2020({ allErrors: true, strict: false });
const validateSchema = ajv.compile(pluginManifestSchema);

const documentedRequiredFields = [
  "ui_schema",
  "requirements",
  "health_check",
] as const;
const allowedCategories = new Set<PluginCategory>([
  "image",
  "video",
  "audio",
  "music",
  "3d",
  "utility",
]);

export function parseManifest(source: PluginSource): unknown {
  if (source.path.endsWith(".json")) {
    return JSON.parse(source.content) as unknown;
  }

  if (source.path.endsWith(".yaml") || source.path.endsWith(".yml")) {
    return yaml.load(source.content) as unknown;
  }

  throw new Error(
    "Unsupported plugin manifest format. Use JSON, YAML, or YML.",
  );
}

export function validateManifest(
  source: PluginSource,
): LoadedPlugin | InvalidPlugin {
  let parsed: unknown;

  try {
    parsed = parseManifest(source);
  } catch (error) {
    return invalid(source.path, undefined, [
      `Manifest could not be parsed: ${messageFrom(error)}`,
    ]);
  }

  const errors: string[] = [];
  const schemaOk = validateSchema(parsed);
  if (!schemaOk) {
    errors.push(
      ...(validateSchema.errors ?? []).map((error) => {
        const path = error.instancePath || "/";
        return `${path} ${error.message ?? "is invalid"}`;
      }),
    );
  }

  const candidate = parsed as Partial<PluginManifest>;
  for (const field of documentedRequiredFields) {
    if (candidate[field] === undefined) {
      errors.push(`/${field} is required by docs/06_PLUGIN_SPECIFICATION.md`);
    }
  }

  if (
    typeof candidate.id === "string" &&
    candidate.id.trim() !== candidate.id
  ) {
    errors.push("/id must not include leading or trailing whitespace");
  }

  if (
    typeof candidate.version !== "string" ||
    semver.valid(candidate.version) === null
  ) {
    errors.push("/version must be a valid semantic version");
  }

  if (
    candidate.category !== undefined &&
    !allowedCategories.has(candidate.category as PluginCategory)
  ) {
    errors.push("/category is not a supported LocalCreator plugin category");
  }

  if (errors.length > 0) {
    return invalid(
      source.path,
      typeof candidate.id === "string" ? candidate.id : undefined,
      errors,
    );
  }

  return {
    manifest: candidate as PluginManifest,
    path: source.path,
    status: deriveInitialStatus(candidate as PluginManifest),
    errors: [],
  };
}

export function loadPluginRegistry(
  sources: PluginSource[],
): PluginRegistryResult {
  const valid: LoadedPlugin[] = [];
  const invalidPlugins: InvalidPlugin[] = [];
  const seen = new Map<string, string>();

  for (const source of sources) {
    const result = validateManifest(source);

    if ("manifest" in result) {
      const previousPath = seen.get(result.manifest.id);
      if (previousPath !== undefined) {
        invalidPlugins.push(
          invalid(source.path, result.manifest.id, [
            `Duplicate plugin id '${result.manifest.id}' also found in ${previousPath}`,
          ]),
        );
        continue;
      }

      seen.set(result.manifest.id, source.path);
      valid.push(result);
    } else {
      invalidPlugins.push(result);
    }
  }

  return { valid, invalid: invalidPlugins };
}

export function summarizePluginPreflight(
  manifest: PluginManifest,
  inspection: ComfyRuntimeInspectionResult | null,
): PluginPreflightSummary {
  if (manifest.engine.type !== "comfy_workflow") {
    return {
      status: "non_comfy_engine",
      title: "Separate engine required",
      message: "This plugin does not use the ComfyUI workflow adapter.",
      missing_nodes: [],
      pending_models: [],
    };
  }

  if (inspection === null || !inspection.connection.ok) {
    return {
      status: "missing_engine",
      title: "ComfyUI not inspected",
      message: "Connect to ComfyUI and run runtime inspection first.",
      missing_nodes: [],
      pending_models: requiredModels(manifest),
    };
  }

  const missingNodes = requiredNodes(manifest).filter((node) =>
    inspection.object_info.missing_nodes.includes(node),
  );
  if (!inspection.object_info.ok || missingNodes.length > 0) {
    return {
      status: "missing_node",
      title: "Missing ComfyUI node",
      message:
        "Install or enable the missing nodes before running this plugin.",
      missing_nodes: missingNodes,
      pending_models: requiredModels(manifest),
    };
  }

  const pendingModels = requiredModels(manifest);
  if (pendingModels.length > 0) {
    return {
      status: "pending_model_validation",
      title: "Model validation pending",
      message:
        "ComfyUI is reachable and required nodes passed. Model discovery is not implemented in this slice.",
      missing_nodes: [],
      pending_models: pendingModels,
    };
  }

  return {
    status: "ready_for_workflow_validation",
    title: "Ready for workflow validation",
    message:
      "ComfyUI is reachable and required nodes are present. Add an API workflow template before generation.",
    missing_nodes: [],
    pending_models: [],
  };
}

function deriveInitialStatus(manifest: PluginManifest): PluginStatus {
  const requirements = manifest.requirements;
  const engineType = manifest.engine.type;

  if (engineType === "rest_engine" || engineType === "process_engine") {
    return "missing_engine";
  }

  if (requiredModels(manifest).length > 0) {
    return "missing_model";
  }

  return "not_configured";
}

function invalid(
  path: string,
  id: string | undefined,
  errors: string[],
): InvalidPlugin {
  return {
    id,
    path,
    status: "invalid_manifest",
    errors,
  };
}

function messageFrom(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function requiredNodes(manifest: PluginManifest): string[] {
  const value = manifest.requirements.required_nodes;
  return Array.isArray(value)
    ? value.filter((item): item is string => typeof item === "string")
    : [];
}

function requiredModels(manifest: PluginManifest): string[] {
  const value = manifest.requirements.required_models;
  return Array.isArray(value)
    ? value.filter((item): item is string => typeof item === "string")
    : [];
}
