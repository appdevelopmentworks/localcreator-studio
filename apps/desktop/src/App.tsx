import { useEffect, useMemo, useState } from "react";
import {
  Box,
  CheckCircle2,
  Clock3,
  Cuboid,
  FolderPlus,
  FolderKanban,
  Gauge,
  Home,
  Image,
  Loader2,
  Music,
  PlayCircle,
  Plug,
  Plus,
  RefreshCw,
  Save,
  Settings,
  Sparkles,
  TestTube2,
  Video,
  XCircle,
} from "lucide-react";
import { motion } from "framer-motion";
import { convertFileSrc } from "@tauri-apps/api/core";

import {
  loadPluginRegistry,
  summarizePluginPreflight,
} from "@localcreator/plugin-sdk";
import {
  MockPromptProvider,
  promptProfiles,
} from "@localcreator/prompt-enhancer";
import {
  PROMPT_ENHANCER_MODES,
  defaultAppConfig,
  type AppConfig,
  type CatalogJob,
  type ComfyConnectionResult,
  type ComfyImageGenerationOptions,
  type ComfyRuntimeInspectionResult,
  type GeneratedImageOutput,
  type GenerateComfyCheckpointImageResult,
  type GenerationJob,
  type GenerationJobState,
  type PromptEnhancementResult,
  type PromptEnhancerMode,
  type PromptProfileId,
  type ProjectSummary,
} from "@localcreator/shared-types";
import {
  advanceMockQueue,
  createMockGenerationJob,
  requestCancelJob,
} from "@localcreator/workflow-core";

import appIcon from "../src-tauri/icons/128x128.png";
import { builtinPluginSources } from "./data/builtinPluginSources";
import { text } from "./i18n/ja";
import {
  createProject,
  generateComfyCheckpointImage,
  inspectComfyUiRuntime,
  listComfyImageOptions,
  listGenerationJobs,
  listProjects,
  loadAppConfig,
  saveAppConfig,
  testComfyUiConnection,
} from "./lib/desktopApi";

type ViewId =
  | "home"
  | "image"
  | "video"
  | "music"
  | "threeD"
  | "projects"
  | "queue"
  | "gallery"
  | "settings";

interface CheckpointImageFormState {
  projectId: string;
  checkpoint: string;
  prompt: string;
  negativePrompt: string;
  seed: number;
  width: number;
  height: number;
  steps: number;
  cfg: number;
  samplerName: string;
  scheduler: string;
}

const defaultImageForm: CheckpointImageFormState = {
  projectId: "",
  checkpoint: "",
  prompt:
    "A calm creator studio desk, soft morning light, detailed illustration",
  negativePrompt: "blurry, low quality, distorted",
  seed: 1,
  width: 512,
  height: 512,
  steps: 20,
  cfg: 7,
  samplerName: "euler",
  scheduler: "normal",
};

const navigation: Array<{ id: ViewId; label: string; icon: typeof Home }> = [
  { id: "home", label: text.nav.home, icon: Home },
  { id: "image", label: text.nav.image, icon: Image },
  { id: "video", label: text.nav.video, icon: Video },
  { id: "music", label: text.nav.music, icon: Music },
  { id: "threeD", label: text.nav.threeD, icon: Cuboid },
  { id: "projects", label: text.nav.projects, icon: FolderKanban },
  { id: "queue", label: text.nav.queue, icon: Gauge },
  { id: "gallery", label: text.nav.gallery, icon: Box },
  { id: "settings", label: text.nav.settings, icon: Settings },
];

const placeholderDetails: Record<ViewId, { lead: string; items: string[] }> = {
  home: {
    lead: "Phase 0/1では、生成前の基盤を確認できます。ComfyUI接続、プラグインManifest、Prompt Enhancerモックをこのビルドで検証します。",
    items: [
      "Windows 11 + NVIDIA GPU MVP",
      "外部ComfyUIはユーザー所有として扱う",
      "実生成・モデルダウンロードは未実装",
    ],
  },
  image: {
    lead: "Z-Image、FLUX.2、Image UpscaleのプラグインManifestを読み込むための入口です。",
    items: [
      "T2Iと参照画像ワークフローはPlugin-firstで追加",
      "モデル検出とワークフロー送信は次フェーズ",
      "Prompt Enhancerプロファイルをモデル別に選択",
    ],
  },
  video: {
    lead: "LTX-2.3 T2V/I2V/IA2VのプロファイルとManifestを確認する領域です。",
    items: [
      "IA2Vは音声タイミングを尊重",
      "I2Vは画像の人物・服装を再記述しない",
      "キュー投入は未実装",
    ],
  },
  music: {
    lead: "ACE-Step 1.5は隔離エンジンのprocess adapterとして扱います。",
    items: [
      "ComfyUI Pythonへ依存を入れない",
      "歌詞・スタイル・尺の入力UIは次フェーズ",
      "実エンジン起動は未実装",
    ],
  },
  threeD: {
    lead: "Hunyuan3D 2.1は画像からGLBを作るMVP対象ですが、今回はManifestと画面枠のみです。",
    items: [
      "PBR texture生成はPhase 2",
      "Three.jsプレビューは次の縦切り",
      "画像・出力は非破壊で扱う",
    ],
  },
  projects: {
    lead: "プロジェクト、アセット、出力管理はSQLiteとプロジェクトフォルダーで構成します。",
    items: [
      "バイナリはDBに保存しない",
      "元素材は上書きしない",
      "今回DB migrationは未実装",
    ],
  },
  queue: {
    lead: "GPUを使うLocalCreatorジョブはMVPで1本ずつ実行します。",
    items: [
      "外部ComfyUIジョブは所有しない",
      "キャンセル・復旧は次フェーズ",
      "現在は空の基盤ビュー",
    ],
  },
  gallery: {
    lead: "生成物、メタデータ、Prompt Enhancer結果を横断検索する将来ビューです。",
    items: [
      "出力登録は実生成縦切りで追加",
      "APIキーはエクスポート対象外",
      "サムネイル生成は未実装",
    ],
  },
  settings: {
    lead: "既存ComfyUI接続とPrompt Enhancer基盤を設定します。",
    items: [
      "設定はTauri/Rust境界で保存",
      "APIキーは同じJSONへ保存しない",
      "接続テストは /system_stats のみ",
    ],
  },
};

const samplePrompt = "雨の東京で女性がゆっくり振り返り、カメラが少しだけ近づく";

