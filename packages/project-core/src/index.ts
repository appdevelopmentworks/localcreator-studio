import Ajv2020 from "ajv/dist/2020";

import type { ProjectManifest } from "@localcreator/shared-types";
import projectSchema from "../../../docs/schemas/project.schema.json" assert { type: "json" };

export const PROJECT_DIRECTORY_LAYOUT = [
  "assets/images",
  "assets/audio",
  "assets/video",
  "assets/models3d",
  "outputs/images",
  "outputs/video",
  "outputs/music",
  "outputs/models3d",
  "thumbnails",
  "metadata",
] as const;

export class ProjectValidationError extends Error {
  readonly issues: string[];

  constructor(issues: string[]) {
    super("Project manifest is invalid.");
    this.name = "ProjectValidationError";
    this.issues = issues;
  }
}

const ajv = new Ajv2020({
  allErrors: true,
  strict: false,
  validateFormats: false,
});
const validateProjectSchema = ajv.compile(projectSchema);

export function createProjectManifest(input: {
  id: string;
  name: string;
  createdAt: string;
  updatedAt?: string;
}): ProjectManifest {
  return validateProjectManifest({
    schema_version: 1,
    id: input.id,
    name: input.name.trim(),
    created_at: input.createdAt,
    updated_at: input.updatedAt ?? input.createdAt,
    default_prompt_provider: null,
    default_prompt_model: null,
    settings: {},
  });
}

export function validateProjectManifest(value: unknown): ProjectManifest {
  const valid = validateProjectSchema(value);
  if (!valid) {
    throw new ProjectValidationError(
      (validateProjectSchema.errors ?? []).map((error) => {
        const path = error.instancePath || "/";
        return `${path} ${error.message ?? "is invalid"}`;
      }),
    );
  }

  const manifest = value as unknown as ProjectManifest;
  if (manifest.schema_version !== 1) {
    throw new ProjectValidationError(["/schema_version must be 1"]);
  }

  return manifest;
}

export function projectDirectoryLayout(): string[] {
  return [...PROJECT_DIRECTORY_LAYOUT];
}
