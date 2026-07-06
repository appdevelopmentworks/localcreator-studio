import { describe, expect, it } from "vitest";

import {
  loadPluginRegistry,
  summarizePluginPreflight,
  validateManifest,
  type PluginSource,
} from "./index";

const validYaml = `
schema_version: 1
id: z-image
name: Z-Image
version: 0.1.0
publisher: localcreator
category: image
engine:
  type: comfy_workflow
  workflow: workflows/z-image.api.json
capabilities:
  - text-to-image
inputs: []
outputs: []
ui_schema: ui-schema.json
requirements:
  localcreator_plugin_api: ">=1 <2"
  required_nodes: []
  required_models: []
permissions:
  filesystem:
    read: [project-assets]
    write: [project-outputs]
  network: []
  process_execution: false
  gpu: true
license:
  id: TBD
  source: https://example.invalid/license
compatibility:
  os: [windows]
health_check:
  type: comfy_object_info
`;

describe("plugin manifest loading", () => {
  it("validates a YAML manifest and derives initial status", () => {
    const result = validateManifest({
      path: "plugins/builtin/z-image/plugin.yaml",
      content: validYaml,
    });

    expect("manifest" in result).toBe(true);
    if ("manifest" in result) {
      expect(result.manifest.id).toBe("z-image");
      expect(result.status).toBe("not_configured");
    }
  });

  it("rejects manifests missing documented required fields", () => {
    const result = validateManifest({
      path: "bad.yaml",
      content: validYaml.replace(
        "health_check:\n  type: comfy_object_info\n",
        "",
      ),
    });

    expect("manifest" in result).toBe(false);
    expect(result.errors.join("\n")).toContain("health_check");
  });

  it("rejects invalid plugin categories", () => {
    const result = validateManifest({
      path: "bad.yaml",
      content: validYaml.replace("category: image", "category: cloud"),
    });

    expect("manifest" in result).toBe(false);
    expect(result.errors.join("\n")).toContain("category");
  });

  it("rejects duplicate plugin ids", () => {
    const sources: PluginSource[] = [
      { path: "one.yaml", content: validYaml },
      { path: "two.yaml", content: validYaml },
    ];

    const registry = loadPluginRegistry(sources);

    expect(registry.valid).toHaveLength(1);
    expect(registry.invalid).toHaveLength(1);
    expect(registry.invalid[0]?.errors[0]).toContain("Duplicate plugin id");
  });

  it("rejects non-semver versions", () => {
    const result = validateManifest({
      path: "bad.yaml",
      content: validYaml.replace("version: 0.1.0", "version: preview"),
    });

    expect("manifest" in result).toBe(false);
    expect(result.errors.join("\n")).toContain("semantic version");
  });

  it("summarizes ComfyUI preflight model validation as pending", () => {
    const result = validateManifest({
      path: "plugins/builtin/z-image/plugin.yaml",
      content: validYaml.replace(
        "required_models: []",
        "required_models:\n    - z-image-base",
      ),
    });

    expect("manifest" in result).toBe(true);
    if (!("manifest" in result)) {
      return;
    }

    const summary = summarizePluginPreflight(result.manifest, {
      ok: true,
      server_url: "http://127.0.0.1:8188/",
      elapsed_ms: 20,
      connection: {
        ok: true,
        status: "connected",
        title: "Connected",
        message: "ok",
        server_url: "http://127.0.0.1:8188/",
        elapsed_ms: 5,
      },
      object_info: {
        ok: true,
        title: "Object info",
        message: "ok",
        node_count: 2,
        required_nodes: [],
        missing_nodes: [],
        sample_nodes: ["KSampler"],
      },
      queue: {
        ok: true,
        title: "Queue",
        message: "ok",
        running_count: 0,
        pending_count: 0,
      },
    });

    expect(summary.status).toBe("pending_model_validation");
    expect(summary.pending_models).toEqual(["z-image-base"]);
  });

  it("summarizes missing ComfyUI nodes", () => {
    const result = validateManifest({
      path: "plugins/builtin/z-image/plugin.yaml",
      content: validYaml.replace(
        "required_nodes: []",
        "required_nodes:\n    - CustomNode",
      ),
    });

    expect("manifest" in result).toBe(true);
    if (!("manifest" in result)) {
      return;
    }

    const summary = summarizePluginPreflight(result.manifest, {
      ok: false,
      server_url: "http://127.0.0.1:8188/",
      elapsed_ms: 20,
      connection: {
        ok: true,
        status: "connected",
        title: "Connected",
        message: "ok",
        server_url: "http://127.0.0.1:8188/",
        elapsed_ms: 5,
      },
      object_info: {
        ok: true,
        title: "Missing",
        message: "missing",
        node_count: 2,
        required_nodes: ["CustomNode"],
        missing_nodes: ["CustomNode"],
        sample_nodes: ["KSampler"],
      },
      queue: {
        ok: true,
        title: "Queue",
        message: "ok",
        running_count: 0,
        pending_count: 0,
      },
    });

    expect(summary.status).toBe("missing_node");
    expect(summary.missing_nodes).toEqual(["CustomNode"]);
  });
});