export function App() {
  const [activeView, setActiveView] = useState<ViewId>("home");
  const [config, setConfig] = useState<AppConfig>(() => defaultAppConfig());
  const [loadingConfig, setLoadingConfig] = useState(true);
  const [saveMessage, setSaveMessage] = useState<string | null>(null);
  const [connectionResult, setConnectionResult] =
    useState<ComfyConnectionResult | null>(null);
  const [testingConnection, setTestingConnection] = useState(false);
  const [runtimeInspection, setRuntimeInspection] =
    useState<ComfyRuntimeInspectionResult | null>(null);
  const [inspectingRuntime, setInspectingRuntime] = useState(false);
  const [promptInput, setPromptInput] = useState(samplePrompt);
  const [promptMode, setPromptMode] = useState<PromptEnhancerMode>("enhance");
  const [profileId, setProfileId] = useState<PromptProfileId>("ltx-2.3-t2v");
  const [enhancementResult, setEnhancementResult] =
    useState<PromptEnhancementResult | null>(null);
  const [projects, setProjects] = useState<ProjectSummary[]>([]);
  const [projectName, setProjectName] = useState("Demo Project");
  const [projectMessage, setProjectMessage] = useState<string | null>(null);
  const [loadingProjects, setLoadingProjects] = useState(true);
  const [creatingProject, setCreatingProject] = useState(false);
  const [jobs, setJobs] = useState<GenerationJob[]>([]);
  const [catalogJobs, setCatalogJobs] = useState<CatalogJob[]>([]);
  const [imageForm, setImageForm] =
    useState<CheckpointImageFormState>(defaultImageForm);
  const [imageOptions, setImageOptions] =
    useState<ComfyImageGenerationOptions | null>(null);
  const [loadingImageOptions, setLoadingImageOptions] = useState(false);
  const [generatingImage, setGeneratingImage] = useState(false);
  const [imageMessage, setImageMessage] = useState<string | null>(null);
  const [imageResult, setImageResult] =
    useState<GenerateComfyCheckpointImageResult | null>(null);
  const [generatedOutputs, setGeneratedOutputs] = useState<
    GeneratedImageOutput[]
  >([]);

  const pluginRegistry = useMemo(
    () => loadPluginRegistry(builtinPluginSources),
    [],
  );
  const requiredComfyNodes = useMemo(
    () => collectRequiredComfyNodes(pluginRegistry),
    [pluginRegistry],
  );

  useEffect(() => {
    let alive = true;

    loadAppConfig()
      .then((loaded) => {
        if (!alive) {
          return;
        }
        setConfig({ ...defaultAppConfig(), ...loaded });
        const loadedView = loaded.ui.active_view as ViewId;
        if (navigation.some((item) => item.id === loadedView)) {
          setActiveView(loadedView);
        }
      })
      .finally(() => {
        if (alive) {
          setLoadingConfig(false);
        }
      });

    return () => {
      alive = false;
    };
  }, []);

  useEffect(() => {
    let alive = true;

    listProjects()
      .then((loaded) => {
        if (alive) {
          setProjects(loaded);
        }
      })
      .catch((error) => {
        if (alive) {
          setProjectMessage(
            `Projects could not be loaded: ${safeMessage(error)}`,
          );
        }
      })
      .finally(() => {
        if (alive) {
          setLoadingProjects(false);
        }
      });

    return () => {
      alive = false;
    };
  }, []);

  useEffect(() => {
    let alive = true;

    listGenerationJobs()
      .then((loaded) => {
        if (alive) {
          setCatalogJobs(loaded);
        }
      })
      .catch(() => {
        if (alive) {
          setCatalogJobs([]);
        }
      });

    return () => {
      alive = false;
    };
  }, []);

  useEffect(() => {
    if (imageForm.projectId !== "" || projects.length === 0) {
      return;
    }

    setImageForm((current) => ({
      ...current,
      projectId: projects[0]?.manifest.id ?? "",
    }));
  }, [imageForm.projectId, projects]);

  useEffect(() => {
    const hasActiveJob = jobs.some((job) =>
      ["queued", "running", "cancel_requested"].includes(job.status),
    );
    if (!hasActiveJob) {
      return;
    }

    const timer = window.setInterval(() => {
      setJobs((current) => advanceMockQueue(current));
    }, 900);

    return () => window.clearInterval(timer);
  }, [jobs]);

  function updateComfyField(
    field: keyof AppConfig["comfy_ui"],
    value: string | boolean,
  ) {
    setConfig((current) => ({
      ...current,
      comfy_ui: {
        ...current.comfy_ui,
        [field]: value,
      },
    }));
  }

  async function handleSave() {
    setSaveMessage(null);
    try {
      const next = await saveAppConfig({
        ...config,
        ui: { active_view: activeView },
      });
      setConfig(next);
      setSaveMessage(text.settings.saved);
    } catch {
      setSaveMessage(text.settings.notSaved);
    }
  }

  async function handleConnectionTest() {
    setTestingConnection(true);
    setConnectionResult(null);
    setRuntimeInspection(null);
    try {
      const result = await testComfyUiConnection(config.comfy_ui.server_url);
      setConnectionResult(result);
    } finally {
      setTestingConnection(false);
    }
  }

  async function handleRuntimeInspection() {
    setInspectingRuntime(true);
    try {
      const result = await inspectComfyUiRuntime(
        config.comfy_ui.server_url,
        requiredComfyNodes,
      );
      setRuntimeInspection(result);
      setConnectionResult(result.connection);
    } finally {
      setInspectingRuntime(false);
    }
  }

  function updateImageField<K extends keyof CheckpointImageFormState>(
    field: K,
    value: CheckpointImageFormState[K],
  ) {
    setImageForm((current) => ({
      ...current,
      [field]: value,
    }));
  }

  async function handleLoadImageOptions() {
    setLoadingImageOptions(true);
    setImageMessage(null);
    try {
      const options = await listComfyImageOptions(config.comfy_ui.server_url);
      setImageOptions(options);
      setImageForm((current) => ({
        ...current,
        checkpoint: chooseOption(current.checkpoint, options.checkpoints),
        samplerName: chooseOption(
          current.samplerName,
          options.samplers,
          "euler",
        ),
        scheduler: chooseOption(
          current.scheduler,
          options.schedulers,
          "normal",
        ),
      }));
      setImageMessage(`${options.title}: ${options.message}`);
    } catch (error) {
      setImageMessage(
        `Image options could not be loaded: ${safeMessage(error)}`,
      );
    } finally {
      setLoadingImageOptions(false);
    }
  }

  async function handleGenerateImage() {
    setImageMessage(null);
    setImageResult(null);

    if (imageForm.projectId === "") {
      setImageMessage("Create or select a project before generating an image.");
      return;
    }
    if (imageForm.checkpoint === "") {
      setImageMessage("Load ComfyUI models and select a checkpoint first.");
      return;
    }
    if (imageForm.prompt.trim() === "") {
      setImageMessage("Enter a prompt before generating an image.");
      return;
    }

    setGeneratingImage(true);
    try {
      const result = await generateComfyCheckpointImage({
        server_url: config.comfy_ui.server_url,
        project_id: imageForm.projectId,
        checkpoint: imageForm.checkpoint,
        prompt: imageForm.prompt,
        negative_prompt: imageForm.negativePrompt,
        seed: imageForm.seed,
        width: imageForm.width,
        height: imageForm.height,
        steps: imageForm.steps,
        cfg: imageForm.cfg,
        sampler_name: imageForm.samplerName,
        scheduler: imageForm.scheduler,
      });
      setImageResult(result);
      setImageMessage(`${result.title}: ${result.message}`);
      if (result.outputs.length > 0) {
        setGeneratedOutputs((current) => mergeOutputs(current, result.outputs));
      }
      setCatalogJobs(await listGenerationJobs());
    } catch (error) {
      setImageMessage(`Image generation failed: ${safeMessage(error)}`);
    } finally {
      setGeneratingImage(false);
    }
  }

  async function handleMockEnhance() {
    const provider = new MockPromptProvider();
    const result = await provider.enhance({
      mode: promptMode,
      profile_id: profileId,
      original_prompt: promptInput,
      input_language: "ja",
      protected_literals: [],
      provider: "mock",
      model_id: "mock-local",
    });
    setEnhancementResult(result);
  }

  async function handleRefreshProjects() {
    setLoadingProjects(true);
    setProjectMessage(null);
    try {
      setProjects(await listProjects());
      setCatalogJobs(await listGenerationJobs());
    } catch (error) {
      setProjectMessage(`Projects could not be loaded: ${safeMessage(error)}`);
    } finally {
      setLoadingProjects(false);
    }
  }

  async function handleCreateProject() {
    setCreatingProject(true);
    setProjectMessage(null);
    try {
      const created = await createProject({ name: projectName });
      setProjects((current) => [
        created,
        ...current.filter(
          (project) => project.manifest.id !== created.manifest.id,
        ),
      ]);
      setImageForm((current) => ({
        ...current,
        projectId: current.projectId || created.manifest.id,
      }));
      setProjectName("");
      setProjectMessage("Project created.");
    } catch (error) {
      setProjectMessage(`Project could not be created: ${safeMessage(error)}`);
    } finally {
      setCreatingProject(false);
    }
  }

  function handleCreateMockJob(projectId?: string) {
    const project =
      projects.find((candidate) => candidate.manifest.id === projectId) ??
      projects[0];
    if (project === undefined) {
      setProjectMessage("Create a project before adding a mock job.");
      setActiveView("projects");
      return;
    }

    setJobs((current) => [
      ...current,
      createMockGenerationJob({
        projectId: project.manifest.id,
        jobType: "image",
        pluginId: "z-image",
        pluginVersion: "0.1.0",
        capability: "text-to-image",
        prompt: "Mock image generation prompt",
      }),
    ]);
    setActiveView("queue");
  }

  function handleCancelJob(jobId: string) {
    setJobs((current) => requestCancelJob(current, jobId));
  }

  return (
    <div className="flex min-h-screen bg-background text-foreground">
      <aside className="flex w-64 shrink-0 flex-col border-r border-border bg-white px-4 py-5">
        <div className="mb-7 flex items-center gap-3 px-2">
          <img
            alt=""
            aria-hidden="true"
            className="h-10 w-10 rounded-md object-cover shadow-sm"
            src={appIcon}
          />
          <div>
            <h1 className="text-base font-semibold leading-5">
              {text.appName}
            </h1>
            <p className="mt-1 text-xs text-slate-500">Foundation</p>
          </div>
        </div>

        <nav aria-label="Primary" className="space-y-1">
          {navigation.map((item) => {
            const Icon = item.icon;
            const active = activeView === item.id;
            return (
              <button
                key={item.id}
                className={`flex h-10 w-full items-center gap-3 rounded-md px-3 text-left text-sm transition ${
                  active
                    ? "bg-slate-900 text-white"
                    : "text-slate-700 hover:bg-slate-100"
                }`}
                type="button"
                onClick={() => setActiveView(item.id)}
              >
                <Icon aria-hidden="true" size={18} />
                <span>{item.label}</span>
              </button>
            );
          })}
        </nav>

        <div className="mt-auto rounded-md border border-border bg-slate-50 p-3 text-xs leading-5 text-slate-600">
          <p className="font-medium text-slate-900">127.0.0.1 default</p>
          <p>ローカルサービスは初期設定でloopbackのみを対象にします。</p>
        </div>
      </aside>

      <main className="flex min-w-0 flex-1 flex-col">
        <header className="border-b border-border bg-white px-8 py-5">
          <p className="text-sm text-slate-500">{text.appSubtitle}</p>
          <h2 className="mt-1 text-2xl font-semibold tracking-normal">
            {viewTitle(activeView)}
          </h2>
        </header>

        <motion.section
          key={activeView}
          animate={{ opacity: 1, y: 0 }}
          className="min-h-0 flex-1 overflow-auto px-8 py-6"
          initial={{ opacity: 0, y: 8 }}
          transition={{ duration: 0.18 }}
        >
          {activeView === "settings" ? (
            <SettingsView
              config={config}
              connectionResult={connectionResult}
              enhancementResult={enhancementResult}
              loadingConfig={loadingConfig}
              onComfyFieldChange={updateComfyField}
              onConnectionTest={handleConnectionTest}
              onMockEnhance={handleMockEnhance}
              onModeChange={setPromptMode}
              onProfileChange={setProfileId}
              onPromptInputChange={setPromptInput}
              onRuntimeInspection={handleRuntimeInspection}
              onSave={handleSave}
              pluginRegistry={pluginRegistry}
              profileId={profileId}
              promptInput={promptInput}
              promptMode={promptMode}
              runtimeInspection={runtimeInspection}
              saveMessage={saveMessage}
              inspectingRuntime={inspectingRuntime}
              testingConnection={testingConnection}
            />
          ) : activeView === "image" ? (
            <ImageGenerationView
              config={config}
              form={imageForm}
              generatedOutputs={generatedOutputs}
              generatingImage={generatingImage}
              imageMessage={imageMessage}
              imageOptions={imageOptions}
              imageResult={imageResult}
              loadingImageOptions={loadingImageOptions}
              projects={projects}
              onGenerateImage={handleGenerateImage}
              onImageFieldChange={updateImageField}
              onLoadImageOptions={handleLoadImageOptions}
            />
          ) : activeView === "projects" ? (
            <ProjectsView
              creatingProject={creatingProject}
              loadingProjects={loadingProjects}
              projectMessage={projectMessage}
              projectName={projectName}
              projects={projects}
              onCreateMockJob={handleCreateMockJob}
              onCreateProject={handleCreateProject}
              onProjectNameChange={setProjectName}
              onRefreshProjects={handleRefreshProjects}
            />
          ) : activeView === "queue" ? (
            <QueueView
              catalogJobs={catalogJobs}
              jobs={jobs}
              projects={projects}
              onCancelJob={handleCancelJob}
              onCreateMockJob={handleCreateMockJob}
            />
          ) : activeView === "gallery" ? (
            <GalleryView outputs={generatedOutputs} />
          ) : (
            <PlaceholderView
              id={activeView}
              pluginCount={pluginRegistry.valid.length}
            />
          )}
        </motion.section>
      </main>
    </div>
  );
}

