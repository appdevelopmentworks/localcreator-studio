import { describe, expect, it } from "vitest";

import {
  ProjectValidationError,
  createProjectManifest,
  projectDirectoryLayout,
  validateProjectManifest,
} from "./index";

describe("project manifest helpers", () => {
  it("creates schema-valid project manifests", () => {
    const manifest = createProjectManifest({
      id: "project-1",
      name: "  Demo  ",
      createdAt: "2026-07-06T00:00:00Z",
    });

    expect(manifest.name).toBe("Demo");
    expect(validateProjectManifest(manifest)).toEqual(manifest);
  });

  it("rejects invalid project manifests", () => {
    expect(() =>
      validateProjectManifest({
        schema_version: 1,
        id: "",
        name: "Demo",
        created_at: "2026-07-06T00:00:00Z",
        updated_at: "2026-07-06T00:00:00Z",
      }),
    ).toThrow(ProjectValidationError);
  });

  it("exposes the documented project folder layout", () => {
    expect(projectDirectoryLayout()).toEqual(
      expect.arrayContaining([
        "assets/images",
        "outputs/music",
        "outputs/models3d",
        "metadata",
      ]),
    );
  });
});
