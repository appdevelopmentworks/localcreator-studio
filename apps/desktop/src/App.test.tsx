import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { defaultAppConfig } from "@localcreator/shared-types";

import { App } from "./App";
import { texts } from "./i18n";

const mockState = vi.hoisted(() => ({
  generateDelayMs: 0,
  eventHandlers: [] as Array<(event: { payload: unknown }) => void>,
  interruptCalls: 0,
  cancelRequested: false,
  createdJobs: [] as unknown[],
  generatedImages: [] as unknown[],
  generatedVideos: [] as unknown[],
  generatedMusic: [] as unknown[],
  startedAceStep: [] as unknown[],
  generatedModels: [] as unknown[],
  stagedBrowserSourceImages: [] as unknown[],
  stagedBrowserSourceAudios: [] as unknown[],
  downloadedOutputs: [] as unknown[],
  deletedOutputs: [] as string[],
  dragDropHandlers: [] as Array<(event: { payload: unknown }) => void>,
  projects: [] as unknown[],
  archivedProjectIds: [] as string[],
  dialogSelection: null as string | string[] | null,
  recoveredJobs: [] as unknown[],
  persistedConfig: null as unknown,
  savedConfigs: [] as unknown[],
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(
    async (
      _eventName: string,
      handler: (event: { payload: unknown }) => void,
    ) => {
      mockState.eventHandlers.push(handler);
      return () => {
        mockState.eventHandlers = mockState.eventHandlers.filter(
          (item) => item !== handler,
        );
      };
    },
  ),
}));

vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(async () => mockState.dialogSelection),
}));