interface SettingsViewProps {
  config: AppConfig;
  loadingConfig: boolean;
  saveMessage: string | null;
  connectionResult: ComfyConnectionResult | null;
  runtimeInspection: ComfyRuntimeInspectionResult | null;
  testingConnection: boolean;
  inspectingRuntime: boolean;
  pluginRegistry: ReturnType<typeof loadPluginRegistry>;
  promptInput: string;
  promptMode: PromptEnhancerMode;
  profileId: PromptProfileId;
  enhancementResult: PromptEnhancementResult | null;
  onComfyFieldChange: (
    field: keyof AppConfig["comfy_ui"],
    value: string | boolean,
  ) => void;
  onSave: () => Promise<void>;
  onConnectionTest: () => Promise<void>;
  onRuntimeInspection: () => Promise<void>;
  onPromptInputChange: (value: string) => void;
  onModeChange: (mode: PromptEnhancerMode) => void;
  onProfileChange: (profileId: PromptProfileId) => void;
  onMockEnhance: () => Promise<void>;
}

interface ProjectsViewProps {
  projects: ProjectSummary[];
  projectName: string;
  projectMessage: string | null;
  loadingProjects: boolean;
  creatingProject: boolean;
  onProjectNameChange: (value: string) => void;
  onCreateProject: () => Promise<void>;
  onRefreshProjects: () => Promise<void>;
  onCreateMockJob: (projectId?: string) => void;
}

interface ImageGenerationViewProps {
  config: AppConfig;
  projects: ProjectSummary[];
  form: CheckpointImageFormState;
  imageOptions: ComfyImageGenerationOptions | null;
  imageResult: GenerateComfyCheckpointImageResult | null;
  generatedOutputs: GeneratedImageOutput[];
  imageMessage: string | null;
  loadingImageOptions: boolean;
  generatingImage: boolean;
  onImageFieldChange: <K extends keyof CheckpointImageFormState>(
    field: K,
    value: CheckpointImageFormState[K],
  ) => void;
  onLoadImageOptions: () => Promise<void>;
  onGenerateImage: () => Promise<void>;
}

