import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { defaultAppConfig } from "@localcreator/shared-types";

import { App } from "./App";

vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (path: string) => `asset://${path}`,
  invoke: vi.fn(async (command: string) => {
    if (command === "load_app_config") {
      return defaultAppConfig();
    }

    if (command === "save_app_config") {
      return defaultAppConfig();
    }

    if (command === "test_comfyui_connection") {
      return {
        ok: false,
        status: "connection_refused",
        title: "ComfyUI is not reachable",
        message:
          "Start ComfyUI or update the server URL, then run the connection test again.",
        technical_details: "mock refusal",
        server_url: "http://127.0.0.1:8188/",
        elapsed_ms: 10,
      };
    }

    if (command === "inspect_comfyui_runtime") {
      return {
        ok: true,
        server_url: "http://127.0.0.1:8188/",
        elapsed_ms: 32,
        connection: {
          ok: true,
          status: "connected",
          title: "ComfyUI connection succeeded",
          message: "LocalCreator reached /system_stats successfully.",
          server_url: "http://127.0.0.1:8188/",
          elapsed_ms: 8,
        },
        object_info: {
          ok: true,
          title: "ComfyUI object info is available",
          message: "LocalCreator read /object_info successfully.",
          node_count: 42,
          required_nodes: [],
          missing_nodes: [],
          sample_nodes: ["CheckpointLoaderSimple", "KSampler"],
        },
        queue: {
          ok: true,
          title: "ComfyUI queue is readable",
          message: "LocalCreator read /queue.",
          running_count: 1,
          pending_count: 2,
        },
      };
    }

    if (command === "list_projects") {
      return [];
    }

    if (command === "list_generation_jobs") {
      return [];
    }

    if (command === "create_project") {
      return {
        manifest: {
          schema_version: 1,
          id: "project-test",
          name: "Test Project",
          created_at: "2026-07-06T00:00:00Z",
          updated_at: "2026-07-06T00:00:00Z",
          default_prompt_provider: null,
          default_prompt_model: null,
          settings: {},
        },
        directory_path: "C:\\LocalCreator\\projects\\test-project",
        project_file_path:
          "C:\\LocalCreator\\projects\\test-project\\project.json",
      };
    }

    if (command === "list_comfy_image_options") {
      return {
        ok: true,
        title: "ComfyUI image options loaded",
        message:
          "LocalCreator found standard checkpoint text-to-image options.",
        checkpoints: ["dream.safetensors"],
        samplers: ["euler"],
        schedulers: ["normal"],
        required_nodes: [
          "CheckpointLoaderSimple",
          "CLIPTextEncode",
          "EmptyLatentImage",
          "KSampler",
          "VAEDecode",
          "SaveImage",
        ],
        missing_nodes: [],
      };
    }

    if (command === "generate_comfy_checkpoint_image") {
      return {
        ok: true,
        title: "Image generated",
        message:
          "ComfyUI generated an image and LocalCreator copied it into the project.",
        prompt_id: "prompt-1",
        job: {
          id: "catalog-job-1",
          project_id: "project-test",
          job_type: "image",
          plugin_id: "comfy-standard-checkpoint",
          plugin_version: "0.1.0",
          capability: "checkpoint-text-to-image",
          original_prompt: "prompt",
          accepted_prompt: "prompt",
          seed: 1,
          settings: {},
          status: "completed",
          progress: 100,
          attempt: 1,
          correlation_id: "correlation-1",
          comfy_prompt_id: "prompt-1",
          created_at: "2026-07-06T00:00:00Z",
          updated_at: "2026-07-06T00:00:00Z",
        },
        outputs: [
          {
            artifact: {
              id: "artifact-1",
              job_id: "catalog-job-1",
              project_id: "project-test",
              kind: "image",
              relative_path: "outputs/images/result.png",
              sha256: "abc",
              created_at: "2026-07-06T00:00:00Z",
            },
            source: {
              node_id: "9",
              kind: "images",
              filename: "result.png",
              subfolder: "",
              output_type: "output",
            },
            absolute_path:
              "C:\\LocalCreator\\projects\\test-project\\outputs\\images\\result.png",
          },
        ],
      };
    }

    throw new Error(`Unknown command: ${command}`);
  }),
}));

beforeEach(() => {
  vi.clearAllMocks();
});

describe("LocalCreator desktop UI", () => {
  it("renders the sidebar and Settings view", async () => {
    render(<App />);

    expect(await screen.findByText("LocalCreator Studio")).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Settings" }));

    expect(screen.getByText("ComfyUI設定")).toBeInTheDocument();
    expect(
      screen.getByDisplayValue("http://127.0.0.1:8188"),
    ).toBeInTheDocument();
  });

  it("runs the mock Prompt Enhancer", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Settings" }),
    );
    await userEvent.click(screen.getByRole("button", { name: "モック実行" }));

    expect(await screen.findAllByText(/In rainy Tokyo/)).toHaveLength(2);
    expect(screen.getByText(/Mock provider result only/)).toBeInTheDocument();
  });

  it("shows ComfyUI connection test errors", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Settings" }),
    );
    await userEvent.click(screen.getByRole("button", { name: "接続テスト" }));

    expect(
      await screen.findByText("ComfyUI is not reachable"),
    ).toBeInTheDocument();
    expect(screen.getByText(/mock refusal/)).toBeInTheDocument();
  });

  it("shows read-only ComfyUI runtime inspection", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Settings" }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: "Runtime inspect" }),
    );

    expect(
      await screen.findByText("ComfyUI runtime inspection"),
    ).toBeInTheDocument();
    expect(screen.getByText("42")).toBeInTheDocument();
    expect(screen.getByText(/Queue running/)).toBeInTheDocument();
    expect(screen.getByText(/CheckpointLoaderSimple/)).toBeInTheDocument();
  });

  it("creates a project and queues a mock job", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Projects" }),
    );

    const input = screen.getByLabelText("Project name");
    await userEvent.clear(input);
    await userEvent.type(input, "Test Project");
    await userEvent.click(screen.getByRole("button", { name: "Create" }));

    expect(await screen.findByText("Test Project")).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "Mock job" }));

    expect(
      await screen.findByText("LocalCreator job queue"),
    ).toBeInTheDocument();
    expect(screen.getByText("mock-job-1")).toBeInTheDocument();
  });

  it("loads ComfyUI image options and shows a generated image result", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: "Projects" }),
    );
    await userEvent.click(screen.getByRole("button", { name: "Create" }));

    await userEvent.click(screen.getByRole("button", { name: "Image" }));
    await userEvent.click(screen.getByRole("button", { name: "Load models" }));

    expect(await screen.findByText("dream.safetensors")).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "Generate" }));

    expect(await screen.findAllByText(/Image generated/)).toHaveLength(2);
    expect(screen.getAllByText("result.png")).toHaveLength(2);
    expect(screen.getAllByText(/outputs\/images\/result.png/)).toHaveLength(2);
  });
});