vi.mock("@tauri-apps/api/core", () => ({
  convertFileSrc: (path: string) => `asset://${path}`,
  invoke: vi.fn(async (command: string, args?: { config?: unknown }) => {
    if (command === "load_app_config") {
      return mockState.persistedConfig ?? defaultAppConfig();
    }

    if (command === "save_app_config") {
      const saved = args?.config ?? defaultAppConfig();
      mockState.persistedConfig = saved;
      mockState.savedConfigs.push(saved);
      return saved;
    }

    if (command === "read_local_file_preview") {
      const request = args as {
        request?: { path?: string; kind?: "image" | "audio" };
      };
      const isAudio = request.request?.kind === "audio";
      return {
        ok: true,
        title: "Local file preview loaded",
        message: `LocalCreator loaded the selected source ${isAudio ? "audio" : "image"} preview.`,
        path: request.request?.path ?? "C:\\Media\\source.png",
        mime_type: isAudio ? "audio/wav" : "image/png",
        data_url: isAudio
          ? "data:audio/wav;base64,bW9jay1hdWRpbw=="
          : "data:image/png;base64,bW9jaw==",
        technical_details: null,
      };
    }

    if (command === "stage_browser_source_image") {
      mockState.stagedBrowserSourceImages.push(args);
      return {
        path: "C:\\LocalCreator\\source-staging\\browser-object.png",
      };
    }

    if (command === "stage_browser_source_audio") {
      mockState.stagedBrowserSourceAudios.push(args);
      const request = args as { request?: { filename?: string } };
      return {
        path: `C:\\LocalCreator\\source-staging\\${request.request?.filename ?? "browser-voice.mp3"}`,
      };
    }

    if (command === "download_project_output") {
      mockState.downloadedOutputs.push(args);
      return {
        ok: true,
        title: "Output downloaded",
        message: "A copy of the generated output was saved in Downloads.",
        destination_path: "C:\\Users\\hartm\\Downloads\\result.png",
      };
    }

    if (command === "delete_project_output") {
      const request = args as { request?: { artifact_id?: string } };
      const artifactId = request.request?.artifact_id ?? "";
      mockState.deletedOutputs.push(artifactId);
      return {
        ok: true,
        title: "Output deleted",
        message: "The project output was deleted.",
        artifact_id: artifactId,
        file_deleted: true,
      };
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
      return mockState.projects;
    }

    if (command === "list_catalog_project_records") {
      const request = args as { includeArchived?: boolean } | undefined;
      return mockState.projects
        .map((project) => {
          const summary = project as ReturnType<typeof rememberedProject>;
          return {
            id: summary.manifest.id,
            name: summary.manifest.name,
            directory_path: summary.directory_path,
            project_file_path: summary.project_file_path,
            created_at: summary.manifest.created_at,
            updated_at: summary.manifest.updated_at,
            archived_at: mockState.archivedProjectIds.includes(
              summary.manifest.id,
            )
              ? "2026-07-22T00:00:00Z"
              : null,
          };
        })
        .filter(
          (project) => request?.includeArchived || project.archived_at === null,
        );
    }

    if (command === "reconcile_interrupted_jobs") {
      return { recovered_jobs: mockState.recoveredJobs };
    }

    if (command === "list_generation_jobs") {
      return [];
    }

    if (command === "list_comfy_video_options") {
      return {
        ok: true,
        title: "ComfyUI video options loaded",
        message: "LocalCreator found LTX video model and node options.",
        checkpoints: [
          "ltx-2.3-22b-dev-fp8.safetensors",
          "ltx-2.3-22b-distilled-1.1.safetensors",
          "10Eros_v1_bf16.safetensors",
          "sulphur_dev_bf16.safetensors",
        ],
        text_encoders: ["gemma_3_12B_it_fp4_mixed.safetensors"],
        vae_models: ["taeltx2_3.safetensors"],
        loras: [
          "id-lora-celebvhq-ltx2.3.safetensors",
          "ltx_2.3_22b_distilled_1.1_lora_dynamic_fro09_avg_rank_111_bf16.safetensors",
        ],
        upscale_models: ["ltx-2.3-spatial-upscaler-x2-1.1.safetensors"],
        required_nodes: [
          "CheckpointLoaderSimple",
          "LTXAVTextEncoderLoader",
          "CLIPTextEncode",
          "LTXVConditioning",
          "EmptyLTXVLatentVideo",
          "EmptyImage",
          "LTXVImgToVideoInplace",
          "LTXVAudioVAELoader",
          "LTXVEmptyLatentAudio",
          "LTXVConcatAVLatent",
          "LTXVSeparateAVLatent",
          "LoraLoaderModelOnly",
          "CFGGuider",
          "KSamplerSelect",
          "ManualSigmas",
          "RandomNoise",
          "SamplerCustomAdvanced",
          "LTXVCropGuides",
          "LatentUpscaleModelLoader",
          "LTXVLatentUpsampler",
          "LTXVPreprocess",
          "ResizeImagesByLongerEdge",
          "ResizeImageMaskNode",
          "VAEDecodeTiled",
          "LTXVAudioVAEDecode",
          "CreateVideo",
          "SaveVideo",
        ],
        missing_nodes: [],
        detected_nodes: ["LTXAVTextEncoderLoader", "LTXVConditioning"],
        technical_details: null,
      };
    }

    if (command === "generate_comfy_ltx_video") {
      mockState.generatedVideos.push(args);
      const videoRequest = args as { request?: { seed?: number } };
      mockState.eventHandlers.forEach((handler) =>
        handler({
          payload: {
            job_id: "video-job-1",
            prompt_id: "video-prompt-1",
            stage: "waiting_history",
            progress: 35,
            message: "Waiting for mock ComfyUI video history.",
          },
        }),
      );

      return {
        ok: true,
        title: "Video generated",
        message:
          "ComfyUI generated a video and LocalCreator copied it into the project.",
        prompt_id: "video-prompt-1",
        job: {
          id: "video-job-1",
          project_id: "project-test",
          job_type: "video",
          plugin_id: "ltx-2-3-t2v",
          plugin_version: "0.1.0",
          capability: "text-to-video",
          original_prompt: "video prompt",
          accepted_prompt: "video prompt",
          seed: videoRequest.request?.seed ?? -1,
          settings: {},
          status: "completed",
          progress: 100,
          attempt: 1,
          correlation_id: "correlation-video-1",
          comfy_prompt_id: "video-prompt-1",
          created_at: "2026-07-06T00:00:00Z",
          updated_at: "2026-07-06T00:00:00Z",
        },
        outputs: [
          {
            artifact: {
              id: "video-artifact-1",
              job_id: "video-job-1",
              project_id: "project-test",
              kind: "video",
              relative_path: "outputs/videos/result.mp4",
              sha256: "video-sha",
              created_at: "2026-07-06T00:00:00Z",
            },
            source: {
              node_id: "15",
              kind: "images",
              filename: "result.mp4",
              subfolder: "video",
              output_type: "output",
            },
            absolute_path:
              "C:\\LocalCreator\\projects\\test-project\\outputs\\videos\\result.mp4",
          },
        ],
      };
    }

    if (command === "test_ace_step_api_connection") {
      return {
        ok: true,
        title: "ACE-Step API connection succeeded",
        message: "LocalCreator reached /health successfully.",
        server_url: "http://127.0.0.1:8001/",
        elapsed_ms: 12,
        service: "ace-step",
        version: "1.5",
        technical_details: null,
      };
    }

    if (command === "get_ace_step_process_status") {
      return {
        ok: true,
        state: "ready",
        title: "ACE-Step is ready (external service)",
        message:
          "An already running ACE-Step API is ready for music generation.",
        server_url: "http://127.0.0.1:8001/",
        managed: false,
        process_id: null,
        root_path: null,
        log_path: null,
        technical_details: null,
      };
    }

    if (command === "start_ace_step_process") {
      mockState.startedAceStep.push(args);
      const request = args as { rootPath?: string };
      return {
        ok: true,
        state: "ready",
        title: "ACE-Step is ready",
        message:
          "The ACE-Step API started by LocalCreator is ready for music generation.",
        server_url: "http://127.0.0.1:8001/",
        managed: true,
        process_id: 321,
        root_path: request.rootPath ?? "C:\\AI\\ACE-Step-1.5",
        log_path: "C:\\LocalCreator\\ace-step-api.log",
        technical_details: null,
      };
    }

    if (command === "stop_ace_step_process") {
      return {
        ok: true,
        state: "stopped",
        title: "ACE-Step stopped",
        message: "The ACE-Step process started by LocalCreator was stopped.",
        server_url: "http://127.0.0.1:8001/",
        managed: false,
        process_id: 321,
        root_path: "C:\\AI\\ACE-Step-1.5",
        log_path: "C:\\LocalCreator\\ace-step-api.log",
        technical_details: null,
      };
    }

    if (command === "list_ace_step_music_options") {
      return {
        ok: true,
        title: "ACE-Step music options loaded",
        message: "LocalCreator found ACE-Step model options.",
        server_url: "http://127.0.0.1:8001/",
        models: ["acestep-v15", "acestep-v15-turbo"],
        default_model: "acestep-v15-turbo",
        technical_details: null,
      };
    }

    if (command === "list_comfy_ace_step_music_options") {
      return {
        ok: true,
        title: "ComfyUI ACE-Step music options loaded",
        message:
          "LocalCreator found the ACE-Step ComfyUI workflow requirements.",
        checkpoints: ["ace_step_1.5_turbo_aio.safetensors"],
        required_nodes: [
          "CheckpointLoaderSimple",
          "ModelSamplingAuraFlow",
          "TextEncodeAceStepAudio1.5",
          "ConditioningZeroOut",
          "EmptyAceStep1.5LatentAudio",
          "KSampler",
          "VAEDecodeAudio",
          "SaveAudioMP3",
        ],
        missing_nodes: [],
        technical_details: null,
      };
    }

    if (command === "list_comfy_hunyuan3d_options") {
      return {
        ok: true,
        title: "ComfyUI Hunyuan3D options loaded",
        message:
          "LocalCreator found the Hunyuan3D 2.1 image-to-GLB workflow requirements.",
        checkpoints: ["hunyuan_3d_v2.1.safetensors"],
        required_nodes: [
          "ImageOnlyCheckpointLoader",
          "ModelSamplingAuraFlow",
          "LoadImage",
          "CLIPVisionEncode",
          "Hunyuan3Dv2Conditioning",
          "EmptyLatentHunyuan3Dv2",
          "KSampler",
          "VAEDecodeHunyuan3D",
          "VoxelToMesh",
          "SaveGLB",
        ],
        missing_nodes: [],
        technical_details: null,
      };
    }

    if (command === "generate_ace_step_music") {
      mockState.generatedMusic.push(args);
      const musicRequest = args as {
        request?: { output_format?: "wav" | "mp3"; seed?: number };
      };
      const musicExtension =
        musicRequest.request?.output_format === "mp3" ? "mp3" : "wav";
      mockState.eventHandlers.forEach((handler) =>
        handler({
          payload: {
            job_id: "music-job-1",
            prompt_id: null,
            stage: "running",
            progress: 35,
            message: "Rendering mock music output.",
          },
        }),
      );

      return {
        ok: true,
        title: "Music generated",
        message:
          "ACE-Step generated music and LocalCreator copied it into the project.",
        adapter_mode: "ace_step_api",
        technical_details: "ACE-Step task ID: mock-task-1",
        job: {
          id: "music-job-1",
          project_id: "project-test",
          job_type: "music",
          plugin_id: "ace-step-1-5",
          plugin_version: "0.1.0",
          capability: "text-to-music",
          original_prompt: "music prompt",
          accepted_prompt: "music prompt",
          seed: musicRequest.request?.seed ?? -1,
          settings: {},
          status: "completed",
          progress: 100,
          attempt: 1,
          correlation_id: "correlation-music-1",
          comfy_prompt_id: null,
          created_at: "2026-07-06T00:00:00Z",
          updated_at: "2026-07-06T00:00:00Z",
        },
        outputs: [
          {
            artifact: {
              id: "music-artifact-1",
              job_id: "music-job-1",
              project_id: "project-test",
              kind: "music",
              relative_path: `outputs/music/result.${musicExtension}`,
              sha256: "music-sha",
              created_at: "2026-07-06T00:00:00Z",
            },
            absolute_path: `C:\\LocalCreator\\projects\\test-project\\outputs\\music\\result.${musicExtension}`,
            filename: `result.${musicExtension}`,
            duration_seconds: 30,
            sample_rate: 44100,
          },
        ],
      };
    }

    if (command === "generate_comfy_ace_step_music") {
      mockState.generatedMusic.push(args);
      const musicRequest = args as {
        request?: { output_format?: "mp3"; seed?: number };
      };
      mockState.eventHandlers.forEach((handler) =>
        handler({
          payload: {
            job_id: "music-job-1",
            prompt_id: "comfy-music-prompt-1",
            stage: "waiting_history",
            progress: 35,
            message: "Waiting for mock ComfyUI audio output.",
          },
        }),
      );

      return {
        ok: true,
        title: "Music generated",
        message:
          "ComfyUI ACE-Step generated music and LocalCreator copied it into the project.",
        adapter_mode: "comfyui_workflow",
        technical_details: "ComfyUI prompt ID: comfy-music-prompt-1",
        job: {
          id: "music-job-1",
          project_id: "project-test",
          job_type: "music",
          plugin_id: "ace-step-1-5",
          plugin_version: "0.1.0",
          capability: "text-to-music",
          original_prompt: "music prompt",
          accepted_prompt: "music prompt",
          seed: musicRequest.request?.seed ?? -1,
          settings: {},
          status: "completed",
          progress: 100,
          attempt: 1,
          correlation_id: "correlation-music-1",
          comfy_prompt_id: "comfy-music-prompt-1",
          created_at: "2026-07-06T00:00:00Z",
          updated_at: "2026-07-06T00:00:00Z",
        },
        outputs: [
          {
            artifact: {
              id: "music-artifact-1",
              job_id: "music-job-1",
              project_id: "project-test",
              kind: "music",
              relative_path: "outputs/music/result.mp3",
              sha256: "music-sha",
              created_at: "2026-07-06T00:00:00Z",
            },
            absolute_path:
              "C:\\LocalCreator\\projects\\test-project\\outputs\\music\\result.mp3",
            filename: "result.mp3",
            duration_seconds: 30,
            sample_rate: 44100,
          },
        ],
      };
    }

    if (command === "generate_comfy_hunyuan3d_model") {
      mockState.generatedModels.push(args);
      mockState.eventHandlers.forEach((handler) =>
        handler({
          payload: {
            job_id: "model-job-1",
            prompt_id: "comfy-model-prompt-1",
            stage: "waiting_history",
            progress: 35,
            message: "Waiting for mock ComfyUI GLB output.",
          },
        }),
      );

      return {
        ok: true,
        title: "3D model generated",
        message:
          "ComfyUI Hunyuan3D generated a GLB model and LocalCreator copied it into the project.",
        adapter_mode: "comfyui_workflow",
        technical_details: "ComfyUI prompt ID: comfy-model-prompt-1",
        job: {
          id: "model-job-1",
          project_id: "project-test",
          job_type: "3d",
          plugin_id: "hunyuan3d-2-1",
          plugin_version: "0.1.0",
          capability: "image-to-mesh",
          original_prompt: "mesh prompt",
          accepted_prompt: "mesh prompt",
          seed: 1,
          settings: {},
          status: "completed",
          progress: 100,
          attempt: 1,
          correlation_id: "correlation-model-1",
          comfy_prompt_id: "comfy-model-prompt-1",
          created_at: "2026-07-06T00:00:00Z",
          updated_at: "2026-07-06T00:00:00Z",
        },
        outputs: [
          {
            artifact: {
              id: "model-artifact-1",
              job_id: "model-job-1",
              project_id: "project-test",
              kind: "3d",
              relative_path: "outputs/models3d/model.glb",
              sha256: "model-sha",
              created_at: "2026-07-06T00:00:00Z",
            },
            absolute_path:
              "C:\\LocalCreator\\projects\\test-project\\outputs\\models3d\\model.glb",
            filename: "model.glb",
            triangle_count: 12,
            source_image_sha256: "image-sha",
          },
        ],
      };
    }

    if (command === "create_generation_job") {
      mockState.createdJobs.push(args);
      return {
        id: "video-job-1",
        project_id: "project-test",
        job_type: "video",
        plugin_id: "ltx-2-3-t2v",
        plugin_version: "0.1.0",
        capability: "text-to-video",
        original_prompt: "video prompt",
        accepted_prompt: "video prompt",
        seed: 1,
        settings: {},
        status: "queued",
        progress: 0,
        attempt: 1,
        correlation_id: "correlation-video-1",
        comfy_prompt_id: null,
        created_at: "2026-07-06T00:00:00Z",
        updated_at: "2026-07-06T00:00:00Z",
      };
    }

    if (command === "list_gallery_outputs") {
      return [
        {
          artifact: {
            id: "persisted-artifact-1",
            job_id: "catalog-job-1",
            project_id: "project-test",
            project_name: "Test Project",
            project_directory_path: "C:\\LocalCreator\\projects\\test-project",
            kind: "image",
            relative_path: "outputs/images/persisted.png",
            sha256: "persisted-sha",
            created_at: "2026-07-06T00:00:00Z",
            job_status: "completed",
            plugin_id: "comfy-z-image-turbo",
            capability: "diffusion-model-text-to-image",
            accepted_prompt: "persisted prompt",
          },
          absolute_path:
            "C:\\LocalCreator\\projects\\test-project\\outputs\\images\\persisted.png",
          filename: "persisted.png",
          file_exists: true,
        },
        {
          artifact: {
            id: "persisted-video-artifact",
            job_id: "catalog-video-job",
            project_id: "project-test",
            project_name: "Test Project",
            project_directory_path: "C:\\LocalCreator\\projects\\test-project",
            kind: "video",
            relative_path: "outputs/videos/persisted-video.mp4",
            sha256: "persisted-video-sha",
            created_at: "2026-07-06T00:00:00Z",
            job_status: "completed",
            plugin_id: "ltx-2-3-ia2v",
            capability: "image-audio-to-video",
            accepted_prompt: "persisted video prompt",
          },
          absolute_path:
            "C:\\LocalCreator\\projects\\test-project\\outputs\\videos\\persisted-video.mp4",
          filename: "persisted-video.mp4",
          file_exists: true,
        },
        {
          artifact: {
            id: "persisted-music-artifact",
            job_id: "catalog-music-job",
            project_id: "project-test",
            project_name: "Test Project",
            project_directory_path: "C:\\LocalCreator\\projects\\test-project",
            kind: "music",
            relative_path: "outputs/music/persisted-music.mp3",
            sha256: "persisted-music-sha",
            created_at: "2026-07-06T00:00:00Z",
            job_status: "completed",
            plugin_id: "ace-step-1-5",
            capability: "text-to-music",
            accepted_prompt: "persisted music prompt",
          },
          absolute_path:
            "C:\\LocalCreator\\projects\\test-project\\outputs\\music\\persisted-music.mp3",
          filename: "persisted-music.mp3",
          file_exists: true,
        },
        {
          artifact: {
            id: "persisted-model-artifact",
            job_id: "catalog-model-job",
            project_id: "project-test",
            project_name: "Test Project",
            project_directory_path: "C:\\LocalCreator\\projects\\test-project",
            kind: "3d",
            relative_path: "outputs/models3d/persisted-model.glb",
            sha256: "persisted-model-sha",
            created_at: "2026-07-06T00:00:00Z",
            job_status: "completed",
            plugin_id: "hunyuan3d-2-1",
            capability: "image-to-mesh",
            accepted_prompt: "persisted model prompt",
          },
          absolute_path:
            "C:\\LocalCreator\\projects\\test-project\\outputs\\models3d\\persisted-model.glb",
          filename: "persisted-model.glb",
          file_exists: true,
        },
      ].filter(
        (output) => !mockState.deletedOutputs.includes(output.artifact.id),
      );
    }

    if (command === "create_project") {
      const project = {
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
      mockState.projects.push(project);
      return project;
    }

    if (command === "rename_project") {
      const request = args as {
        request?: { project_id?: string; name?: string };
      };
      const project = mockState.projects.find(
        (candidate) =>
          (candidate as ReturnType<typeof rememberedProject>).manifest.id ===
          request.request?.project_id,
      ) as ReturnType<typeof rememberedProject>;
      project.manifest.name = request.request?.name ?? project.manifest.name;
      project.manifest.updated_at = "2026-07-22T00:00:00Z";
      return project;
    }

    if (command === "duplicate_project") {
      const request = args as {
        request?: { name?: string };
      };
      const project = rememberedProject(
        "project-copy",
        request.request?.name ?? "Project copy",
      );
      mockState.projects.push(project);
      return { project, imported_outputs: [], imported_assets: [] };
    }

    if (command === "set_project_archived") {
      const request = args as {
        request?: { project_id?: string; archived?: boolean };
      };
      const projectId = request.request?.project_id ?? "";
      if (request.request?.archived) {
        mockState.archivedProjectIds.push(projectId);
      } else {
        mockState.archivedProjectIds = mockState.archivedProjectIds.filter(
          (id) => id !== projectId,
        );
      }
      const project = mockState.projects.find(
        (candidate) =>
          (candidate as ReturnType<typeof rememberedProject>).manifest.id ===
          projectId,
      ) as ReturnType<typeof rememberedProject>;
      return {
        id: project.manifest.id,
        name: project.manifest.name,
        directory_path: project.directory_path,
        project_file_path: project.project_file_path,
        created_at: project.manifest.created_at,
        updated_at: project.manifest.updated_at,
        archived_at: request.request?.archived ? "2026-07-22T00:00:00Z" : null,
      };
    }

    if (command === "export_project") {
      return {
        project_id: "project-test",
        export_path: "C:\\Exports\\test-project.localcreator-project",
        file_count: 3,
        total_bytes: 42,
      };
    }

    if (command === "import_project") {
      const project = rememberedProject("project-import", "Imported Project");
      mockState.projects.push(project);
      return { project, imported_outputs: [], imported_assets: [] };
    }

    if (command === "import_project_assets") {
      return {
        ok: true,
        project_id: "project-test",
        assets: [
          {
            id: "asset-1",
            project_id: "project-test",
            kind: "image",
            original_name: "reference.png",
            relative_path: "assets/images/reference.png",
            sha256: "asset-sha",
            bytes: 12,
            created_at: "2026-07-22T00:00:00Z",
          },
        ],
      };
    }

    if (command === "list_project_assets") {
      return [];
    }

    if (command === "list_comfy_image_options") {
      return {
        ok: true,
        title: "ComfyUI image options loaded",
        message: "LocalCreator found diffusion model text-to-image options.",
        diffusion_models: [
          "zImageBase_base.safetensors",
          "z_image_turbo_bf16.safetensors",
        ],
        checkpoints: ["dream.safetensors"],
        text_encoders: ["qwen_3_4b.safetensors"],
        vae_models: ["ae.safetensors"],
        upscale_models: ["RealESRGAN_x4plus.safetensors"],
        samplers: ["res_multistep", "euler", "dpmpp_2m_sde"],
        schedulers: ["simple", "normal", "beta"],
        required_nodes: [
          "UNETLoader",
          "CLIPLoader",
          "VAELoader",
          "CLIPTextEncode",
          "ConditioningZeroOut",
          "EmptySD3LatentImage",
          "ModelSamplingAuraFlow",
          "KSampler",
          "VAEDecode",
          "ImageScaleToTotalPixels",
          "UpscaleModelLoader",
          "ImageUpscaleWithModel",
          "ImageScaleBy",
          "VAEEncode",
          "PreviewImage",
        ],
        missing_nodes: [],
      };
    }

    if (command === "generate_comfy_checkpoint_image") {
      mockState.generatedImages.push(args);
      mockState.eventHandlers.forEach((handler) =>
        handler({
          payload: {
            job_id: "catalog-job-1",
            prompt_id: "prompt-1",
            stage: "waiting_history",
            progress: 35,
            message: "Waiting for mock ComfyUI history.",
          },
        }),
      );

      if (mockState.generateDelayMs > 0) {
        await new Promise((resolve) =>
          setTimeout(resolve, mockState.generateDelayMs),
        );
      }

      if (mockState.cancelRequested) {
        return {
          ok: false,
          title: "Image generation cancelled",
          message: "LocalCreator requested ComfyUI interruption for this job.",
          prompt_id: "prompt-1",
          job: {
            id: "catalog-job-1",
            project_id: "project-test",
            job_type: "image",
            plugin_id: "comfy-z-image-turbo",
            plugin_version: "0.1.0",
            capability: "diffusion-model-text-to-image",
            original_prompt: "prompt",
            accepted_prompt: "prompt",
            seed: 1,
            settings: {},
            status: "cancelled",
            progress: 0,
            attempt: 1,
            correlation_id: "correlation-1",
            comfy_prompt_id: "prompt-1",
            created_at: "2026-07-06T00:00:00Z",
            updated_at: "2026-07-06T00:00:00Z",
            cancelled_at: "2026-07-06T00:00:01Z",
          },
          outputs: [],
        };
      }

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
          plugin_id: "comfy-z-image-turbo",
          plugin_version: "0.1.0",
          capability: "diffusion-model-text-to-image",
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
              node_id: "96",
              kind: "images",
              filename: "result.png",
              subfolder: "",
              output_type: "temp",
            },
            absolute_path:
              "C:\\LocalCreator\\projects\\test-project\\outputs\\images\\result.png",
          },
        ],
      };
    }

    if (command === "interrupt_comfyui") {
      mockState.interruptCalls += 1;
      mockState.cancelRequested = true;
      return {
        ok: true,
        title: "ComfyUI interrupt requested",
        message:
          "LocalCreator sent /interrupt to the configured ComfyUI server.",
        server_url: "http://127.0.0.1:8188/",
        elapsed_ms: 10,
      };
    }

    throw new Error(`Unknown command: ${command}`);
  }),
}));

vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    onDragDropEvent: vi.fn(
      async (handler: (event: { payload: unknown }) => void) => {
        mockState.dragDropHandlers.push(handler);
        return () => {
          mockState.dragDropHandlers = mockState.dragDropHandlers.filter(
            (item) => item !== handler,
          );
        };
      },
    ),
  }),
}));

function rememberedProject(id: string, name: string) {
  const directory = `C:\\LocalCreator\\projects\\${id}`;
  return {
    manifest: {
      schema_version: 1,
      id,
      name,
      created_at: "2026-07-21T00:00:00Z",
      updated_at: "2026-07-21T00:00:00Z",
      default_prompt_provider: null,
      default_prompt_model: null,
      settings: {},
    },
    directory_path: directory,
    project_file_path: `${directory}\\project.json`,
  };
}

beforeEach(() => {
  vi.clearAllMocks();
  mockState.generateDelayMs = 0;
  mockState.eventHandlers = [];
  mockState.interruptCalls = 0;
  mockState.cancelRequested = false;
  mockState.createdJobs = [];
  mockState.generatedImages = [];
  mockState.generatedVideos = [];
  mockState.generatedMusic = [];
  mockState.startedAceStep = [];
  mockState.generatedModels = [];
  mockState.stagedBrowserSourceImages = [];
  mockState.stagedBrowserSourceAudios = [];
  mockState.downloadedOutputs = [];
  mockState.deletedOutputs = [];
  mockState.dragDropHandlers = [];
  mockState.projects = [];
  mockState.archivedProjectIds = [];
  mockState.dialogSelection = null;
  mockState.recoveredJobs = [];
  mockState.persistedConfig = null;
  mockState.savedConfigs = [];
});