function ImageGenerationView(props: ImageGenerationViewProps) {
  const canGenerate =
    props.projects.length > 0 &&
    props.form.checkpoint !== "" &&
    props.form.prompt.trim() !== "" &&
    !props.generatingImage;

  return (
    <div className="space-y-6">
      <section className="surface p-5">
        <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
          <div>
            <h3 className="text-lg font-semibold">
              Existing ComfyUI image generation
            </h3>
            <p className="mt-1 text-sm text-slate-500">
              {props.config.comfy_ui.server_url}
            </p>
          </div>
          <div className="flex gap-2">
            <button
              className="inline-flex h-10 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-60"
              disabled={props.loadingImageOptions}
              type="button"
              onClick={props.onLoadImageOptions}
            >
              {props.loadingImageOptions ? (
                <Loader2
                  aria-hidden="true"
                  className="animate-spin"
                  size={16}
                />
              ) : (
                <RefreshCw aria-hidden="true" size={16} />
              )}
              Load models
            </button>
            <button
              className="inline-flex h-10 items-center gap-2 rounded-md bg-slate-900 px-3 text-sm text-white hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-60"
              disabled={!canGenerate}
              type="button"
              onClick={props.onGenerateImage}
            >
              {props.generatingImage ? (
                <Loader2
                  aria-hidden="true"
                  className="animate-spin"
                  size={16}
                />
              ) : (
                <PlayCircle aria-hidden="true" size={16} />
              )}
              Generate
            </button>
          </div>
        </div>

        <div className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_320px]">
          <div className="space-y-4">
            <div className="grid gap-4 lg:grid-cols-2">
              <label className="block text-sm font-medium text-slate-700">
                Project
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={props.form.projectId}
                  onChange={(event) =>
                    props.onImageFieldChange("projectId", event.target.value)
                  }
                >
                  {props.projects.length === 0 ? (
                    <option value="">No project</option>
                  ) : null}
                  {props.projects.map((project) => (
                    <option
                      key={project.manifest.id}
                      value={project.manifest.id}
                    >
                      {project.manifest.name}
                    </option>
                  ))}
                </select>
              </label>

              <label className="block text-sm font-medium text-slate-700">
                Checkpoint
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={props.form.checkpoint}
                  onChange={(event) =>
                    props.onImageFieldChange("checkpoint", event.target.value)
                  }
                >
                  {props.imageOptions?.checkpoints.length ? null : (
                    <option value="">Load models first</option>
                  )}
                  {props.imageOptions?.checkpoints.map((checkpoint) => (
                    <option key={checkpoint} value={checkpoint}>
                      {checkpoint}
                    </option>
                  ))}
                </select>
              </label>
            </div>

            <label className="block text-sm font-medium text-slate-700">
              Prompt
              <textarea
                className="mt-2 min-h-28 w-full resize-y rounded-md border border-border bg-white p-3 text-sm"
                value={props.form.prompt}
                onChange={(event) =>
                  props.onImageFieldChange("prompt", event.target.value)
                }
              />
            </label>

            <label className="block text-sm font-medium text-slate-700">
              Negative prompt
              <textarea
                className="mt-2 min-h-20 w-full resize-y rounded-md border border-border bg-white p-3 text-sm"
                value={props.form.negativePrompt}
                onChange={(event) =>
                  props.onImageFieldChange("negativePrompt", event.target.value)
                }
              />
            </label>

            <div className="grid gap-4 md:grid-cols-3">
              <NumberField
                label="Seed"
                min={0}
                step={1}
                value={props.form.seed}
                onChange={(value) => props.onImageFieldChange("seed", value)}
              />
              <NumberField
                label="Width"
                min={64}
                step={8}
                value={props.form.width}
                onChange={(value) => props.onImageFieldChange("width", value)}
              />
              <NumberField
                label="Height"
                min={64}
                step={8}
                value={props.form.height}
                onChange={(value) => props.onImageFieldChange("height", value)}
              />
              <NumberField
                label="Steps"
                min={1}
                step={1}
                value={props.form.steps}
                onChange={(value) => props.onImageFieldChange("steps", value)}
              />
              <NumberField
                label="CFG"
                min={1}
                step={0.5}
                value={props.form.cfg}
                onChange={(value) => props.onImageFieldChange("cfg", value)}
              />
              <label className="block text-sm font-medium text-slate-700">
                Sampler
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={props.form.samplerName}
                  onChange={(event) =>
                    props.onImageFieldChange("samplerName", event.target.value)
                  }
                >
                  {optionList(
                    props.imageOptions?.samplers,
                    props.form.samplerName,
                  ).map((sampler) => (
                    <option key={sampler} value={sampler}>
                      {sampler}
                    </option>
                  ))}
                </select>
              </label>
              <label className="block text-sm font-medium text-slate-700 md:col-span-2">
                Scheduler
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={props.form.scheduler}
                  onChange={(event) =>
                    props.onImageFieldChange("scheduler", event.target.value)
                  }
                >
                  {optionList(
                    props.imageOptions?.schedulers,
                    props.form.scheduler,
                  ).map((scheduler) => (
                    <option key={scheduler} value={scheduler}>
                      {scheduler}
                    </option>
                  ))}
                </select>
              </label>
            </div>
          </div>

          <div className="space-y-4">
            <StatusPanel
              message={props.imageMessage}
              options={props.imageOptions}
              result={props.imageResult}
            />
            {props.imageResult?.outputs.map((output) => (
              <GeneratedOutputPreview
                key={output.artifact.id}
                output={output}
              />
            ))}
          </div>
        </div>
      </section>

      <GalleryView outputs={props.generatedOutputs} />
    </div>
  );
}

function NumberField({
  label,
  min,
  step,
  value,
  onChange,
}: {
  label: string;
  min: number;
  step: number;
  value: number;
  onChange: (value: number) => void;
}) {
  return (
    <label className="block text-sm font-medium text-slate-700">
      {label}
      <input
        className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
        min={min}
        step={step}
        type="number"
        value={value}
        onChange={(event) => onChange(Number(event.target.value))}
      />
    </label>
  );
}

function StatusPanel({
  message,
  options,
  result,
}: {
  message: string | null;
  options: ComfyImageGenerationOptions | null;
  result: GenerateComfyCheckpointImageResult | null;
}) {
  const ok = result?.ok ?? options?.ok ?? null;
  const tone =
    ok === true
      ? "border-emerald-200 bg-emerald-50"
      : ok === false
        ? "border-rose-200 bg-rose-50"
        : "border-border bg-slate-50";

  return (
    <div className={`rounded-md border p-4 text-sm ${tone}`}>
      <div className="flex items-center gap-2">
        <span
          className={`status-dot ${
            ok === true
              ? "bg-success"
              : ok === false
                ? "bg-danger"
                : "bg-slate-300"
          }`}
        />
        <p className="font-medium text-slate-900">
          {result?.title ?? options?.title ?? "Ready"}
        </p>
      </div>
      {message ? <p className="mt-2 text-slate-700">{message}</p> : null}
      {options?.missing_nodes.length ? (
        <p className="mt-2 text-xs text-rose-800">
          Missing nodes: {options.missing_nodes.join(", ")}
        </p>
      ) : null}
      {result?.prompt_id ? (
        <p className="mt-2 text-xs text-slate-500">
          Prompt ID: {result.prompt_id}
        </p>
      ) : null}
      {result?.technical_details ? (
        <p className="mt-2 break-words text-xs text-slate-600">
          {result.technical_details}
        </p>
      ) : null}
    </div>
  );
}