describe("LocalCreator desktop UI", () => {
  it("renders the sidebar and Settings view", async () => {
    render(<App />);

    expect(await screen.findByText("LocalCreator Studio")).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: texts.ja.nav.image }),
    ).toBeInTheDocument();
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.settings }),
    );

    expect(
      screen.getByText(texts.ja.settings.comfySettings),
    ).toBeInTheDocument();
    expect(
      screen.getByDisplayValue("http://127.0.0.1:8188"),
    ).toBeInTheDocument();

    expect(screen.getByTestId("settings-layout")).toHaveClass(
      "2xl:grid-cols-[minmax(0,1fr)_420px]",
    );
    const comfyActions = within(screen.getByTestId("comfyui-actions"));
    const actionButtons = [
      comfyActions.getByRole("button", { name: texts.ja.settings.save }),
      comfyActions.getByRole("button", {
        name: texts.ja.settings.startAceStep,
      }),
      comfyActions.getByRole("button", {
        name: texts.ja.settings.stopAceStep,
      }),
      comfyActions.getByRole("button", {
        name: texts.ja.settings.testConnection,
      }),
      comfyActions.getByRole("button", {
        name: texts.ja.settings.runtimeInspect,
      }),
    ];
    for (const button of actionButtons) {
      expect(button).toHaveClass("shrink-0", "whitespace-nowrap");
    }
  });

  it("restores the last settings for every generation menu", async () => {
    const persisted = defaultAppConfig();
    persisted.ui.active_view = "image";
    persisted.generation_preferences.image = {
      ...persisted.generation_preferences.image,
      project_id: "project-test",
      diffusion_model: "zImageBase_base.safetensors",
      turbo_model: "z_image_turbo_bf16.safetensors",
      upscale_model: "RealESRGAN_x4plus.safetensors",
      text_encoder: "qwen_3_4b.safetensors",
      vae_model: "ae.safetensors",
      prompt: "Remembered image prompt",
      negative_prompt: "Remembered image negative",
      seed: 41,
      width: 768,
      height: 1280,
      steps: 33,
      cfg: 5,
    };
    persisted.generation_preferences.video = {
      ...persisted.generation_preferences.video,
      project_id: "project-test",
      mode: "ia2v",
      prompt: "Remembered IA2V prompt",
      checkpoint: "10Eros_v1_bf16.safetensors",
      text_encoder: "gemma_3_12B_it_fp4_mixed.safetensors",
      lora_model:
        "ltx_2.3_22b_distilled_1.1_lora_dynamic_fro09_avg_rank_111_bf16.safetensors",
      upscale_model: "ltx-2.3-spatial-upscaler-x2-1.1.safetensors",
      source_image_path: "C:\\Media\\remembered.png",
      source_audio_path: "C:\\Media\\remembered.wav",
      duration_seconds: 7,
      seed: 42,
    };
    persisted.generation_preferences.music = {
      ...persisted.generation_preferences.music,
      project_id: "project-test",
      model: "ace_step_1.5_turbo_aio.safetensors",
      style_prompt: "Remembered city pop style",
      lyrics: "Remembered lyrics",
      instrumental: true,
      duration_seconds: 45,
      language: "ja",
      seed: 43,
      quality_preset: "high",
      output_format: "mp3",
    };
    persisted.generation_preferences.model3d = {
      ...persisted.generation_preferences.model3d,
      project_id: "project-test",
      model: "hunyuan_3d_v2.1.safetensors",
      source_image_path: "C:\\Media\\remembered-3d.png",
      quality_preset: "high",
      simplification: "strong",
      seed: 44,
    };
    mockState.persistedConfig = persisted;
    mockState.projects = [
      rememberedProject("project-test", "Remembered Project"),
    ];

    render(<App />);

    expect(
      await screen.findByDisplayValue("Remembered image prompt"),
    ).toBeInTheDocument();
    expect(screen.getByLabelText(texts.ja.image.seed)).toHaveValue(41);
    expect(screen.getByLabelText(texts.ja.image.width)).toHaveValue(768);
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.image.loadModels }),
    );
    expect(screen.getByLabelText(texts.ja.image.baseModel)).toHaveValue(
      "zImageBase_base.safetensors",
    );
    expect(screen.getByLabelText(texts.ja.image.steps)).toHaveValue(33);

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.video }),
    );
    expect(
      screen.getByDisplayValue("Remembered IA2V prompt"),
    ).toBeInTheDocument();
    expect(
      await screen.findByRole("img", {
        name: texts.ja.video.sourceImageThumbnail,
      }),
    ).toBeInTheDocument();
    expect(
      await screen.findByLabelText(texts.ja.video.sourceAudioPreview),
    ).toBeInTheDocument();
    expect(screen.getByLabelText(texts.ja.video.duration)).toHaveValue(7);

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.music }),
    );
    expect(
      screen.getByDisplayValue("Remembered city pop style"),
    ).toBeInTheDocument();
    expect(screen.getByLabelText(texts.ja.music.duration)).toHaveValue(45);
    expect(
      screen.getByLabelText(texts.ja.music.instrumental),
    ).not.toBeChecked();
    expect(screen.getByLabelText(texts.ja.music.instrumental)).toBeDisabled();

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.threeD }),
    );
    expect(
      await screen.findByRole("img", {
        name: texts.ja.model3d.sourceImageThumbnail,
      }),
    ).toBeInTheDocument();
    expect(screen.getByLabelText(texts.ja.model3d.qualityPreset)).toHaveValue(
      "high",
    );
    expect(screen.getByLabelText(texts.ja.model3d.simplification)).toHaveValue(
      "strong",
    );
    expect(screen.getByLabelText(texts.ja.model3d.seed)).toHaveValue(44);
  });

  it("automatically saves generation setting changes", async () => {
    render(<App />);
    await screen.findByText("LocalCreator Studio");
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.image }),
    );

    fireEvent.change(screen.getByLabelText(texts.ja.image.prompt), {
      target: { value: "Autosaved prompt" },
    });

    await waitFor(() => {
      expect(
        mockState.savedConfigs.some((candidate) => {
          const config = candidate as ReturnType<typeof defaultAppConfig>;
          return (
            config.generation_preferences.image.prompt === "Autosaved prompt"
          );
        }),
      ).toBe(true);
    });
  });

  it("falls back when a remembered project no longer exists", async () => {
    const persisted = defaultAppConfig();
    persisted.ui.active_view = "image";
    persisted.generation_preferences.image.project_id = "missing-project";
    persisted.generation_preferences.video.project_id = "missing-project";
    persisted.generation_preferences.music.project_id = "missing-project";
    persisted.generation_preferences.model3d.project_id = "missing-project";
    mockState.persistedConfig = persisted;
    mockState.projects = [
      rememberedProject("available-project", "Available Project"),
    ];

    render(<App />);

    expect(await screen.findByLabelText(texts.ja.image.project)).toHaveValue(
      "available-project",
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.music }),
    );
    expect(screen.getByLabelText(texts.ja.music.project)).toHaveValue(
      "available-project",
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.threeD }),
    );
    expect(screen.getByLabelText(texts.ja.model3d.project)).toHaveValue(
      "available-project",
    );
  });

  it("switches menu labels between Japanese and English", async () => {
    render(<App />);

    expect(
      await screen.findByRole("button", { name: texts.ja.nav.home }),
    ).toBeInTheDocument();
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.sidebar.english }),
    );

    expect(
      await screen.findByRole("button", { name: texts.en.nav.home }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: texts.en.nav.image }),
    ).toBeInTheDocument();
  });

  it("runs the mock Prompt Enhancer", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.settings }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.enhancer.run }),
    );

    expect(await screen.findAllByText(/In rainy Tokyo/)).toHaveLength(2);
    expect(screen.getByText(/Mock provider result only/)).toBeInTheDocument();
  });

  it("shows ComfyUI connection test errors", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.settings }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.settings.testConnection }),
    );

    expect(
      await screen.findByText("ComfyUI is not reachable"),
    ).toBeInTheDocument();
    expect(screen.getByText(/mock refusal/)).toBeInTheDocument();
  });

  it("starts ACE-Step from the configured engine folder", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.settings }),
    );
    const rootPath = screen.getByLabelText(texts.ja.settings.aceStepRootPath);
    await userEvent.clear(rootPath);
    await userEvent.type(rootPath, "C:\\AI\\ACE-Step-1.5");
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.settings.startAceStep }),
    );

    await waitFor(() => {
      expect(mockState.startedAceStep).toHaveLength(1);
    });
    expect(mockState.startedAceStep[0]).toMatchObject({
      rootPath: "C:\\AI\\ACE-Step-1.5",
      serverUrl: "http://127.0.0.1:8001",
    });
  });

  it("shows read-only ComfyUI runtime inspection", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.settings }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.settings.runtimeInspect }),
    );

    expect(
      await screen.findByText("ComfyUI runtime inspection"),
    ).toBeInTheDocument();
    expect(screen.getByText("42")).toBeInTheDocument();
    expect(screen.getByText(/Queue running/)).toBeInTheDocument();
    expect(screen.getByText(/CheckpointLoaderSimple/)).toBeInTheDocument();
  });

  it("creates a project and localizes the queued mock job", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.projects }),
    );

    expect(
      screen.getByRole("heading", {
        level: 3,
        name: texts.ja.projects.title,
      }),
    ).toBeInTheDocument();
    expect(screen.getByText(texts.ja.projects.description)).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: texts.ja.projects.refresh }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("heading", {
        level: 3,
        name: texts.ja.projects.catalog,
      }),
    ).toBeInTheDocument();
    const input = screen.getByLabelText(texts.ja.projects.projectName);
    expect(input).toHaveValue(texts.ja.projects.defaultName);
    await userEvent.clear(input);
    await userEvent.type(input, "Test Project");
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.create }),
    );

    expect(await screen.findByText("Test Project")).toBeInTheDocument();
    expect(screen.getByText(texts.ja.projects.created)).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.queue }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.queue.add }),
    );

    expect(await screen.findByText(texts.ja.queue.title)).toBeInTheDocument();
    expect(screen.getByText(texts.ja.queue.description)).toBeInTheDocument();
    expect(screen.getByText(texts.ja.queue.mockAdapter)).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: texts.ja.queue.add }),
    ).toBeInTheDocument();
    expect(
      screen.getByText((content) =>
        content.includes(
          `z-image / ${texts.ja.queue.capabilities.textToImage}`,
        ),
      ),
    ).toBeInTheDocument();
    expect(
      screen.getAllByText(texts.ja.queue.statuses.queued).length,
    ).toBeGreaterThan(0);
    expect(
      screen.queryByText("LocalCreator job queue"),
    ).not.toBeInTheDocument();
    expect(screen.getByText("mock-job-1")).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.sidebar.english }),
    );
    expect(screen.getByText(texts.en.queue.title)).toBeInTheDocument();
    expect(screen.getByText(texts.en.queue.description)).toBeInTheDocument();
    expect(
      screen.getByText((content) =>
        content.includes(
          `z-image / ${texts.en.queue.capabilities.textToImage}`,
        ),
      ),
    ).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole("button", { name: texts.en.nav.projects }),
    );
    expect(
      screen.getByRole("heading", {
        level: 3,
        name: texts.en.projects.title,
      }),
    ).toBeInTheDocument();
    expect(screen.getByText(texts.en.projects.description)).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: texts.en.projects.refresh }),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("button", { name: texts.en.projects.importProject }),
    ).toBeInTheDocument();
  });

  it("renames, imports assets, archives, and restores a project", async () => {
    mockState.projects = [rememberedProject("project-test", "Before")];
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.projects }),
    );
    expect(await screen.findByText("Before")).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.rename }),
    );
    const renameInput = screen.getByDisplayValue("Before");
    await userEvent.clear(renameInput);
    await userEvent.type(renameInput, "After");
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.saveRename }),
    );
    expect(await screen.findByText("After")).toBeInTheDocument();
    expect(screen.getByText(texts.ja.projects.renamed)).toBeInTheDocument();

    mockState.dialogSelection = ["C:\\Media\\reference.png"];
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.importAssets }),
    );
    expect(
      await screen.findByText(
        texts.ja.projects.assetsImported.replace("{count}", "1"),
      ),
    ).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.archive }),
    );
    expect(
      await screen.findByText(texts.ja.projects.archived),
    ).toBeInTheDocument();
    expect(screen.queryByText("After")).not.toBeInTheDocument();

    await userEvent.click(
      screen.getByRole("checkbox", { name: texts.ja.projects.showArchived }),
    );
    expect(await screen.findByText("After")).toBeInTheDocument();
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.restore }),
    );
    expect(
      await screen.findByText(texts.ja.projects.restored),
    ).toBeInTheDocument();
  });

  it("imports an exported LocalCreator project folder", async () => {
    mockState.dialogSelection = "C:\\Exports\\portable.localcreator-project";
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.projects }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.importProject }),
    );

    expect(await screen.findByText("Imported Project")).toBeInTheDocument();
    expect(
      screen.getByText(
        texts.ja.projects.imported.replace("{name}", "Imported Project"),
      ),
    ).toBeInTheDocument();
  });

  it("exports, duplicates, and reports startup job recovery", async () => {
    mockState.projects = [rememberedProject("project-test", "Original")];
    mockState.recoveredJobs = [{ id: "interrupted-job" }];
    mockState.dialogSelection = "C:\\Exports";
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.projects }),
    );

    expect(
      await screen.findByText(
        texts.ja.projects.recoveredJobs.replace("{count}", "1"),
      ),
    ).toBeInTheDocument();
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.exportProject }),
    );
    expect(
      await screen.findByText(
        texts.ja.projects.exported.replace(
          "{path}",
          "C:\\Exports\\test-project.localcreator-project",
        ),
      ),
    ).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.duplicate }),
    );
    expect(
      await screen.findByText(
        texts.ja.projects.copyName.replace("{name}", "Original"),
      ),
    ).toBeInTheDocument();
  });

  it("loads ComfyUI image options and shows a generated image result", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.projects }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.create }),
    );

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.image }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.image.loadModels }),
    );

    expect(
      await screen.findByText("zImageBase_base.safetensors"),
    ).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.image.generate }),
    );

    expect(
      await screen.findByText(texts.ja.image.imageGenerated),
    ).toBeInTheDocument();
    expect(mockState.generatedImages).toHaveLength(1);
    expect(mockState.generatedImages[0]).toMatchObject({
      request: {
        model_source: "diffusion_model",
        diffusion_model: "zImageBase_base.safetensors",
        turbo_model: "z_image_turbo_bf16.safetensors",
        upscale_model: "RealESRGAN_x4plus.safetensors",
        upscale_megapixels: 1,
        turbo_steps: 5,
        turbo_denoise: 0.35,
      },
    });
    expect(screen.getAllByText("result.png")).toHaveLength(2);
    expect(screen.getAllByText(/outputs\/images\/result.png/)).toHaveLength(2);
    const previews = screen.getAllByRole("img", {
      name: /outputs\/images\/result.png/,
    });
    expect(previews).toHaveLength(2);
    const firstPreview = previews[0];
    if (!firstPreview) {
      throw new Error("Expected at least one generated image preview.");
    }
    expect(firstPreview).toHaveAttribute(
      "src",
      expect.stringContaining("asset://"),
    );

    const downloadButtons = screen.getAllByRole("button", {
      name: `${texts.ja.image.download}: result.png`,
    });
    expect(downloadButtons).toHaveLength(2);
    const firstDownload = downloadButtons[0];
    if (!firstDownload) {
      throw new Error("Expected at least one generated image download button.");
    }
    await userEvent.click(firstDownload);
    expect(mockState.downloadedOutputs).toEqual([
      {
        request: {
          source_path:
            "C:\\LocalCreator\\projects\\test-project\\outputs\\images\\result.png",
        },
      },
    ]);
    expect(
      await screen.findByText(
        `${texts.ja.image.downloadComplete}: C:\\Users\\hartm\\Downloads\\result.png`,
      ),
    ).toBeInTheDocument();

    fireEvent.error(firstPreview);
    expect(
      screen.getByText(texts.ja.image.previewLoadFailed),
    ).toBeInTheDocument();
  });

  it("explains why Generate is disabled before a project is selected", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.image }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.image.loadModels }),
    );

    expect(
      (await screen.findAllByText(texts.ja.image.blockerCreateProject)).length,
    ).toBeGreaterThan(0);
    expect(
      screen.getByRole("button", { name: texts.ja.image.generate }),
    ).toBeDisabled();
  });

  it("shows progress feedback while image generation is running", async () => {
    mockState.generateDelayMs = 750;
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.projects }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.create }),
    );

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.image }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.image.loadModels }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.image.generate }),
    );

    expect(
      await screen.findByText(texts.ja.image.generationInProgress),
    ).toBeInTheDocument();
    expect(
      screen.getByText(texts.ja.image.waitingForOutput),
    ).toBeInTheDocument();
    expect(screen.getByText(/waiting_history/)).toBeInTheDocument();
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.image.cancel }),
    );
    expect(mockState.interruptCalls).toBe(1);
    expect(
      (await screen.findAllByText(new RegExp(texts.ja.image.cancelRequested)))
        .length,
    ).toBeGreaterThan(0);
  });

  it("loads persisted gallery outputs from the catalog", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.gallery }),
    );

    expect(await screen.findByText("persisted.png")).toBeInTheDocument();
    expect(
      screen.getByText(/outputs\/images\/persisted.png/),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("img", { name: /outputs\/images\/persisted.png/ }),
    ).toBeInTheDocument();
    expect(screen.getByText(/comfy-z-image-turbo/)).toBeInTheDocument();
  });

  it("previews, downloads, and deletes persisted Gallery media", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.gallery }),
    );

    expect(
      await screen.findByLabelText("outputs/videos/persisted-video.mp4"),
    ).toHaveAttribute(
      "src",
      "asset://C:\\LocalCreator\\projects\\test-project\\outputs\\videos\\persisted-video.mp4",
    );
    expect(
      screen.getByLabelText("outputs/music/persisted-music.mp3"),
    ).toHaveAttribute(
      "src",
      "asset://C:\\LocalCreator\\projects\\test-project\\outputs\\music\\persisted-music.mp3",
    );
    expect(
      screen.getByLabelText("outputs/models3d/persisted-model.glb"),
    ).toBeInTheDocument();
    expect(
      screen.queryByText(texts.ja.gallery.unsupportedPreview),
    ).not.toBeInTheDocument();

    await userEvent.click(
      screen.getByRole("button", {
        name: `${texts.ja.gallery.download}: persisted-video.mp4`,
      }),
    );
    expect(mockState.downloadedOutputs).toContainEqual({
      request: {
        source_path:
          "C:\\LocalCreator\\projects\\test-project\\outputs\\videos\\persisted-video.mp4",
      },
    });

    await userEvent.click(
      screen.getByRole("button", {
        name: `${texts.ja.gallery.download}: persisted-model.glb`,
      }),
    );
    expect(mockState.downloadedOutputs).toContainEqual({
      request: {
        source_path:
          "C:\\LocalCreator\\projects\\test-project\\outputs\\models3d\\persisted-model.glb",
      },
    });

    await userEvent.click(
      screen.getByRole("button", {
        name: `${texts.ja.gallery.delete}: persisted-video.mp4`,
      }),
    );
    expect(screen.getByText(texts.ja.gallery.deleteConfirmBody)).toBeVisible();
    await userEvent.click(
      screen.getByRole("button", {
        name: `${texts.ja.gallery.confirmDelete}: persisted-video.mp4`,
      }),
    );

    expect(mockState.deletedOutputs).toEqual(["persisted-video-artifact"]);
    await waitFor(() => {
      expect(screen.queryByText("persisted-video.mp4")).not.toBeInTheDocument();
    });
    expect(
      screen.getByText(
        `${texts.ja.gallery.deleteComplete}: persisted-video.mp4`,
      ),
    ).toBeInTheDocument();
  });

  it("generates an LTX T2V video and shows the copied output", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.projects }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.create }),
    );

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.video }),
    );
    expect(await screen.findByText(texts.ja.video.title)).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.video.loadOptions }),
    );
    await screen.findByText("gemma_3_12B_it_fp4_mixed.safetensors");

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.video.generate }),
    );

    expect(
      await screen.findByText((content) =>
        content.includes(texts.ja.video.generated),
      ),
    ).toBeInTheDocument();
    expect(mockState.generatedVideos).toHaveLength(1);
    expect(
      screen.getAllByLabelText("outputs/videos/result.mp4").length,
    ).toBeGreaterThan(0);
    expect(
      screen.queryByText("Waiting for mock ComfyUI video history."),
    ).not.toBeInTheDocument();

    const request = mockState.generatedVideos[0] as {
      request: {
        mode: string;
        checkpoint: string;
        text_encoder: string;
        output_format: string;
        negative_prompt: string;
        lora_model: string;
        upscale_model: string;
        seed: number;
        width: number;
        height: number;
      };
    };
    expect(request.request).toMatchObject({
      checkpoint: "ltx-2.3-22b-dev-fp8.safetensors",
      height: 1088,
      lora_model:
        "ltx_2.3_22b_distilled_1.1_lora_dynamic_fro09_avg_rank_111_bf16.safetensors",
      mode: "t2v",
      negative_prompt:
        "blurry, low quality, still frame, frames, watermark, overlay, titles, has blurbox, has subtitles, flickering, morphing, distorted face, unnatural movement",
      output_format: "mp4",
      seed: -1,
      text_encoder: "gemma_3_12B_it_fp4_mixed.safetensors",
      upscale_model: "ltx-2.3-spatial-upscaler-x2-1.1.safetensors",
      width: 1920,
    });
  });

  it("submits an LTX I2V video request with a source image path", async () => {
    render(<App />);

    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.video }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.video.i2v }),
    );
    await waitFor(() => {
      expect(mockState.dragDropHandlers.length).toBeGreaterThan(0);
    });
    await act(async () => {
      mockState.dragDropHandlers.at(-1)?.({
        payload: {
          type: "drop",
          paths: ["C:\\Media\\portrait.png"],
          position: { x: 10, y: 10 },
        },
      });
    });
    expect(
      await screen.findByDisplayValue("C:\\Media\\portrait.png"),
    ).toBeInTheDocument();

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.projects }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.create }),
    );
    await screen.findByText(texts.ja.projects.created);

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.video }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.video.loadOptions }),
    );
    await screen.findByText("gemma_3_12B_it_fp4_mixed.safetensors");
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.video.generate }),
    );

    expect(mockState.generatedVideos).toHaveLength(1);
    const request = mockState.generatedVideos[0] as {
      request: {
        lora_model: string;
        mode: string;
        source_image_path: string;
        source_audio_path: string | null;
        upscale_model: string;
      };
    };
    expect(request.request).toMatchObject({
      mode: "i2v",
      lora_model:
        "ltx_2.3_22b_distilled_1.1_lora_dynamic_fro09_avg_rank_111_bf16.safetensors",
      source_audio_path: null,
      source_image_path: "C:\\Media\\portrait.png",
      upscale_model: "ltx-2.3-spatial-upscaler-x2-1.1.safetensors",
    });
  });

  it("submits an LTX IA2V video request with source image and audio paths", async () => {
    render(<App />);

    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.video }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.video.ia2v }),
    );
    await waitFor(() => {
      expect(mockState.dragDropHandlers.length).toBeGreaterThan(0);
    });
    await act(async () => {
      mockState.dragDropHandlers.at(-1)?.({
        payload: {
          type: "drop",
          paths: ["C:\\Media\\portrait.png", "C:\\Media\\voice.wav"],
          position: { x: 10, y: 10 },
        },
      });
    });
    expect(
      await screen.findByDisplayValue("C:\\Media\\portrait.png"),
    ).toBeInTheDocument();
    expect(
      screen.getByDisplayValue("C:\\Media\\voice.wav"),
    ).toBeInTheDocument();
    const durationInput = screen.getByLabelText(texts.ja.video.duration);
    await userEvent.clear(durationInput);
    await userEvent.type(durationInput, "20");

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.projects }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.create }),
    );
    await screen.findByText(texts.ja.projects.created);

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.video }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.video.loadOptions }),
    );
    await screen.findByText("gemma_3_12B_it_fp4_mixed.safetensors");
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.video.generate }),
    );

    expect(mockState.generatedVideos).toHaveLength(1);
    const request = mockState.generatedVideos[0] as {
      request: {
        lora_model: string;
        mode: string;
        duration_seconds: number;
        source_image_path: string;
        source_audio_path: string;
        upscale_model: string;
      };
    };
    expect(request.request).toMatchObject({
      lora_model:
        "ltx_2.3_22b_distilled_1.1_lora_dynamic_fro09_avg_rank_111_bf16.safetensors",
      mode: "ia2v",
      duration_seconds: 20,
      source_audio_path: "C:\\Media\\voice.wav",
      source_image_path: "C:\\Media\\portrait.png",
      upscale_model: "ltx-2.3-spatial-upscaler-x2-1.1.safetensors",
    });
  });

  it("loads LTX video options and displays model preflight results", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.video }),
    );

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.video.loadOptions }),
    );

    expect(
      await screen.findByText("ltx-2.3-22b-distilled-1.1.safetensors"),
    ).toBeInTheDocument();
    expect(screen.getByText("10Eros_v1_bf16.safetensors")).toBeInTheDocument();
    expect(
      screen.getByText("sulphur_dev_bf16.safetensors"),
    ).toBeInTheDocument();
    expect(
      screen.getByText("gemma_3_12B_it_fp4_mixed.safetensors"),
    ).toBeInTheDocument();
    expect(
      screen.getByText(
        "ltx_2.3_22b_distilled_1.1_lora_dynamic_fro09_avg_rank_111_bf16.safetensors",
      ),
    ).toBeInTheDocument();
    expect(
      screen.getByText("ltx-2.3-spatial-upscaler-x2-1.1.safetensors"),
    ).toBeInTheDocument();
    expect(
      screen.getAllByText(/LTXAVTextEncoderLoader/).length,
    ).toBeGreaterThan(0);
  });

  it("shows an I2V source image thumbnail after file selection", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.video }),
    );

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.video.i2v }),
    );

    const file = new File(["mock-image"], "portrait.png", {
      type: "image/png",
    });
    await userEvent.upload(
      screen.getByLabelText(texts.ja.video.chooseSourceImage),
      file,
    );

    expect(
      await screen.findByAltText(texts.ja.video.sourceImageThumbnail),
    ).toBeInTheDocument();
    expect(
      screen.getByDisplayValue(
        "C:\\LocalCreator\\source-staging\\browser-object.png",
      ),
    ).toBeInTheDocument();
    expect(mockState.stagedBrowserSourceImages).toHaveLength(1);
    expect(mockState.stagedBrowserSourceImages[0]).toMatchObject({
      request: {
        filename: "portrait.png",
        data_url: expect.stringMatching(/^data:image\/png;base64,/),
      },
    });
  });

  it("stages a browser-selected IA2V audio file before generation", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.video }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.video.ia2v }),
    );

    const file = new File(["mock-audio"], "voice.m4a");
    await userEvent.upload(
      screen.getByLabelText(texts.ja.video.chooseSourceAudio),
      file,
    );

    expect(
      await screen.findByDisplayValue(
        "C:\\LocalCreator\\source-staging\\voice.m4a",
      ),
    ).toBeInTheDocument();
    expect(mockState.stagedBrowserSourceAudios).toHaveLength(1);
    expect(mockState.stagedBrowserSourceAudios[0]).toMatchObject({
      request: {
        filename: "voice.m4a",
        data_url: expect.stringMatching(/^data:audio\/mp4;base64,/),
      },
    });
    expect(
      screen.getByLabelText(texts.ja.video.sourceAudioPreview),
    ).toHaveAttribute("src", expect.stringMatching(/^data:audio\/mp4;base64,/));
  });

  it("accepts native IA2V image and audio drag-and-drop paths", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.video }),
    );

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.video.ia2v }),
    );

    await waitFor(() => {
      expect(mockState.dragDropHandlers.length).toBeGreaterThan(0);
    });
    await act(async () => {
      mockState.dragDropHandlers.at(-1)?.({
        payload: {
          type: "drop",
          paths: ["C:\\Media\\portrait.png", "C:\\Media\\voice.wav"],
          position: { x: 10, y: 10 },
        },
      });
    });

    expect(
      await screen.findByAltText(texts.ja.video.sourceImageThumbnail),
    ).toBeInTheDocument();
    expect(
      screen.getByDisplayValue("C:\\Media\\portrait.png"),
    ).toBeInTheDocument();
    expect(
      screen.getByDisplayValue("C:\\Media\\voice.wav"),
    ).toBeInTheDocument();
    expect(
      screen.getByLabelText(texts.ja.video.sourceAudioPreview),
    ).toHaveAttribute("src", "data:audio/wav;base64,bW9jay1hdWRpbw==");
  });

  it("generates ComfyUI ACE-Step music and previews audio", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.projects }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.create }),
    );
    await screen.findByText(texts.ja.projects.created);

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.music }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.music.loadModels }),
    );
    await userEvent.selectOptions(
      await screen.findByLabelText(texts.ja.music.model),
      "ace_step_1.5_turbo_aio.safetensors",
    );
    await userEvent.selectOptions(
      await screen.findByLabelText(texts.ja.music.outputFormat),
      "mp3",
    );
    const lyrics = "[Verse]\nSing through the city lights";
    fireEvent.change(screen.getByLabelText(texts.ja.music.lyrics), {
      target: { value: lyrics },
    });
    const instrumental = screen.getByLabelText(texts.ja.music.instrumental);
    expect(instrumental).not.toBeChecked();
    expect(instrumental).toBeDisabled();
    const duration = screen.getByLabelText(texts.ja.music.duration);
    await userEvent.clear(duration);
    await userEvent.type(duration, "60");
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.music.generate }),
    );

    expect(
      await screen.findByText((content) =>
        content.includes(texts.ja.music.generated),
      ),
    ).toBeInTheDocument();
    expect(mockState.generatedMusic).toHaveLength(1);
    const request = mockState.generatedMusic[0] as {
      request: {
        server_url: string;
        project_id: string;
        checkpoint: string;
        style_prompt: string;
        lyrics: string;
        instrumental: boolean;
        duration_seconds: number;
        output_format: string;
        seed: number;
      };
    };
    expect(request.request).toMatchObject({
      duration_seconds: 60,
      instrumental: false,
      lyrics,
      checkpoint: "ace_step_1.5_turbo_aio.safetensors",
      output_format: "mp3",
      project_id: "project-test",
      server_url: "http://127.0.0.1:8188",
      seed: -1,
    });
    expect(request.request.style_prompt).toContain("cinematic");
    expect(screen.getByText("result.mp3")).toBeInTheDocument();
    expect(
      screen.getByLabelText("outputs/music/result.mp3"),
    ).toBeInTheDocument();
  });

  it("generates a Hunyuan3D GLB model through Existing ComfyUI", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.projects }),
    );
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.projects.create }),
    );
    await screen.findByText(texts.ja.projects.created);

    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.nav.threeD }),
    );
    expect(await screen.findByText(texts.ja.model3d.title)).toBeInTheDocument();
    await waitFor(() => {
      expect(mockState.dragDropHandlers.length).toBeGreaterThan(0);
    });
    await act(async () => {
      mockState.dragDropHandlers.at(-1)?.({
        payload: {
          type: "drop",
          paths: ["C:\\Media\\object.png"],
          position: { x: 10, y: 10 },
        },
      });
    });
    expect(
      await screen.findByDisplayValue("C:\\Media\\object.png"),
    ).toBeInTheDocument();
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.model3d.loadModels }),
    );
    await screen.findByDisplayValue("hunyuan_3d_v2.1.safetensors");
    await userEvent.click(
      screen.getByRole("button", { name: texts.ja.model3d.generate }),
    );

    expect(
      await screen.findByText((content) =>
        content.includes(texts.ja.model3d.generated),
      ),
    ).toBeInTheDocument();
    expect(mockState.generatedModels).toHaveLength(1);
    const request = mockState.generatedModels[0] as {
      request: {
        project_id: string;
        source_image_path: string;
        checkpoint: string;
        output_format: string;
        server_url: string;
      };
    };
    expect(request.request).toMatchObject({
      output_format: "glb",
      project_id: "project-test",
      checkpoint: "hunyuan_3d_v2.1.safetensors",
      server_url: "http://127.0.0.1:8188",
      source_image_path: "C:\\Media\\object.png",
    });
    expect(screen.getAllByText("model.glb").length).toBeGreaterThan(0);
    expect(screen.getAllByText(/Triangles: 12/).length).toBeGreaterThan(0);
  });

  it("stages a browser-selected 3D source image before generation", async () => {
    render(<App />);
    await userEvent.click(
      await screen.findByRole("button", { name: texts.ja.nav.threeD }),
    );
    const sourceImageInput = document.querySelector<HTMLInputElement>(
      'input[type="file"][accept="image/*"]',
    );
    expect(sourceImageInput).not.toBeNull();

    const file = new File(["source-image"], "object.png", {
      type: "image/png",
    });
    await act(async () => {
      fireEvent.change(sourceImageInput!, { target: { files: [file] } });
    });

    expect(
      await screen.findByDisplayValue(
        "C:\\LocalCreator\\source-staging\\browser-object.png",
      ),
    ).toBeInTheDocument();
    expect(mockState.stagedBrowserSourceImages).toHaveLength(1);
    expect(mockState.stagedBrowserSourceImages[0]).toMatchObject({
      request: {
        filename: "object.png",
        data_url: expect.stringMatching(/^data:image\/png;base64,/),
      },
    });
  });
});