function GeneratedOutputPreview({ output }: { output: GeneratedImageOutput }) {
  return (
    <div className="rounded-md border border-border bg-white p-3">
      <img
        alt={output.artifact.relative_path}
        className="aspect-square w-full rounded-md border border-border object-contain"
        src={convertFileSrc(output.absolute_path)}
      />
      <p className="mt-3 truncate text-sm font-medium text-slate-900">
        {output.source.filename}
      </p>
      <p className="mt-1 break-words text-xs text-slate-500">
        {output.artifact.relative_path}
      </p>
      <p className="mt-1 break-words text-xs text-slate-400">
        {output.absolute_path}
      </p>
    </div>
  );
}

function ProjectsView(props: ProjectsViewProps) {
  return (
    <div className="space-y-6">
      <section className="surface p-5">
        <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
          <div>
            <h3 className="text-lg font-semibold">Projects</h3>
            <p className="mt-1 text-sm text-slate-500">
              App-owned project folders are created under the local data
              directory for this Milestone 1 slice.
            </p>
          </div>
          <button
            className="inline-flex h-10 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-60"
            disabled={props.loadingProjects}
            type="button"
            onClick={props.onRefreshProjects}
          >
            <RefreshCw
              aria-hidden="true"
              className={props.loadingProjects ? "animate-spin" : undefined}
              size={16}
            />
            Refresh
          </button>
        </div>

        <div className="grid gap-3 md:grid-cols-[minmax(0,1fr)_auto]">
          <label className="block text-sm font-medium text-slate-700">
            Project name
            <input
              className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm text-slate-900 placeholder:text-slate-400"
              placeholder="New creator project"
              value={props.projectName}
              onChange={(event) =>
                props.onProjectNameChange(event.target.value)
              }
            />
          </label>
          <button
            className="mt-7 inline-flex h-10 items-center justify-center gap-2 rounded-md bg-slate-900 px-3 text-sm text-white hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-60"
            disabled={props.creatingProject || props.projectName.trim() === ""}
            type="button"
            onClick={props.onCreateProject}
          >
            {props.creatingProject ? (
              <Loader2 aria-hidden="true" className="animate-spin" size={16} />
            ) : (
              <FolderPlus aria-hidden="true" size={16} />
            )}
            Create
          </button>
        </div>

        {props.projectMessage ? (
          <p className="mt-4 text-sm text-slate-700">{props.projectMessage}</p>
        ) : null}
      </section>

      <section className="surface overflow-hidden">
        <div className="border-b border-border px-5 py-4">
          <h3 className="text-lg font-semibold">Project catalog</h3>
        </div>
        {props.projects.length === 0 ? (
          <div className="p-5 text-sm text-slate-500">
            No projects have been created in this app data directory yet.
          </div>
        ) : (
          <div className="divide-y divide-border">
            {props.projects.map((project) => (
              <div
                key={project.manifest.id}
                className="grid gap-4 px-5 py-4 lg:grid-cols-[minmax(0,1fr)_auto]"
              >
                <div className="min-w-0">
                  <p className="font-medium text-slate-900">
                    {project.manifest.name}
                  </p>
                  <p className="mt-1 text-xs text-slate-500">
                    {project.manifest.id} / updated{" "}
                    {formatProjectDate(project.manifest.updated_at)}
                  </p>
                  <p className="mt-2 truncate text-xs text-slate-500">
                    {project.directory_path}
                  </p>
                </div>
                <button
                  className="inline-flex h-10 items-center justify-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50"
                  type="button"
                  onClick={() => props.onCreateMockJob(project.manifest.id)}
                >
                  <Plus aria-hidden="true" size={16} />
                  Mock job
                </button>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

interface QueueViewProps {
  projects: ProjectSummary[];
  jobs: GenerationJob[];
  catalogJobs: CatalogJob[];
  onCreateMockJob: (projectId?: string) => void;
  onCancelJob: (jobId: string) => void;
}

function QueueView(props: QueueViewProps) {
  const allStatuses = [
    ...props.jobs.map((job) => job.status),
    ...props.catalogJobs.map((job) => job.status),
  ];
  const runningCount = allStatuses.filter(
    (status) => status === "running",
  ).length;
  const queuedCount = allStatuses.filter(
    (status) => status === "queued",
  ).length;
  const completedCount = allStatuses.filter(
    (status) => status === "completed",
  ).length;

  return (
    <div className="space-y-6">
      <section className="grid gap-4 md:grid-cols-4">
        <Metric label="Queued" value={`${queuedCount}`} />
        <Metric label="Running" value={`${runningCount}`} />
        <Metric label="Completed" value={`${completedCount}`} />
        <div className="surface flex items-center justify-between gap-3 p-5">
          <div>
            <p className="text-sm text-slate-500">Mock adapter</p>
            <p className="mt-2 text-xl font-semibold">Ready</p>
          </div>
          <button
            className="inline-flex h-10 items-center gap-2 rounded-md bg-slate-900 px-3 text-sm text-white hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-60"
            disabled={props.projects.length === 0}
            type="button"
            onClick={() => props.onCreateMockJob()}
          >
            <Plus aria-hidden="true" size={16} />
            Add
          </button>
        </div>
      </section>

      <section className="surface overflow-hidden">
        <div className="border-b border-border px-5 py-4">
          <h3 className="text-lg font-semibold">LocalCreator job queue</h3>
          <p className="mt-1 text-sm text-slate-500">
            One GPU-heavy mock job advances at a time to match the MVP
            scheduling rule.
          </p>
        </div>

        {props.jobs.length === 0 && props.catalogJobs.length === 0 ? (
          <div className="p-5 text-sm text-slate-500">
            Create a project, then add a mock job from Projects or this Queue
            view.
          </div>
        ) : (
          <div className="divide-y divide-border">
            {props.jobs.map((job) => {
              const project = props.projects.find(
                (candidate) => candidate.manifest.id === job.project_id,
              );
              return (
                <div
                  key={job.id}
                  className="grid gap-4 px-5 py-4 xl:grid-cols-[minmax(0,1fr)_220px_110px]"
                >
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-2">
                      <p className="font-medium text-slate-900">{job.id}</p>
                      <JobStatusBadge status={job.status} />
                    </div>
                    <p className="mt-1 text-sm text-slate-600">
                      {project?.manifest.name ?? job.project_id} /{" "}
                      {job.plugin_id} / {job.capability}
                    </p>
                    <p className="mt-2 truncate text-xs text-slate-500">
                      {job.accepted_prompt}
                    </p>
                  </div>

                  <div className="min-w-0">
                    <div className="mb-2 flex justify-between text-xs text-slate-500">
                      <span>{jobStatusLabel(job.status)}</span>
                      <span>{job.progress}%</span>
                    </div>
                    <div className="h-2 rounded-full bg-slate-200">
                      <div
                        className="h-2 rounded-full bg-accent transition-all"
                        style={{ width: `${job.progress}%` }}
                      />
                    </div>
                  </div>

                  <div className="flex items-center justify-end">
                    {canCancel(job.status) ? (
                      <button
                        className="inline-flex h-9 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50"
                        type="button"
                        onClick={() => props.onCancelJob(job.id)}
                      >
                        <XCircle aria-hidden="true" size={16} />
                        Cancel
                      </button>
                    ) : (
                      <span className="text-xs text-slate-400">No action</span>
                    )}
                  </div>
                </div>
              );
            })}
            {props.catalogJobs.map((job) => {
              const project = props.projects.find(
                (candidate) => candidate.manifest.id === job.project_id,
              );
              return (
                <div
                  key={job.id}
                  className="grid gap-4 px-5 py-4 xl:grid-cols-[minmax(0,1fr)_220px_110px]"
                >
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-2">
                      <p className="font-medium text-slate-900">{job.id}</p>
                      <CatalogJobStatusBadge status={job.status} />
                    </div>
                    <p className="mt-1 text-sm text-slate-600">
                      {project?.manifest.name ?? job.project_id} /{" "}
                      {job.plugin_id} / {job.capability}
                    </p>
                    <p className="mt-2 truncate text-xs text-slate-500">
                      {job.accepted_prompt}
                    </p>
                    {job.comfy_prompt_id ? (
                      <p className="mt-1 text-xs text-slate-400">
                        ComfyUI: {job.comfy_prompt_id}
                      </p>
                    ) : null}
                  </div>

                  <div className="min-w-0">
                    <div className="mb-2 flex justify-between text-xs text-slate-500">
                      <span>{jobStatusLabel(job.status)}</span>
                      <span>{job.progress}%</span>
                    </div>
                    <div className="h-2 rounded-full bg-slate-200">
                      <div
                        className="h-2 rounded-full bg-accent transition-all"
                        style={{ width: `${job.progress}%` }}
                      />
                    </div>
                  </div>

                  <div className="flex items-center justify-end">
                    <span className="text-xs text-slate-400">Catalog</span>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>
    </div>
  );
}

function SettingsView(props: SettingsViewProps) {
  return (
    <div className="grid gap-6 xl:grid-cols-[minmax(0,1fr)_420px]">
      <div className="space-y-6">
        <section className="surface p-5">
          <div className="mb-4 flex items-center gap-2">
            <Plug aria-hidden="true" size={20} />
            <h3 className="text-lg font-semibold">
              {text.settings.engineMode}
            </h3>
          </div>
          <div className="grid gap-3 md:grid-cols-3">
            <EngineMode
              label={text.settings.existingComfy}
              active
              description="MVPで動作"
            />
            <EngineMode
              label={text.settings.managedEngine}
              description={text.settings.comingSoon}
            />
            <EngineMode
              label={text.settings.remote}
              description={text.settings.comingSoon}
            />
          </div>
        </section>

        <section className="surface p-5">
          <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
            <div>
              <h3 className="text-lg font-semibold">
                {text.settings.comfySettings}
              </h3>
              <p className="mt-1 text-sm text-slate-500">
                既存ComfyUIを検出・接続するだけで、ファイルや環境は変更しません。
              </p>
            </div>
            <div className="flex gap-2">
              <button
                className="inline-flex h-10 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50"
                type="button"
                onClick={props.onSave}
              >
                <Save aria-hidden="true" size={16} />
                {text.settings.save}
              </button>
              <button
                className="inline-flex h-10 items-center gap-2 rounded-md bg-slate-900 px-3 text-sm text-white hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-60"
                disabled={props.testingConnection}
                type="button"
                onClick={props.onConnectionTest}
              >
                {props.testingConnection ? (
                  <Loader2
                    aria-hidden="true"
                    className="animate-spin"
                    size={16}
                  />
                ) : (
                  <TestTube2 aria-hidden="true" size={16} />
                )}
                {text.settings.testConnection}
              </button>
              <button
                className="inline-flex h-10 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-60"
                disabled={props.inspectingRuntime}
                type="button"
                onClick={props.onRuntimeInspection}
              >
                {props.inspectingRuntime ? (
                  <Loader2
                    aria-hidden="true"
                    className="animate-spin"
                    size={16}
                  />
                ) : (
                  <RefreshCw aria-hidden="true" size={16} />
                )}
                Runtime inspect
              </button>
            </div>
          </div>

          <div className="grid gap-4 lg:grid-cols-2">
            <TextField
              label={text.settings.rootPath}
              placeholder="C:\\Users\\...\\ComfyUI"
              value={props.config.comfy_ui.root_path}
              onChange={(value) => props.onComfyFieldChange("root_path", value)}
            />
            <TextField
              label={text.settings.serverUrl}
              placeholder="http://127.0.0.1:8188"
              value={props.config.comfy_ui.server_url}
              onChange={(value) =>
                props.onComfyFieldChange("server_url", value)
              }
            />
            <TextField
              label={text.settings.inputPath}
              placeholder="C:\\ComfyUI\\input"
              value={props.config.comfy_ui.input_path}
              onChange={(value) =>
                props.onComfyFieldChange("input_path", value)
              }
            />
            <TextField
              label={text.settings.outputPath}
              placeholder="C:\\ComfyUI\\output"
              value={props.config.comfy_ui.output_path}
              onChange={(value) =>
                props.onComfyFieldChange("output_path", value)
              }
            />
          </div>

          <label className="mt-4 flex items-center gap-3 text-sm text-slate-700">
            <input
              checked={props.config.comfy_ui.auto_start}
              className="h-4 w-4 accent-slate-900"
              type="checkbox"
              onChange={(event) =>
                props.onComfyFieldChange("auto_start", event.target.checked)
              }
            />
            {text.settings.autoStart}
            <span className="text-slate-500">
              MVPでは保存のみ。外部プロセスは起動しません。
            </span>
          </label>

          {props.saveMessage ? (
            <p className="mt-4 text-sm text-slate-700">{props.saveMessage}</p>
          ) : null}
          {props.loadingConfig ? (
            <p className="mt-4 text-sm text-slate-500">
              設定を読み込んでいます。
            </p>
          ) : null}

          <ConnectionStatus result={props.connectionResult} />
          <RuntimeInspectionStatus result={props.runtimeInspection} />
        </section>

        <PromptEnhancerPanel
          enhancementResult={props.enhancementResult}
          onMockEnhance={props.onMockEnhance}
          onModeChange={props.onModeChange}
          onProfileChange={props.onProfileChange}
          onPromptInputChange={props.onPromptInputChange}
          profileId={props.profileId}
          promptInput={props.promptInput}
          promptMode={props.promptMode}
        />
      </div>

      <PluginPanel
        registry={props.pluginRegistry}
        runtimeInspection={props.runtimeInspection}
      />
    </div>
  );
}

function EngineMode({
  label,
  description,
  active = false,
}: {
  label: string;
  description: string;
  active?: boolean;
}) {
  return (
    <div
      className={`rounded-md border p-4 ${active ? "border-accent bg-emerald-50" : "border-border bg-slate-50"}`}
    >
      <div className="flex items-center gap-2">
        {active ? (
          <CheckCircle2 aria-hidden="true" className="text-success" size={18} />
        ) : (
          <Clock3 aria-hidden="true" className="text-slate-400" size={18} />
        )}
        <p className="font-medium">{label}</p>
      </div>
      <p className="mt-2 text-sm text-slate-600">{description}</p>
    </div>
  );
}

function TextField({
  label,
  placeholder,
  value,
  onChange,
}: {
  label: string;
  placeholder: string;
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <label className="block text-sm font-medium text-slate-700">
      {label}
      <input
        className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm text-slate-900 placeholder:text-slate-400"
        placeholder={placeholder}
        value={value}
        onChange={(event) => onChange(event.target.value)}
      />
    </label>
  );
}

function ConnectionStatus({
  result,
}: {
  result: ComfyConnectionResult | null;
}) {
  if (result === null) {
    return (
      <div className="mt-5 rounded-md border border-border bg-slate-50 p-4 text-sm text-slate-600">
        <p className="font-medium text-slate-900">
          {text.settings.status}: 未テスト
        </p>
        <p className="mt-1">
          接続テストはRust/Tauri境界から `/system_stats` を呼びます。
        </p>
      </div>
    );
  }

  return (
    <div
      className={`mt-5 rounded-md border p-4 text-sm ${result.ok ? "border-emerald-200 bg-emerald-50" : "border-rose-200 bg-rose-50"}`}
    >
      <div className="flex items-center gap-2">
        <span
          className={`status-dot ${result.ok ? "bg-success" : "bg-danger"}`}
        />
        <p className="font-medium text-slate-900">{result.title}</p>
      </div>
      <p className="mt-2 text-slate-700">{result.message}</p>
      <p className="mt-2 text-xs text-slate-500">
        {result.server_url} / {result.elapsed_ms}ms
      </p>
      {result.technical_details ? (
        <p className="mt-2 break-words text-xs text-slate-600">
          {text.settings.errorDetails}: {result.technical_details}
        </p>
      ) : null}
    </div>
  );
}

function RuntimeInspectionStatus({
  result,
}: {
  result: ComfyRuntimeInspectionResult | null;
}) {
  if (result === null) {
    return null;
  }

  return (
    <div
      className={`mt-5 rounded-md border p-4 text-sm ${
        result.ok
          ? "border-emerald-200 bg-emerald-50"
          : "border-amber-200 bg-amber-50"
      }`}
    >
      <div className="flex items-center gap-2">
        <span
          className={`status-dot ${result.ok ? "bg-success" : "bg-warning"}`}
        />
        <p className="font-medium text-slate-900">ComfyUI runtime inspection</p>
      </div>
      <div className="mt-4 grid gap-3 md:grid-cols-3">
        <RuntimeMetric
          label="/object_info nodes"
          value={`${result.object_info.node_count}`}
        />
        <RuntimeMetric
          label="Queue running"
          value={`${result.queue.running_count}`}
        />
        <RuntimeMetric
          label="Queue pending"
          value={`${result.queue.pending_count}`}
        />
      </div>
      {result.object_info.sample_nodes.length > 0 ? (
        <p className="mt-3 text-xs text-slate-600">
          Sample nodes: {result.object_info.sample_nodes.join(", ")}
        </p>
      ) : null}
      {result.object_info.missing_nodes.length > 0 ? (
        <p className="mt-3 text-xs text-amber-900">
          Missing nodes: {result.object_info.missing_nodes.join(", ")}
        </p>
      ) : null}
      {!result.queue.ok && result.queue.technical_details ? (
        <p className="mt-3 break-words text-xs text-amber-900">
          Queue details: {result.queue.technical_details}
        </p>
      ) : null}
      <p className="mt-3 text-xs text-slate-500">
        Read-only endpoints only. No ComfyUI files or processes were modified.
      </p>
    </div>
  );
}

function RuntimeMetric({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-md border border-border bg-white p-3">
      <p className="text-xs text-slate-500">{label}</p>
      <p className="mt-1 text-lg font-semibold text-slate-900">{value}</p>
    </div>
  );
}

function PluginPanel({
  registry,
  runtimeInspection,
}: {
  registry: ReturnType<typeof loadPluginRegistry>;
  runtimeInspection: ComfyRuntimeInspectionResult | null;
}) {
  return (
    <section className="surface p-5">
      <div className="mb-4">
        <h3 className="text-lg font-semibold">{text.plugins.title}</h3>
        <p className="mt-1 text-sm text-slate-500">{text.plugins.subtitle}</p>
      </div>
      <div className="space-y-3">
        {registry.valid.map((plugin) => {
          const preflight = summarizePluginPreflight(
            plugin.manifest,
            runtimeInspection,
          );

          return (
            <div
              key={plugin.manifest.id}
              className="rounded-md border border-border bg-white p-3"
            >
              <div className="flex items-start justify-between gap-3">
                <div>
                  <p className="font-medium">{plugin.manifest.name}</p>
                  <p className="mt-1 text-xs text-slate-500">
                    {plugin.manifest.id} / {plugin.manifest.version}
                  </p>
                </div>
                <StatusBadge status={preflight.status} />
              </div>
              <p className="mt-2 text-xs text-slate-600">
                {plugin.manifest.capabilities.join(", ")}
              </p>
              <p className="mt-2 text-xs font-medium text-slate-900">
                {preflight.title}
              </p>
              <p className="mt-1 text-xs text-slate-600">{preflight.message}</p>
              {preflight.pending_models.length > 0 ? (
                <p className="mt-2 text-xs text-amber-800">
                  Pending models: {preflight.pending_models.join(", ")}
                </p>
              ) : null}
              {preflight.missing_nodes.length > 0 ? (
                <p className="mt-2 text-xs text-rose-800">
                  Missing nodes: {preflight.missing_nodes.join(", ")}
                </p>
              ) : null}
            </div>
          );
        })}
        {registry.invalid.map((plugin) => (
          <div
            key={`${plugin.path}-${plugin.id ?? "unknown"}`}
            className="rounded-md border border-rose-200 bg-rose-50 p-3 text-sm"
          >
            <p className="font-medium text-rose-900">{text.plugins.invalid}</p>
            <p className="mt-1 text-xs text-rose-800">{plugin.path}</p>
            <p className="mt-2 text-xs text-rose-800">
              {plugin.errors.join(" / ")}
            </p>
          </div>
        ))}
      </div>
    </section>
  );
}

function GalleryView({ outputs }: { outputs: GeneratedImageOutput[] }) {
  return (
    <div className="space-y-6">
      <section className="surface p-5">
        <div className="mb-4">
          <h3 className="text-lg font-semibold">Generated images</h3>
          <p className="mt-1 text-sm text-slate-500">
            Project-copied outputs from this session.
          </p>
        </div>
        {outputs.length === 0 ? (
          <p className="text-sm text-slate-500">
            No generated images have been copied into a project yet.
          </p>
        ) : (
          <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
            {outputs.map((output) => (
              <GeneratedOutputPreview
                key={output.artifact.id}
                output={output}
              />
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

function StatusBadge({ status }: { status: string }) {
  const label = status
    .replace("not_configured", "Not configured")
    .replace("missing_engine", "Missing engine")
    .replace("missing_model", "Missing model")
    .replace("missing_node", "Missing node")
    .replace("pending_model_validation", "Model check pending")
    .replace("ready_for_workflow_validation", "Workflow check next")
    .replace("non_comfy_engine", "Separate engine")
    .replace("invalid_manifest", "Invalid manifest")
    .replace("available", "Available")
    .replace("disabled", "Disabled");
  const color =
    status === "available" || status === "ready_for_workflow_validation"
      ? "bg-emerald-100 text-emerald-800"
      : status === "invalid_manifest" || status === "missing_node"
        ? "bg-rose-100 text-rose-800"
        : "bg-amber-100 text-amber-800";

  return (
    <span
      className={`shrink-0 rounded-md px-2 py-1 text-xs font-medium ${color}`}
    >
      {label}
    </span>
  );
}

function PromptEnhancerPanel({
  promptInput,
  promptMode,
  profileId,
  enhancementResult,
  onPromptInputChange,
  onModeChange,
  onProfileChange,
  onMockEnhance,
}: {
  promptInput: string;
  promptMode: PromptEnhancerMode;
  profileId: PromptProfileId;
  enhancementResult: PromptEnhancementResult | null;
  onPromptInputChange: (value: string) => void;
  onModeChange: (mode: PromptEnhancerMode) => void;
  onProfileChange: (profileId: PromptProfileId) => void;
  onMockEnhance: () => Promise<void>;
}) {
  return (
    <section className="surface p-5">
      <div className="mb-4 flex items-center gap-2">
        <Sparkles aria-hidden="true" size={20} />
        <h3 className="text-lg font-semibold">{text.enhancer.title}</h3>
      </div>
      <p className="mb-4 rounded-md border border-amber-200 bg-amber-50 p-3 text-sm text-amber-900">
        {text.enhancer.mockNotice}
      </p>

      <label className="block text-sm font-medium text-slate-700">
        {text.enhancer.input}
        <textarea
          className="mt-2 min-h-24 w-full resize-y rounded-md border border-border bg-white p-3 text-sm"
          value={promptInput}
          onChange={(event) => onPromptInputChange(event.target.value)}
        />
      </label>

      <div className="mt-4 grid gap-4 md:grid-cols-2">
        <label className="block text-sm font-medium text-slate-700">
          {text.enhancer.mode}
          <select
            className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3"
            value={promptMode}
            onChange={(event) =>
              onModeChange(event.target.value as PromptEnhancerMode)
            }
          >
            {PROMPT_ENHANCER_MODES.map((mode) => (
              <option key={mode} value={mode}>
                {mode}
              </option>
            ))}
          </select>
        </label>
        <label className="block text-sm font-medium text-slate-700">
          {text.enhancer.profile}
          <select
            className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3"
            value={profileId}
            onChange={(event) =>
              onProfileChange(event.target.value as PromptProfileId)
            }
          >
            {promptProfiles.map((profile) => (
              <option key={profile.id} value={profile.id}>
                {profile.label}
              </option>
            ))}
          </select>
        </label>
      </div>

      <button
        className="mt-4 inline-flex h-10 items-center gap-2 rounded-md bg-accent px-3 text-sm font-medium text-white hover:brightness-95"
        type="button"
        onClick={onMockEnhance}
      >
        <PlayCircle aria-hidden="true" size={16} />
        {text.enhancer.run}
      </button>

      {enhancementResult ? (
        <div className="mt-5 grid gap-4 lg:grid-cols-3">
          <ResultBlock label={text.enhancer.input} value={promptInput} />
          <ResultBlock
            label={text.enhancer.faithful}
            value={enhancementResult.faithful_translation}
          />
          <ResultBlock
            label={text.enhancer.enhanced}
            value={enhancementResult.enhanced_prompt}
          />
          <div className="rounded-md border border-border bg-white p-3 lg:col-span-2">
            <p className="text-sm font-medium">{text.enhancer.warnings}</p>
            <ul className="mt-2 space-y-1 text-sm text-slate-600">
              {enhancementResult.warnings.map((warning) => (
                <li key={warning}>{warning}</li>
              ))}
            </ul>
          </div>
          <ResultBlock
            label={text.enhancer.selectedProfile}
            value={`${enhancementResult.profile_id} v${enhancementResult.profile_version}`}
          />
        </div>
      ) : null}
    </section>
  );
}

function ResultBlock({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-md border border-border bg-white p-3">
      <p className="text-sm font-medium text-slate-900">{label}</p>
      <p className="mt-2 whitespace-pre-wrap text-sm leading-6 text-slate-600">
        {value}
      </p>
    </div>
  );
}

function PlaceholderView({
  id,
  pluginCount,
}: {
  id: ViewId;
  pluginCount: number;
}) {
  const details = placeholderDetails[id];
  return (
    <div className="space-y-6">
      <section className="surface p-6">
        <p className="max-w-3xl text-base leading-7 text-slate-700">
          {details.lead}
        </p>
        <div className="mt-5 grid gap-3 md:grid-cols-3">
          {details.items.map((item) => (
            <div
              key={item}
              className="rounded-md border border-border bg-white p-4 text-sm text-slate-700"
            >
              {item}
            </div>
          ))}
        </div>
      </section>
      <section className="grid gap-4 md:grid-cols-3">
        <Metric label="読み込み済みManifest" value={`${pluginCount}`} />
        <Metric label="Prompt Enhancer" value="Mock Ready" />
        <Metric label="ComfyUI接続" value="Settingsで確認" />
      </section>
    </div>
  );
}

function Metric({ label, value }: { label: string; value: string }) {
  return (
    <div className="surface p-5">
      <p className="text-sm text-slate-500">{label}</p>
      <p className="mt-2 text-xl font-semibold">{value}</p>
    </div>
  );
}

function JobStatusBadge({ status }: { status: GenerationJobState }) {
  return <StatusPill status={status} />;
}

function CatalogJobStatusBadge({ status }: { status: string }) {
  return <StatusPill status={status} />;
}

function StatusPill({ status }: { status: string }) {
  const color =
    status === "completed"
      ? "bg-emerald-100 text-emerald-800"
      : status === "failed" || status === "cancelled"
        ? "bg-rose-100 text-rose-800"
        : status === "running"
          ? "bg-sky-100 text-sky-800"
          : "bg-amber-100 text-amber-800";

  return (
    <span className={`rounded-md px-2 py-1 text-xs font-medium ${color}`}>
      {jobStatusLabel(status)}
    </span>
  );
}

function canCancel(status: GenerationJobState): boolean {
  return status === "queued" || status === "running";
}

function jobStatusLabel(status: string): string {
  return status
    .split("_")
    .map((part) => part[0]?.toUpperCase() + part.slice(1))
    .join(" ");
}

function formatProjectDate(value: string): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }

  return date.toLocaleString();
}

function safeMessage(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }

  if (typeof error === "string") {
    return error;
  }

  return "Unknown error";
}

function collectRequiredComfyNodes(
  registry: ReturnType<typeof loadPluginRegistry>,
): string[] {
  const nodes = new Set<string>();

  for (const plugin of registry.valid) {
    if (plugin.manifest.engine.type !== "comfy_workflow") {
      continue;
    }

    const requiredNodes = plugin.manifest.requirements.required_nodes;
    if (!Array.isArray(requiredNodes)) {
      continue;
    }

    for (const node of requiredNodes) {
      if (typeof node === "string" && node.trim() !== "") {
        nodes.add(node);
      }
    }
  }

  return [...nodes].sort();
}

function chooseOption(
  current: string,
  options: string[],
  preferred?: string,
): string {
  if (current !== "" && options.includes(current)) {
    return current;
  }

  if (preferred !== undefined && options.includes(preferred)) {
    return preferred;
  }

  return options[0] ?? current;
}

function optionList(options: string[] | undefined, fallback: string): string[] {
  const merged = [...(options ?? [])];
  if (fallback !== "" && !merged.includes(fallback)) {
    merged.unshift(fallback);
  }

  return merged.length > 0 ? merged : [fallback].filter(Boolean);
}

function mergeOutputs(
  current: GeneratedImageOutput[],
  incoming: GeneratedImageOutput[],
): GeneratedImageOutput[] {
  const seen = new Set(current.map((output) => output.artifact.id));
  const next = [...current];
  for (const output of incoming) {
    if (!seen.has(output.artifact.id)) {
      next.unshift(output);
      seen.add(output.artifact.id);
    }
  }

  return next;
}

function viewTitle(view: ViewId): string {
  if (view === "threeD") {
    return text.viewTitles.threeD;
  }

  return text.viewTitles[view];
}
