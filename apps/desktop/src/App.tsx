import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ChangeEvent,
  type DragEvent,
} from "react";
import {
  Box,
  Archive,
  ArchiveRestore,
  Check,
  CheckCircle2,
  Clock3,
  Cuboid,
  Download,
  Copy,
  FileInput,
  FolderOpen,
  FolderPlus,
  FolderKanban,
  Gauge,
  Home,
  Image,
  Info,
  Languages,
  Loader2,
  Music,
  PlayCircle,
  Pencil,
  Plug,
  Plus,
  RefreshCw,
  Save,
  Settings,
  Sparkles,
  TestTube2,
  Trash2,
  Upload,
  Video,
  X,
  XCircle,
} from "lucide-react";
import { motion } from "framer-motion";
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { convertFileSrc } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow, type DragDropEvent } from "@tauri-apps/api/window";
import { open as openDialog } from "@tauri-apps/plugin-dialog";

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
  type AceStepConnectionResult,
  type AceStepProcessStatus,
  type AppConfig,
  type CatalogJob,
  type CatalogProject,
  type ComfyConnectionResult,
  type ComfyAceStepMusicOptions,
  type ComfyHunyuan3dOptions,
  type ComfyImageGenerationProgressEvent,
  type ComfyImageGenerationOptions,
  type ComfyImageModelSource,
  type ComfyRuntimeInspectionResult,
  type ComfyVideoGenerationProgressEvent,
  type ComfyVideoGenerationOptions,
  type GeneratedImageOutput,
  type GeneratedVideoOutput,
  type GenerateComfyCheckpointImageResult,
  type GenerateComfyLtxVideoResult,
  type GalleryOutputRecord,
  type GenerateAceStepMusicResult,
  type GenerationJob,
  type GenerationJobState,
  type GeneratedModel3dOutput,
  type GeneratedMusicOutput,
  type GenerateHunyuan3dModelResult,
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
import { defaultLocale, texts, type Locale, type UiText } from "./i18n";
import { frameModel3dPreview } from "./lib/model3dPreview";
import {
  createProject,
  deleteProjectOutput,
  downloadProjectOutput,
  duplicateProject,
  exportProject,
  generateComfyAceStepMusic,
  generateComfyCheckpointImage,
  generateComfyHunyuan3dModel,
  generateComfyLtxVideo,
  getAceStepProcessStatus,
  inspectComfyUiRuntime,
  importProject,
  importProjectAssets,
  interruptComfyUi,
  listComfyAceStepMusicOptions,
  listComfyHunyuan3dOptions,
  listGalleryOutputs,
  listComfyImageOptions,
  listComfyVideoOptions,
  listGenerationJobs,
  listCatalogProjectRecords,
  listProjects,
  loadAppConfig,
  readLocalFilePreview,
  reconcileInterruptedJobs,
  renameProject,
  saveAppConfig,
  setProjectArchived,
  stageBrowserSourceAudio,
  stageBrowserSourceImage,
  startAceStepProcess,
  stopAceStepProcess,
  testAceStepApiConnection,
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

interface ImageFormState {
  projectId: string;
  modelSource: ComfyImageModelSource;
  diffusionModel: string;
  turboModel: string;
  upscaleModel: string;
  checkpoint: string;
  textEncoder: string;
  vaeModel: string;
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

type VideoMode = "t2v" | "i2v" | "ia2v";

interface VideoFormState {
  projectId: string;
  mode: VideoMode;
  prompt: string;
  checkpoint: string;
  textEncoder: string;
  vaeModel: string;
  loraModel: string;
  upscaleModel: string;
  negativePrompt: string;
  sourceImagePath: string;
  sourceAudioPath: string;
  durationSeconds: number;
  width: number;
  height: number;
  fps: number;
  seed: number;
  outputFormat: "mp4" | "webm";
  cameraIntensity: "none" | "subtle" | "normal" | "dynamic";
  motionIntensity: "low" | "medium" | "high";
  identityPreservation: "standard" | "strong";
}

interface MusicFormState {
  projectId: string;
  model: string;
  stylePrompt: string;
  lyrics: string;
  instrumental: boolean;
  durationSeconds: number;
  language: "ja" | "en" | "auto";
  seed: number;
  qualityPreset: "draft" | "balanced" | "high";
  candidateCount: number;
  outputFormat: "wav" | "mp3";
}

interface Model3dFormState {
  projectId: string;
  model: string;
  sourceImagePath: string;
  qualityPreset: "draft" | "standard" | "high";
  simplification: "none" | "medium" | "strong";
  seed: number;
  outputFormat: "glb";
}

const LTX_VIDEO_MAX_DURATION_SECONDS = 35;

const defaultGenerationPreferences = defaultAppConfig().generation_preferences;
const defaultImageForm = imagePreferencesToForm(
  defaultGenerationPreferences.image,
);
const defaultVideoForm = videoPreferencesToForm(
  defaultGenerationPreferences.video,
);
const defaultMusicForm = musicPreferencesToForm(
  defaultGenerationPreferences.music,
);
const defaultModel3dForm = model3dPreferencesToForm(
  defaultGenerationPreferences.model3d,
);

const navigationItems: Array<{
  id: ViewId;
  labelKey: keyof UiText["nav"];
  icon: typeof Home;
}> = [
  { id: "home", labelKey: "home", icon: Home },
  { id: "image", labelKey: "image", icon: Image },
  { id: "video", labelKey: "video", icon: Video },
  { id: "music", labelKey: "music", icon: Music },
  { id: "threeD", labelKey: "threeD", icon: Cuboid },
  { id: "projects", labelKey: "projects", icon: FolderKanban },
  { id: "queue", labelKey: "queue", icon: Gauge },
  { id: "gallery", labelKey: "gallery", icon: Box },
  { id: "settings", labelKey: "settings", icon: Settings },
];

const text = texts[defaultLocale];

const placeholderDetails: Record<ViewId, { lead: string; items: string[] }> = {
  home: {
    lead: "Phase 0/1では、生成前の基盤を確認できます。ComfyUI接続、プラグインManifest、Prompt Enhancerモックをこのビルドで検証します。",
    items: [
      "Windows 11 + NVIDIA GPU MVP",
      "外部ComfyUIはユーザー所有として扱います",
      "実生成のモデルダウンロードは未実装",
    ],
  },
  image: {
    lead: "Z-Image、FLUX.2、Image UpscaleのプラグインManifestを読み込むための入口です。",
    items: [
      "T2Iと参照画像ワークフローはPlugin-firstで追加",
      "モデル検証とワークフロー送信は段階的に接続",
      "Prompt Enhancerプロファイルをモデル別に選択",
    ],
  },
  video: {
    lead: "LTX-2.3 T2V/I2V/IA2VのプロファイルとManifestを確認する領域です。",
    items: [
      "IA2Vは音声タイミングを考慮",
      "I2Vは画像の人物・服装を再記述しない",
      "キュー投入は次フェーズ",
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
      "画像と出力は非破壊で扱う",
    ],
  },
  projects: {
    lead: "プロジェクト、アセット、出力管理をSQLiteとプロジェクトフォルダーで構成します。",
    items: [
      "バイナリはDBに保存しない",
      "元素材は上書きしない",
      "DB migrationは段階的に追加",
    ],
  },
  queue: {
    lead: "GPUを使うLocalCreatorジョブはMVPで1本ずつ実行します。",
    items: [
      "外部ComfyUIジョブは所有しない",
      "キャンセル・復旧は段階的に追加",
      "現在は基盤ビュー",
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
      "APIキーはJSONへ保存しない",
      "接続テストは /system_stats のみ",
    ],
  },
};
const samplePrompt = "雨の東京で女性がゆっくり振り返り、カメラが少しだけ近づく";

export function App() {
  const [activeView, setActiveView] = useState<ViewId>("home");
  const [config, setConfig] = useState<AppConfig>(() => defaultAppConfig());
  const configRef = useRef(config);
  const configSaveTailRef = useRef<Promise<void>>(Promise.resolve());
  const enqueueConfigSave = useCallback((snapshot: AppConfig) => {
    const request = configSaveTailRef.current
      .catch(() => undefined)
      .then(() => saveAppConfig(snapshot));
    configSaveTailRef.current = request.then(
      () => undefined,
      () => undefined,
    );
    return request;
  }, []);
  const locale = normalizeLocale(config.language);
  const currentText = texts[locale];
  const navigation = useMemo(
    () =>
      navigationItems.map((item) => ({
        ...item,
        label: currentText.nav[item.labelKey],
      })),
    [currentText],
  );
  const [loadingConfig, setLoadingConfig] = useState(true);
  const [saveMessage, setSaveMessage] = useState<string | null>(null);
  const [connectionResult, setConnectionResult] =
    useState<ComfyConnectionResult | null>(null);
  const [aceStepConnectionResult, setAceStepConnectionResult] =
    useState<AceStepConnectionResult | null>(null);
  const [aceStepProcessStatus, setAceStepProcessStatus] =
    useState<AceStepProcessStatus | null>(null);
  const [testingConnection, setTestingConnection] = useState(false);
  const [testingAceStepConnection, setTestingAceStepConnection] =
    useState(false);
  const [startingAceStep, setStartingAceStep] = useState(false);
  const [stoppingAceStep, setStoppingAceStep] = useState(false);
  const [runtimeInspection, setRuntimeInspection] =
    useState<ComfyRuntimeInspectionResult | null>(null);
  const [inspectingRuntime, setInspectingRuntime] = useState(false);
  const [promptInput, setPromptInput] = useState(samplePrompt);
  const [promptMode, setPromptMode] = useState<PromptEnhancerMode>("enhance");
  const [profileId, setProfileId] = useState<PromptProfileId>("ltx-2.3-t2v");
  const [enhancementResult, setEnhancementResult] =
    useState<PromptEnhancementResult | null>(null);
  const [projects, setProjects] = useState<ProjectSummary[]>([]);
  const [catalogProjects, setCatalogProjects] = useState<CatalogProject[]>([]);
  const [showArchivedProjects, setShowArchivedProjects] = useState(false);
  const [projectName, setProjectName] = useState(
    texts[defaultLocale].projects.defaultName,
  );
  const [projectMessage, setProjectMessage] = useState<string | null>(null);
  const [loadingProjects, setLoadingProjects] = useState(true);
  const [creatingProject, setCreatingProject] = useState(false);
  const [projectActionId, setProjectActionId] = useState<string | null>(null);
  const [importingProject, setImportingProject] = useState(false);
  const [recoveredJobCount, setRecoveredJobCount] = useState(0);
  const [jobs, setJobs] = useState<GenerationJob[]>([]);
  const [catalogJobs, setCatalogJobs] = useState<CatalogJob[]>([]);
  const [imageForm, setImageForm] = useState<ImageFormState>(defaultImageForm);
  const [videoForm, setVideoForm] = useState<VideoFormState>(defaultVideoForm);
  const [musicForm, setMusicForm] = useState<MusicFormState>(defaultMusicForm);
  const [model3dForm, setModel3dForm] =
    useState<Model3dFormState>(defaultModel3dForm);
  const [videoMessage, setVideoMessage] = useState<string | null>(null);
  const [creatingVideoJob, setCreatingVideoJob] = useState(false);
  const [videoResult, setVideoResult] =
    useState<GenerateComfyLtxVideoResult | null>(null);
  const [activeVideoProgress, setActiveVideoProgress] =
    useState<ComfyVideoGenerationProgressEvent | null>(null);
  const [videoSourceImagePreview, setVideoSourceImagePreview] = useState<
    string | null
  >(null);
  const [videoSourceAudioPreview, setVideoSourceAudioPreview] = useState<
    string | null
  >(null);
  const [modelSourceImagePreview, setModelSourceImagePreview] = useState<
    string | null
  >(null);
  const [generatedVideoOutputs, setGeneratedVideoOutputs] = useState<
    GeneratedVideoOutput[]
  >([]);
  const [musicMessage, setMusicMessage] = useState<string | null>(null);
  const [creatingMusic, setCreatingMusic] = useState(false);
  const [musicResult, setMusicResult] =
    useState<GenerateAceStepMusicResult | null>(null);
  const [activeMusicProgress, setActiveMusicProgress] =
    useState<ComfyImageGenerationProgressEvent | null>(null);
  const [generatedMusicOutputs, setGeneratedMusicOutputs] = useState<
    GeneratedMusicOutput[]
  >([]);
  const [model3dMessage, setModel3dMessage] = useState<string | null>(null);
  const [stagingModel3dSourceImage, setStagingModel3dSourceImage] =
    useState(false);
  const [creatingModel3d, setCreatingModel3d] = useState(false);
  const [model3dResult, setModel3dResult] =
    useState<GenerateHunyuan3dModelResult | null>(null);
  const [activeModel3dProgress, setActiveModel3dProgress] =
    useState<ComfyImageGenerationProgressEvent | null>(null);
  const [generatedModel3dOutputs, setGeneratedModel3dOutputs] = useState<
    GeneratedModel3dOutput[]
  >([]);
  const [imageOptions, setImageOptions] =
    useState<ComfyImageGenerationOptions | null>(null);
  const [loadingImageOptions, setLoadingImageOptions] = useState(false);
  const [videoOptions, setVideoOptions] =
    useState<ComfyVideoGenerationOptions | null>(null);
  const [loadingVideoOptions, setLoadingVideoOptions] = useState(false);
  const [musicOptions, setMusicOptions] =
    useState<ComfyAceStepMusicOptions | null>(null);
  const [loadingMusicOptions, setLoadingMusicOptions] = useState(false);
  const [model3dOptions, setModel3dOptions] =
    useState<ComfyHunyuan3dOptions | null>(null);
  const [loadingModel3dOptions, setLoadingModel3dOptions] = useState(false);
  const [generatingImage, setGeneratingImage] = useState(false);
  const [generationStartedAt, setGenerationStartedAt] = useState<number | null>(
    null,
  );
  const [generationElapsedSeconds, setGenerationElapsedSeconds] = useState(0);
  const [imageMessage, setImageMessage] = useState<string | null>(null);
  const [imageResult, setImageResult] =
    useState<GenerateComfyCheckpointImageResult | null>(null);
  const [activeImageProgress, setActiveImageProgress] =
    useState<ComfyImageGenerationProgressEvent | null>(null);
  const [cancellingImage, setCancellingImage] = useState(false);
  const [generatedOutputs, setGeneratedOutputs] = useState<
    GeneratedImageOutput[]
  >([]);
  const [galleryOutputs, setGalleryOutputs] = useState<GalleryOutputRecord[]>(
    [],
  );
  const [loadingGalleryOutputs, setLoadingGalleryOutputs] = useState(false);
  const [galleryMessage, setGalleryMessage] = useState<string | null>(null);
  const [deletingGalleryOutputIds, setDeletingGalleryOutputIds] = useState<
    string[]
  >([]);

  useEffect(() => {
    configRef.current = config;
  }, [config]);

  const pluginRegistry = useMemo(
    () => loadPluginRegistry(builtinPluginSources),
    [],
  );
  const requiredComfyNodes = useMemo(
    () => collectRequiredComfyNodes(pluginRegistry),
    [pluginRegistry],
  );
  const refreshAceStepProcessStatus = useCallback(async () => {
    try {
      const status = await getAceStepProcessStatus(config.ace_step.server_url);
      setAceStepProcessStatus(status);
    } catch (error) {
      setAceStepProcessStatus({
        ok: false,
        state: "failed",
        title: "ACE-Step status could not be read",
        message: safeMessage(error),
        server_url: config.ace_step.server_url,
        managed: false,
        technical_details: safeMessage(error),
      });
    }
  }, [config.ace_step.server_url]);

  useEffect(() => {
    let alive = true;

    loadAppConfig()
      .then((loaded) => {
        if (!alive) {
          return;
        }
        const hydrated = mergeLoadedAppConfig(defaultAppConfig(), loaded);
        configRef.current = hydrated;
        setConfig(hydrated);
        setImageForm(
          imagePreferencesToForm(hydrated.generation_preferences.image),
        );
        setVideoForm(
          videoPreferencesToForm(hydrated.generation_preferences.video),
        );
        setMusicForm(
          musicPreferencesToForm(hydrated.generation_preferences.music),
        );
        setModel3dForm(
          model3dPreferencesToForm(hydrated.generation_preferences.model3d),
        );
        const loadedView = hydrated.ui.active_view as ViewId;
        if (navigationItems.some((item) => item.id === loadedView)) {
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
    if (loadingConfig) {
      return;
    }

    const preferences = generationPreferencesFromForms(
      imageForm,
      videoForm,
      musicForm,
      model3dForm,
    );
    const timer = window.setTimeout(() => {
      const nextConfig: AppConfig = {
        ...configRef.current,
        generation_preferences: preferences,
        ui: {
          ...configRef.current.ui,
          active_view: activeView,
        },
      };
      configRef.current = nextConfig;
      setConfig(nextConfig);
      void enqueueConfigSave(nextConfig).catch((error) => {
        console.warn(
          "Generation preferences could not be saved.",
          safeMessage(error),
        );
      });
    }, 300);

    return () => window.clearTimeout(timer);
  }, [
    activeView,
    enqueueConfigSave,
    imageForm,
    loadingConfig,
    model3dForm,
    musicForm,
    videoForm,
  ]);

  useEffect(() => {
    if (loadingConfig) {
      return;
    }
    void refreshAceStepProcessStatus();
  }, [loadingConfig, refreshAceStepProcessStatus]);

  useEffect(() => {
    if (aceStepProcessStatus?.state !== "starting") {
      return;
    }
    const timer = window.setInterval(() => {
      void refreshAceStepProcessStatus();
    }, 3000);
    return () => window.clearInterval(timer);
  }, [aceStepProcessStatus?.state, refreshAceStepProcessStatus]);

  useEffect(() => {
    let alive = true;

    Promise.all([listProjects(), listCatalogProjectRecords(false)])
      .then(([loaded, catalog]) => {
        if (alive) {
          setProjects(loaded);
          setCatalogProjects(catalog);
        }
      })
      .catch((error) => {
        if (alive) {
          setProjectMessage(
            `${texts[normalizeLocale(configRef.current.language)].projects.loadFailed}: ${safeMessage(error)}`,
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
    listCatalogProjectRecords(showArchivedProjects)
      .then((loaded) => {
        if (alive) {
          setCatalogProjects(loaded);
        }
      })
      .catch((error) => {
        if (alive) {
          setProjectMessage(
            `${currentText.projects.loadFailed}: ${safeMessage(error)}`,
          );
        }
      });
    return () => {
      alive = false;
    };
  }, [currentText.projects.loadFailed, showArchivedProjects]);

  useEffect(() => {
    if (loadingProjects || loadingConfig) {
      return;
    }
    const projectIds = new Set(projects.map((project) => project.manifest.id));
    const fallbackProjectId = projects[0]?.manifest.id ?? "";
    const reconcileProject = <T extends { projectId: string }>(current: T) =>
      projectIds.has(current.projectId)
        ? current
        : { ...current, projectId: fallbackProjectId };

    setImageForm(reconcileProject);
    setVideoForm(reconcileProject);
    setMusicForm(reconcileProject);
    setModel3dForm(reconcileProject);
  }, [loadingConfig, loadingProjects, projects]);

  useEffect(() => {
    if (
      loadingConfig ||
      videoForm.sourceImagePath.trim() === "" ||
      videoSourceImagePreview !== null
    ) {
      return;
    }
    let alive = true;
    readLocalFilePreview({
      path: videoForm.sourceImagePath,
      kind: "image",
    })
      .then((preview) => {
        if (alive && preview.ok && preview.data_url) {
          setVideoSourceImagePreview(preview.data_url);
        }
      })
      .catch(() => undefined);
    return () => {
      alive = false;
    };
  }, [loadingConfig, videoForm.sourceImagePath, videoSourceImagePreview]);

  useEffect(() => {
    if (
      loadingConfig ||
      videoForm.sourceAudioPath.trim() === "" ||
      videoSourceAudioPreview !== null
    ) {
      return;
    }
    let alive = true;
    readLocalFilePreview({
      path: videoForm.sourceAudioPath,
      kind: "audio",
    })
      .then((preview) => {
        if (alive && preview.ok && preview.data_url) {
          setVideoSourceAudioPreview(preview.data_url);
        }
      })
      .catch(() => undefined);
    return () => {
      alive = false;
    };
  }, [loadingConfig, videoForm.sourceAudioPath, videoSourceAudioPreview]);

  useEffect(() => {
    if (
      loadingConfig ||
      model3dForm.sourceImagePath.trim() === "" ||
      modelSourceImagePreview !== null
    ) {
      return;
    }
    let alive = true;
    readLocalFilePreview({
      path: model3dForm.sourceImagePath,
      kind: "image",
    })
      .then((preview) => {
        if (alive && preview.ok && preview.data_url) {
          setModelSourceImagePreview(preview.data_url);
        }
      })
      .catch(() => undefined);
    return () => {
      alive = false;
    };
  }, [loadingConfig, model3dForm.sourceImagePath, modelSourceImagePreview]);

  useEffect(() => {
    let alive = true;

    reconcileInterruptedJobs()
      .then(async (recovery) => {
        const loaded = await listGenerationJobs();
        if (alive) {
          setCatalogJobs(loaded);
          if (recovery.recovered_jobs.length > 0) {
            setRecoveredJobCount(recovery.recovered_jobs.length);
          }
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
    let alive = true;

    listGalleryOutputs()
      .then((loaded) => {
        if (alive) {
          setGalleryOutputs(loaded);
        }
      })
      .catch((error) => {
        if (alive) {
          setGalleryMessage(
            `Gallery outputs could not be loaded: ${safeMessage(error)}`,
          );
        }
      });

    return () => {
      alive = false;
    };
  }, []);

  useEffect(() => {
    if (!generatingImage || generationStartedAt === null) {
      return;
    }

    const updateElapsed = () => {
      setGenerationElapsedSeconds(
        Math.max(0, Math.floor((Date.now() - generationStartedAt) / 1000)),
      );
    };

    updateElapsed();
    const timer = window.setInterval(updateElapsed, 1000);
    return () => window.clearInterval(timer);
  }, [generatingImage, generationStartedAt]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;

    listen<ComfyImageGenerationProgressEvent>(
      "comfy-image-generation-progress",
      (event) => {
        setActiveImageProgress(event.payload);
      },
    )
      .then((cleanup) => {
        if (disposed) {
          cleanup();
        } else {
          unlisten = cleanup;
        }
      })
      .catch((error) => {
        console.warn(
          "ComfyUI progress events could not be subscribed.",
          safeMessage(error),
        );
      });

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;

    listen<ComfyImageGenerationProgressEvent>(
      "music-generation-progress",
      (event) => {
        setActiveMusicProgress(event.payload);
      },
    )
      .then((cleanup) => {
        if (disposed) {
          cleanup();
        } else {
          unlisten = cleanup;
        }
      })
      .catch((error) => {
        console.warn(
          "Music progress events could not be subscribed.",
          safeMessage(error),
        );
      });

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;

    listen<ComfyImageGenerationProgressEvent>(
      "model3d-generation-progress",
      (event) => {
        setActiveModel3dProgress(event.payload);
      },
    )
      .then((cleanup) => {
        if (disposed) {
          cleanup();
        } else {
          unlisten = cleanup;
        }
      })
      .catch((error) => {
        console.warn(
          "3D progress events could not be subscribed.",
          safeMessage(error),
        );
      });

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;

    listen<ComfyVideoGenerationProgressEvent>(
      "comfy-video-generation-progress",
      (event) => {
        setActiveVideoProgress(event.payload);
      },
    )
      .then((cleanup) => {
        if (disposed) {
          cleanup();
        } else {
          unlisten = cleanup;
        }
      })
      .catch((error) => {
        console.warn(
          "ComfyUI video progress events could not be subscribed.",
          safeMessage(error),
        );
      });

    return () => {
      disposed = true;
      unlisten?.();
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
    if (videoForm.projectId !== "" || projects.length === 0) {
      return;
    }

    setVideoForm((current) => ({
      ...current,
      projectId: projects[0]?.manifest.id ?? "",
    }));
  }, [projects, videoForm.projectId]);

  useEffect(() => {
    if (musicForm.projectId !== "" || projects.length === 0) {
      return;
    }

    setMusicForm((current) => ({
      ...current,
      projectId: projects[0]?.manifest.id ?? "",
    }));
  }, [musicForm.projectId, projects]);

  useEffect(() => {
    if (model3dForm.projectId !== "" || projects.length === 0) {
      return;
    }

    setModel3dForm((current) => ({
      ...current,
      projectId: projects[0]?.manifest.id ?? "",
    }));
  }, [model3dForm.projectId, projects]);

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
    if (field === "server_url") {
      setMusicOptions(null);
      setMusicForm((current) => ({ ...current, model: "" }));
      setModel3dOptions(null);
      setModel3dForm((current) => ({ ...current, model: "" }));
    }
    setConfig((current) => ({
      ...current,
      comfy_ui: {
        ...current.comfy_ui,
        [field]: value,
      },
    }));
  }

  function updateAceStepField(
    field: keyof AppConfig["ace_step"],
    value: string,
  ) {
    if (field === "server_url") {
      setAceStepConnectionResult(null);
    }
    setAceStepProcessStatus(null);

    setConfig((current) => ({
      ...current,
      ace_step: {
        ...current.ace_step,
        [field]: value,
      },
    }));
  }

  async function handleSave() {
    setSaveMessage(null);
    try {
      const next = await enqueueConfigSave({
        ...config,
        ui: { active_view: activeView },
      });
      configRef.current = next;
      setConfig(next);
      setSaveMessage(currentText.settings.saved);
    } catch {
      setSaveMessage(currentText.settings.notSaved);
    }
  }

  async function handleLanguageChange(language: Locale) {
    const nextConfig = {
      ...config,
      language,
      ui: { active_view: activeView },
    };
    setConfig(nextConfig);
    setSaveMessage(null);
    try {
      const saved = await enqueueConfigSave(nextConfig);
      configRef.current = saved;
      setConfig(saved);
    } catch {
      setSaveMessage(currentText.settings.notSaved);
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

  async function handleAceStepConnectionTest() {
    setTestingAceStepConnection(true);
    setAceStepConnectionResult(null);
    try {
      const result = await testAceStepApiConnection(config.ace_step.server_url);
      setAceStepConnectionResult(result);
    } catch (error) {
      setAceStepConnectionResult({
        ok: false,
        title: "ACE-Step API connection failed",
        message: safeMessage(error),
        server_url: config.ace_step.server_url,
        elapsed_ms: 0,
        technical_details: safeMessage(error),
      });
    } finally {
      setTestingAceStepConnection(false);
    }
  }

  async function handleStartAceStep() {
    setStartingAceStep(true);
    try {
      const status = await startAceStepProcess(
        config.ace_step.server_url,
        config.ace_step.root_path,
      );
      setAceStepProcessStatus(status);
    } catch (error) {
      setAceStepProcessStatus({
        ok: false,
        state: "failed",
        title: "ACE-Step could not be started",
        message: safeMessage(error),
        server_url: config.ace_step.server_url,
        managed: false,
        technical_details: safeMessage(error),
      });
    } finally {
      setStartingAceStep(false);
    }
  }

  async function handleStopAceStep() {
    setStoppingAceStep(true);
    try {
      const status = await stopAceStepProcess(config.ace_step.server_url);
      setAceStepProcessStatus(status);
      if (status.state !== "ready") {
        setMusicOptions(null);
      }
    } catch (error) {
      setAceStepProcessStatus({
        ok: false,
        state: "failed",
        title: "ACE-Step could not be stopped",
        message: safeMessage(error),
        server_url: config.ace_step.server_url,
        managed: false,
        technical_details: safeMessage(error),
      });
    } finally {
      setStoppingAceStep(false);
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

  function updateImageField<K extends keyof ImageFormState>(
    field: K,
    value: ImageFormState[K],
  ) {
    if (field === "modelSource") {
      const modelSource = value as ComfyImageModelSource;
      setImageForm((current) => ({
        ...current,
        modelSource,
        steps: modelSource === "diffusion_model" ? 30 : 20,
        cfg: modelSource === "diffusion_model" ? 4 : 7,
        samplerName:
          modelSource === "diffusion_model" ? "res_multistep" : "euler",
        scheduler: modelSource === "diffusion_model" ? "simple" : "normal",
      }));
      return;
    }

    if (field === "diffusionModel") {
      const diffusionModel = value as string;
      const defaults = zImageDefaults(diffusionModel);
      setImageForm((current) => ({
        ...current,
        diffusionModel,
        steps: defaults.steps,
        cfg: defaults.cfg,
        samplerName: defaults.samplerName,
        scheduler: defaults.scheduler,
      }));
      return;
    }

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
        ...nextImageModelSelection(current, options),
      }));
      setImageMessage(
        `${currentText.image.optionsLoaded}: ${currentText.image.optionsLoadedBody}`,
      );
    } catch (error) {
      setImageMessage(
        `${currentText.image.optionsLoadFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setLoadingImageOptions(false);
    }
  }

  async function handleGenerateImage() {
    setImageMessage(null);
    setImageResult(null);
    setActiveImageProgress(null);
    setCancellingImage(false);

    if (imageForm.projectId === "") {
      setImageMessage(currentText.image.messageSelectProject);
      return;
    }
    if (!imageModelSelectionReady(imageForm)) {
      setImageMessage(currentText.image.messageLoadModelsAndSelect);
      return;
    }
    if (imageForm.prompt.trim() === "") {
      setImageMessage(currentText.image.messageEnterPrompt);
      return;
    }

    setGeneratingImage(true);
    setGenerationStartedAt(Date.now());
    setGenerationElapsedSeconds(0);
    setImageMessage(currentText.image.submitting);
    try {
      const result = await generateComfyCheckpointImage({
        server_url: config.comfy_ui.server_url,
        project_id: imageForm.projectId,
        model_source: "diffusion_model",
        diffusion_model: imageForm.diffusionModel,
        text_encoder: imageForm.textEncoder,
        vae_model: imageForm.vaeModel,
        turbo_model: imageForm.turboModel,
        upscale_model: imageForm.upscaleModel,
        upscale_megapixels: 1,
        turbo_steps: 5,
        turbo_denoise: 0.35,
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
      setImageMessage(
        result.ok
          ? `${currentText.image.imageGenerated}: ${currentText.image.imageGeneratedBody}`
          : result.job.status === "cancelled"
            ? `${currentText.image.cancelRequested}: ${currentText.image.cancelRequestedBody}`
            : `${result.title}: ${result.message}`,
      );
      if (result.outputs.length > 0) {
        setGeneratedOutputs((current) => mergeOutputs(current, result.outputs));
      }
      setCatalogJobs(await listGenerationJobs());
      setGalleryOutputs(await listGalleryOutputs());
    } catch (error) {
      setImageMessage(
        `${currentText.image.generationFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setGeneratingImage(false);
      setGenerationStartedAt(null);
      setActiveImageProgress(null);
      setCancellingImage(false);
    }
  }

  async function handleCancelImageGeneration() {
    if (!activeImageProgress?.job_id || cancellingImage) {
      return;
    }

    setCancellingImage(true);
    setImageMessage(currentText.image.cancelling);
    try {
      const result = await interruptComfyUi({
        server_url: config.comfy_ui.server_url,
        job_id: activeImageProgress.job_id,
      });
      setImageMessage(
        result.ok
          ? `${currentText.image.cancelRequested}: ${currentText.image.cancelRequestedBody}`
          : `${currentText.image.cancelFailed}: ${result.message}`,
      );
      setCatalogJobs(await listGenerationJobs());
    } catch (error) {
      setImageMessage(
        `${currentText.image.cancelFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setCancellingImage(false);
    }
  }

  function updateVideoField<K extends keyof VideoFormState>(
    field: K,
    value: VideoFormState[K],
  ) {
    if (field === "sourceAudioPath") {
      setVideoSourceAudioPreview(null);
    }
    setVideoForm((current) => {
      const next = { ...current, [field]: value };
      if (field !== "mode") {
        return next;
      }
      const modeChanged = {
        ...next,
        mode: value as VideoMode,
        loraModel: "",
      };
      return videoOptions
        ? {
            ...modeChanged,
            ...nextVideoModelSelection(modeChanged, videoOptions),
          }
        : modeChanged;
    });
  }

  function updateMusicField<K extends keyof MusicFormState>(
    field: K,
    value: MusicFormState[K],
  ) {
    setMusicForm((current) => {
      if (field === "lyrics") {
        const lyrics = value as MusicFormState["lyrics"];
        return {
          ...current,
          lyrics,
          instrumental: lyrics.trim() === "" ? current.instrumental : false,
        };
      }
      return {
        ...current,
        [field]: value,
      };
    });
  }

  function updateModel3dField<K extends keyof Model3dFormState>(
    field: K,
    value: Model3dFormState[K],
  ) {
    setModel3dForm((current) => ({
      ...current,
      [field]: value,
    }));
  }

  async function handleVideoSourceImageFile(file: File) {
    if (!isImageSourceFile(file)) {
      setVideoMessage(currentText.video.sourceImageInvalid);
      return;
    }

    const fileWithPath = file as File & { path?: string };
    if (isAbsoluteLocalPath(fileWithPath.path)) {
      await handleVideoSourceImagePath(fileWithPath.path);
      return;
    }

    setVideoForm((current) => ({ ...current, sourceImagePath: "" }));
    setVideoMessage(currentText.video.sourceImagePreparing);
    try {
      const dataUrl = await readFileAsDataUrl(file);
      const staged = await stageBrowserSourceImage({
        filename: file.name,
        data_url: dataUrl,
      });
      setVideoForm((current) => ({
        ...current,
        sourceImagePath: staged.path,
      }));
      setVideoSourceImagePreview(dataUrl);
      setVideoMessage(null);
    } catch (error) {
      setVideoSourceImagePreview(null);
      setVideoMessage(
        `${currentText.video.sourceImagePreviewFailed}: ${safeMessage(error)}`,
      );
    }
  }

  const handleVideoSourceImagePath = useCallback(
    async (path: string) => {
      if (!isImagePath(path)) {
        setVideoMessage(currentText.video.sourceImageInvalid);
        return;
      }

      setVideoForm((current) => ({
        ...current,
        sourceImagePath: path,
      }));
      setVideoMessage(null);

      try {
        const preview = await readLocalFilePreview({
          path,
          kind: "image",
        });
        if (preview.ok && preview.data_url) {
          setVideoSourceImagePreview(preview.data_url);
        } else {
          setVideoSourceImagePreview(null);
          setVideoMessage(`${preview.title}: ${preview.message}`);
        }
      } catch (error) {
        setVideoSourceImagePreview(null);
        setVideoMessage(
          `${currentText.video.sourceImagePreviewFailed}: ${safeMessage(error)}`,
        );
      }
    },
    [
      currentText.video.sourceImageInvalid,
      currentText.video.sourceImagePreviewFailed,
    ],
  );

  async function handleVideoSourceAudioFile(file: File) {
    if (!isAudioSourceFile(file)) {
      setVideoSourceAudioPreview(null);
      setVideoMessage(currentText.video.sourceAudioInvalid);
      return;
    }

    const fileWithPath = file as File & { path?: string };
    if (isAbsoluteLocalPath(fileWithPath.path)) {
      await handleVideoSourceAudioPath(fileWithPath.path);
      return;
    }

    setVideoForm((current) => ({ ...current, sourceAudioPath: "" }));
    setVideoSourceAudioPreview(null);
    setVideoMessage(currentText.video.sourceAudioPreparing);
    try {
      const dataUrl = normalizeAudioPreviewDataUrl(
        await readFileAsDataUrl(file),
        file.name,
      );
      const staged = await stageBrowserSourceAudio({
        filename: file.name,
        data_url: dataUrl,
      });
      setVideoForm((current) => ({
        ...current,
        sourceAudioPath: staged.path,
      }));
      setVideoSourceAudioPreview(dataUrl);
      setVideoMessage(null);
    } catch (error) {
      setVideoSourceAudioPreview(null);
      setVideoMessage(
        `${currentText.video.sourceAudioPreviewFailed}: ${safeMessage(error)}`,
      );
    }
  }

  const handleVideoSourceAudioPath = useCallback(
    async (path: string) => {
      if (!isAudioPath(path)) {
        setVideoSourceAudioPreview(null);
        setVideoMessage(currentText.video.sourceAudioInvalid);
        return;
      }

      setVideoForm((current) => ({
        ...current,
        sourceAudioPath: path,
      }));
      setVideoSourceAudioPreview(null);
      setVideoMessage(null);

      try {
        const preview = await readLocalFilePreview({
          path,
          kind: "audio",
        });
        if (preview.ok && preview.data_url) {
          setVideoSourceAudioPreview(preview.data_url);
        } else {
          setVideoMessage(`${preview.title}: ${preview.message}`);
        }
      } catch (error) {
        setVideoMessage(
          `${currentText.video.sourceAudioPreviewFailed}: ${safeMessage(error)}`,
        );
      }
    },
    [
      currentText.video.sourceAudioInvalid,
      currentText.video.sourceAudioPreviewFailed,
    ],
  );

  async function handleModelSourceImageFile(file: File) {
    if (!isImageSourceFile(file)) {
      setModel3dMessage(currentText.model3d.sourceImageInvalid);
      return;
    }

    const fileWithPath = file as File & { path?: string };
    if (isAbsoluteLocalPath(fileWithPath.path)) {
      await handleModelSourceImagePath(fileWithPath.path);
      return;
    }

    setStagingModel3dSourceImage(true);
    setModel3dMessage(null);
    try {
      const dataUrl = await readFileAsDataUrl(file);
      const staged = await stageBrowserSourceImage({
        filename: file.name,
        data_url: dataUrl,
      });
      setModel3dForm((current) => ({
        ...current,
        sourceImagePath: staged.path,
      }));
      setModelSourceImagePreview(dataUrl);
    } catch (error) {
      setModelSourceImagePreview(null);
      setModel3dMessage(
        `${currentText.model3d.sourceImagePreviewFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setStagingModel3dSourceImage(false);
    }
  }

  const handleModelSourceImagePath = useCallback(
    async (path: string) => {
      if (!isImagePath(path)) {
        setModel3dMessage(currentText.model3d.sourceImageInvalid);
        return;
      }

      setModel3dForm((current) => ({
        ...current,
        sourceImagePath: path,
      }));
      setModel3dMessage(null);

      try {
        const preview = await readLocalFilePreview({
          path,
          kind: "image",
        });
        if (preview.ok && preview.data_url) {
          setModelSourceImagePreview(preview.data_url);
        } else {
          setModelSourceImagePreview(null);
          setModel3dMessage(`${preview.title}: ${preview.message}`);
        }
      } catch (error) {
        setModelSourceImagePreview(null);
        setModel3dMessage(
          `${currentText.model3d.sourceImagePreviewFailed}: ${safeMessage(error)}`,
        );
      }
    },
    [
      currentText.model3d.sourceImageInvalid,
      currentText.model3d.sourceImagePreviewFailed,
    ],
  );

  const handleNativeFileDrop = useCallback(
    (paths: string[]) => {
      if (activeView === "threeD") {
        const imagePath = paths.find(isImagePath);
        if (imagePath) {
          void handleModelSourceImagePath(imagePath);
        } else {
          setModel3dMessage(currentText.model3d.sourceImageInvalid);
        }
        return;
      }

      if (activeView !== "video" || videoForm.mode === "t2v") {
        return;
      }

      let consumed = false;
      const imagePath = paths.find(isImagePath);
      if (imagePath) {
        consumed = true;
        void handleVideoSourceImagePath(imagePath);
      }

      if (videoForm.mode === "ia2v") {
        const audioPath = paths.find(isAudioPath);
        if (audioPath) {
          consumed = true;
          void handleVideoSourceAudioPath(audioPath);
        }
      }

      if (!consumed) {
        setVideoMessage(
          videoForm.mode === "ia2v"
            ? currentText.video.sourceMediaInvalid
            : currentText.video.sourceImageInvalid,
        );
      }
    },
    [
      activeView,
      currentText.model3d.sourceImageInvalid,
      currentText.video.sourceImageInvalid,
      currentText.video.sourceMediaInvalid,
      handleModelSourceImagePath,
      handleVideoSourceAudioPath,
      handleVideoSourceImagePath,
      videoForm.mode,
    ],
  );

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;

    getCurrentWindow()
      .onDragDropEvent((event) => {
        const payload = event.payload as DragDropEvent;
        if (payload.type === "drop") {
          handleNativeFileDrop(payload.paths);
        }
      })
      .then((cleanup) => {
        if (disposed) {
          cleanup();
        } else {
          unlisten = cleanup;
        }
      })
      .catch((error) => {
        console.warn(
          "Native file drop events could not be subscribed.",
          safeMessage(error),
        );
      });

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [handleNativeFileDrop]);

  async function handleLoadVideoOptions() {
    setLoadingVideoOptions(true);
    setVideoMessage(null);
    try {
      const options = await listComfyVideoOptions(config.comfy_ui.server_url);
      setVideoOptions(options);
      setVideoForm((current) => ({
        ...current,
        ...nextVideoModelSelection(current, options),
      }));
      setVideoMessage(`${currentText.video.optionsLoaded}: ${options.message}`);
    } catch (error) {
      setVideoMessage(
        `${currentText.video.optionsLoadFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setLoadingVideoOptions(false);
    }
  }

  async function handleCreateVideoJob() {
    setVideoMessage(null);
    setVideoResult(null);

    if (videoForm.projectId === "") {
      setVideoMessage(currentText.video.needsProject);
      return;
    }
    if (videoForm.prompt.trim() === "") {
      setVideoMessage(currentText.video.needsPrompt);
      return;
    }
    if (
      (videoForm.mode === "i2v" || videoForm.mode === "ia2v") &&
      videoForm.sourceImagePath.trim() === ""
    ) {
      setVideoMessage(currentText.video.needsImage);
      return;
    }
    if (videoForm.mode === "ia2v" && videoForm.sourceAudioPath.trim() === "") {
      setVideoMessage(currentText.video.needsAudio);
      return;
    }
    if (videoForm.checkpoint.trim() === "") {
      setVideoMessage(currentText.video.needsCheckpoint);
      return;
    }
    if (videoForm.textEncoder.trim() === "") {
      setVideoMessage(currentText.video.needsTextEncoder);
      return;
    }
    if (videoForm.loraModel.trim() === "") {
      setVideoMessage(currentText.video.needsDistilledLora);
      return;
    }
    if (videoForm.upscaleModel.trim() === "") {
      setVideoMessage(currentText.video.needsUpscaler);
      return;
    }
    setCreatingVideoJob(true);
    setActiveVideoProgress({
      job_id: "",
      prompt_id: null,
      stage: "preparing",
      progress: 1,
      message: currentText.video.submitting,
    });
    try {
      const result = await generateComfyLtxVideo({
        server_url: config.comfy_ui.server_url,
        project_id: videoForm.projectId,
        mode: videoForm.mode,
        checkpoint: videoForm.checkpoint.trim(),
        text_encoder: videoForm.textEncoder.trim(),
        lora_model: videoForm.loraModel.trim() || null,
        upscale_model: videoForm.upscaleModel.trim() || null,
        prompt: videoForm.prompt,
        negative_prompt: videoForm.negativePrompt,
        source_image_path: videoForm.sourceImagePath.trim() || null,
        source_audio_path: videoForm.sourceAudioPath.trim() || null,
        seed: videoForm.seed,
        width: normalizeVideoUiDimension(videoForm.width),
        height: normalizeVideoUiDimension(videoForm.height),
        duration_seconds: clampNumber(
          videoForm.durationSeconds,
          1,
          LTX_VIDEO_MAX_DURATION_SECONDS,
        ),
        fps: clampNumber(videoForm.fps, 8, 60),
        output_format: videoForm.outputFormat,
        camera_intensity: videoForm.cameraIntensity,
        motion_intensity: videoForm.motionIntensity,
        identity_preservation: videoForm.identityPreservation,
      });
      setVideoResult(result);
      if (result.outputs.length > 0) {
        setGeneratedVideoOutputs((current) => [
          ...result.outputs,
          ...current.filter(
            (output) =>
              !result.outputs.some(
                (next) => next.artifact.id === output.artifact.id,
              ),
          ),
        ]);
      }
      setCatalogJobs(await listGenerationJobs());
      setGalleryOutputs(await listGalleryOutputs());
      setVideoMessage(
        result.ok
          ? `${currentText.video.generated}: ${result.message}`
          : `${currentText.video.generationFailed}: ${result.message}`,
      );
    } catch (error) {
      setVideoMessage(
        `${currentText.video.generationFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setCreatingVideoJob(false);
      setActiveVideoProgress(null);
    }
  }

  async function handleLoadMusicOptions() {
    setLoadingMusicOptions(true);
    setMusicMessage(null);
    try {
      const options = await listComfyAceStepMusicOptions(
        config.comfy_ui.server_url,
      );
      setMusicOptions(options);
      setMusicForm((current) => ({
        ...current,
        model: chooseOption(current.model, options.checkpoints),
      }));
      setMusicMessage(`${currentText.music.optionsLoaded}: ${options.message}`);
    } catch (error) {
      setMusicMessage(
        `${currentText.music.optionsLoadFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setLoadingMusicOptions(false);
    }
  }

  async function handleGenerateMusic() {
    setMusicMessage(null);
    setMusicResult(null);
    setActiveMusicProgress(null);

    if (musicForm.projectId === "") {
      setMusicMessage(currentText.music.needsProject);
      return;
    }
    if (musicForm.stylePrompt.trim() === "") {
      setMusicMessage(currentText.music.needsPrompt);
      return;
    }

    setCreatingMusic(true);
    setActiveMusicProgress({
      job_id: "",
      prompt_id: null,
      stage: "preparing",
      progress: 1,
      message: currentText.music.submitting,
    });
    try {
      const result = await generateComfyAceStepMusic({
        server_url: config.comfy_ui.server_url,
        project_id: musicForm.projectId,
        checkpoint: musicForm.model,
        style_prompt: musicForm.stylePrompt,
        lyrics: musicForm.lyrics.trim() || null,
        instrumental: musicForm.instrumental && musicForm.lyrics.trim() === "",
        duration_seconds: clampNumber(musicForm.durationSeconds, 10, 600),
        language: musicForm.language,
        seed: musicForm.seed,
        quality_preset: musicForm.qualityPreset,
        candidate_count: clampNumber(musicForm.candidateCount, 1, 4),
        output_format: "mp3",
      });
      setMusicResult(result);
      if (result.outputs.length > 0) {
        setGeneratedMusicOutputs((current) => [
          ...result.outputs,
          ...current.filter(
            (output) =>
              !result.outputs.some(
                (next) => next.artifact.id === output.artifact.id,
              ),
          ),
        ]);
      }
      setCatalogJobs(await listGenerationJobs());
      setGalleryOutputs(await listGalleryOutputs());
      setMusicMessage(
        result.ok
          ? `${currentText.music.generated}: ${result.message}`
          : `${currentText.music.generationFailed}: ${result.message}`,
      );
    } catch (error) {
      setMusicMessage(
        `${currentText.music.generationFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setCreatingMusic(false);
    }
  }

  async function handleLoadModel3dOptions() {
    setLoadingModel3dOptions(true);
    setModel3dMessage(null);
    try {
      const options = await listComfyHunyuan3dOptions(
        config.comfy_ui.server_url,
      );
      setModel3dOptions(options);
      setModel3dForm((current) => ({
        ...current,
        model: chooseOption(current.model, options.checkpoints),
      }));
      setModel3dMessage(
        `${currentText.model3d.optionsLoaded}: ${options.message}`,
      );
    } catch (error) {
      setModel3dMessage(
        `${currentText.model3d.optionsLoadFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setLoadingModel3dOptions(false);
    }
  }

  async function handleGenerateModel3d() {
    setModel3dMessage(null);
    setModel3dResult(null);
    setActiveModel3dProgress(null);

    if (model3dForm.projectId === "") {
      setModel3dMessage(currentText.model3d.needsProject);
      return;
    }
    if (model3dForm.sourceImagePath.trim() === "") {
      setModel3dMessage(currentText.model3d.needsImage);
      return;
    }
    if (model3dForm.model === "") {
      setModel3dMessage(currentText.model3d.needsModel);
      return;
    }

    setCreatingModel3d(true);
    setActiveModel3dProgress({
      job_id: "",
      prompt_id: null,
      stage: "preparing",
      progress: 1,
      message: currentText.model3d.submitting,
    });
    try {
      const result = await generateComfyHunyuan3dModel({
        server_url: config.comfy_ui.server_url,
        project_id: model3dForm.projectId,
        checkpoint: model3dForm.model,
        source_image_path: model3dForm.sourceImagePath.trim(),
        quality_preset: model3dForm.qualityPreset,
        simplification: model3dForm.simplification,
        seed: model3dForm.seed,
        output_format: model3dForm.outputFormat,
      });
      setModel3dResult(result);
      if (result.outputs.length > 0) {
        setGeneratedModel3dOutputs((current) => [
          ...result.outputs,
          ...current.filter(
            (output) =>
              !result.outputs.some(
                (next) => next.artifact.id === output.artifact.id,
              ),
          ),
        ]);
      }
      setCatalogJobs(await listGenerationJobs());
      setGalleryOutputs(await listGalleryOutputs());
      setModel3dMessage(
        result.ok
          ? `${currentText.model3d.generated}: ${result.message}`
          : `${currentText.model3d.generationFailed}: ${result.message}`,
      );
    } catch (error) {
      setModel3dMessage(
        `${currentText.model3d.generationFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setCreatingModel3d(false);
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

  async function reloadProjectData() {
    const [activeProjects, managedProjects, loadedJobs, loadedOutputs] =
      await Promise.all([
        listProjects(),
        listCatalogProjectRecords(showArchivedProjects),
        listGenerationJobs(),
        listGalleryOutputs(),
      ]);
    setProjects(activeProjects);
    setCatalogProjects(managedProjects);
    setCatalogJobs(loadedJobs);
    setGalleryOutputs(loadedOutputs);
    return activeProjects;
  }

  async function handleRefreshProjects() {
    setLoadingProjects(true);
    setProjectMessage(null);
    try {
      await reloadProjectData();
    } catch (error) {
      setProjectMessage(
        `${currentText.projects.loadFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setLoadingProjects(false);
    }
  }

  function selectProjectAcrossCreators(projectId: string) {
    setImageForm((current) => ({ ...current, projectId }));
    setVideoForm((current) => ({ ...current, projectId }));
    setMusicForm((current) => ({ ...current, projectId }));
    setModel3dForm((current) => ({ ...current, projectId }));
  }

  function handleOpenProject(projectId: string) {
    const project = projects.find(
      (candidate) => candidate.manifest.id === projectId,
    );
    if (!project) {
      setProjectMessage(currentText.projects.archivedCannotOpen);
      return;
    }
    selectProjectAcrossCreators(projectId);
    setProjectMessage(
      currentText.projects.opened.replace("{name}", project.manifest.name),
    );
  }

  async function handleRenameProject(projectId: string, name: string) {
    setProjectActionId(projectId);
    setProjectMessage(null);
    try {
      await renameProject({ project_id: projectId, name });
      await reloadProjectData();
      setProjectMessage(currentText.projects.renamed);
    } catch (error) {
      setProjectMessage(
        `${currentText.projects.renameFailed}: ${safeMessage(error)}`,
      );
      throw error;
    } finally {
      setProjectActionId(null);
    }
  }

  async function handleDuplicateProject(project: CatalogProject) {
    setProjectActionId(project.id);
    setProjectMessage(null);
    try {
      const result = await duplicateProject({
        project_id: project.id,
        name: currentText.projects.copyName.replace("{name}", project.name),
      });
      await reloadProjectData();
      selectProjectAcrossCreators(result.project.manifest.id);
      setProjectMessage(
        currentText.projects.duplicated.replace(
          "{name}",
          result.project.manifest.name,
        ),
      );
    } catch (error) {
      setProjectMessage(
        `${currentText.projects.duplicateFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setProjectActionId(null);
    }
  }

  async function handleSetProjectArchived(
    project: CatalogProject,
    archived: boolean,
  ) {
    setProjectActionId(project.id);
    setProjectMessage(null);
    try {
      await setProjectArchived({ project_id: project.id, archived });
      await reloadProjectData();
      setProjectMessage(
        archived
          ? currentText.projects.archived
          : currentText.projects.restored,
      );
    } catch (error) {
      setProjectMessage(
        `${currentText.projects.archiveFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setProjectActionId(null);
    }
  }

  async function handleExportProject(project: CatalogProject) {
    const destination = await openDialog({
      directory: true,
      multiple: false,
      title: currentText.projects.exportDialogTitle,
    });
    if (typeof destination !== "string") {
      return;
    }
    setProjectActionId(project.id);
    setProjectMessage(null);
    try {
      const result = await exportProject({
        project_id: project.id,
        destination_parent_path: destination,
      });
      setProjectMessage(
        currentText.projects.exported.replace("{path}", result.export_path),
      );
    } catch (error) {
      setProjectMessage(
        `${currentText.projects.exportFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setProjectActionId(null);
    }
  }

  async function handleImportProject() {
    const source = await openDialog({
      directory: true,
      multiple: false,
      title: currentText.projects.importDialogTitle,
    });
    if (typeof source !== "string") {
      return;
    }
    setImportingProject(true);
    setProjectMessage(null);
    try {
      const result = await importProject({ source_directory_path: source });
      await reloadProjectData();
      selectProjectAcrossCreators(result.project.manifest.id);
      setProjectMessage(
        currentText.projects.imported.replace(
          "{name}",
          result.project.manifest.name,
        ),
      );
    } catch (error) {
      setProjectMessage(
        `${currentText.projects.importFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setImportingProject(false);
    }
  }

  async function handleImportProjectAssets(project: CatalogProject) {
    const selected = await openDialog({
      directory: false,
      multiple: true,
      title: currentText.projects.assetDialogTitle,
      filters: [
        {
          name: currentText.projects.supportedAssets,
          extensions: [
            "png",
            "jpg",
            "jpeg",
            "webp",
            "bmp",
            "gif",
            "wav",
            "mp3",
            "flac",
            "ogg",
            "m4a",
            "aac",
            "mp4",
            "webm",
            "mov",
            "mkv",
            "avi",
            "glb",
            "gltf",
            "obj",
            "fbx",
            "stl",
          ],
        },
      ],
    });
    const sourcePaths = Array.isArray(selected)
      ? selected
      : typeof selected === "string"
        ? [selected]
        : [];
    if (sourcePaths.length === 0) {
      return;
    }
    setProjectActionId(project.id);
    setProjectMessage(null);
    try {
      const result = await importProjectAssets({
        project_id: project.id,
        source_paths: sourcePaths,
      });
      setProjectMessage(
        currentText.projects.assetsImported.replace(
          "{count}",
          String(result.assets.length),
        ),
      );
    } catch (error) {
      setProjectMessage(
        `${currentText.projects.assetImportFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setProjectActionId(null);
    }
  }

  async function handleRefreshGallery() {
    setLoadingGalleryOutputs(true);
    setGalleryMessage(null);
    try {
      setGalleryOutputs(await listGalleryOutputs());
    } catch (error) {
      setGalleryMessage(
        `Gallery outputs could not be loaded: ${safeMessage(error)}`,
      );
    } finally {
      setLoadingGalleryOutputs(false);
    }
  }

  async function handleDeleteGalleryOutput(output: GalleryOutputRecord) {
    const artifactId = output.artifact.id;
    setDeletingGalleryOutputIds((current) => [...current, artifactId]);
    setGalleryMessage(null);
    try {
      await deleteProjectOutput({ artifact_id: artifactId });
      setGalleryOutputs((current) =>
        current.filter((item) => item.artifact.id !== artifactId),
      );
      setGeneratedOutputs((current) =>
        current.filter((item) => item.artifact.id !== artifactId),
      );
      setGeneratedVideoOutputs((current) =>
        current.filter((item) => item.artifact.id !== artifactId),
      );
      setGeneratedMusicOutputs((current) =>
        current.filter((item) => item.artifact.id !== artifactId),
      );
      setGeneratedModel3dOutputs((current) =>
        current.filter((item) => item.artifact.id !== artifactId),
      );
      setGalleryMessage(
        `${currentText.gallery.deleteComplete}: ${output.filename}`,
      );
    } catch (error) {
      setGalleryMessage(
        `${currentText.gallery.deleteFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setDeletingGalleryOutputIds((current) =>
        current.filter((id) => id !== artifactId),
      );
    }
  }

  async function handleCreateProject() {
    setCreatingProject(true);
    setProjectMessage(null);
    try {
      const created = await createProject({ name: projectName });
      await reloadProjectData();
      selectProjectAcrossCreators(created.manifest.id);
      setProjectName("");
      setProjectMessage(currentText.projects.created);
    } catch (error) {
      setProjectMessage(
        `${currentText.projects.createFailed}: ${safeMessage(error)}`,
      );
    } finally {
      setCreatingProject(false);
    }
  }

  function handleCreateMockJob(projectId?: string) {
    const project =
      projects.find((candidate) => candidate.manifest.id === projectId) ??
      projects[0];
    if (project === undefined) {
      setProjectMessage(currentText.projects.createBeforeMock);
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
              {currentText.appName}
            </h1>
            <p className="mt-1 text-xs text-slate-500">Foundation</p>
          </div>
        </div>

        <nav aria-label={currentText.navAria} className="space-y-1">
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

        <div className="mt-auto space-y-3">
          <div className="rounded-md border border-border bg-slate-50 p-3 text-xs leading-5 text-slate-600">
            <p className="font-medium text-slate-900">
              {currentText.sidebar.localProfileTitle}
            </p>
            <p>{currentText.sidebar.localProfileDescription}</p>
          </div>
        </div>
      </aside>

      <main className="flex min-w-0 flex-1 flex-col">
        <header className="flex flex-wrap items-start justify-between gap-4 border-b border-border bg-white px-8 py-5">
          <div>
            <p className="text-sm text-slate-500">{currentText.appSubtitle}</p>
            <h2 className="mt-1 text-2xl font-semibold tracking-normal">
              {viewTitle(activeView, currentText)}
            </h2>
          </div>
          <div
            className="flex items-center gap-2"
            aria-label={currentText.sidebar.language}
          >
            <Languages
              aria-hidden="true"
              className="text-slate-500"
              size={18}
            />
            <div className="grid h-9 grid-cols-2 rounded-md border border-border bg-slate-100 p-1">
              {(
                [
                  ["ja", currentText.sidebar.japanese],
                  ["en", currentText.sidebar.english],
                ] as const
              ).map(([language, label]) => (
                <button
                  key={language}
                  className={`rounded px-3 text-xs font-medium transition ${
                    locale === language
                      ? "bg-slate-900 text-white shadow-sm"
                      : "text-slate-700 hover:text-slate-950"
                  }`}
                  type="button"
                  onClick={() => handleLanguageChange(language)}
                >
                  {label}
                </button>
              ))}
            </div>
          </div>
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
              aceStepConnectionResult={aceStepConnectionResult}
              aceStepProcessStatus={aceStepProcessStatus}
              config={config}
              connectionResult={connectionResult}
              enhancementResult={enhancementResult}
              loadingConfig={loadingConfig}
              onAceStepConnectionTest={handleAceStepConnectionTest}
              onAceStepStart={handleStartAceStep}
              onAceStepStop={handleStopAceStep}
              onAceStepFieldChange={updateAceStepField}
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
              testingAceStepConnection={testingAceStepConnection}
              startingAceStep={startingAceStep}
              stoppingAceStep={stoppingAceStep}
              testingConnection={testingConnection}
              uiText={currentText}
            />
          ) : activeView === "image" ? (
            <ImageGenerationView
              activeProgress={activeImageProgress}
              cancellingImage={cancellingImage}
              config={config}
              form={imageForm}
              generatedOutputs={generatedOutputs}
              generationElapsedSeconds={generationElapsedSeconds}
              generatingImage={generatingImage}
              imageMessage={imageMessage}
              imageOptions={imageOptions}
              imageResult={imageResult}
              loadingImageOptions={loadingImageOptions}
              projects={projects}
              onCancelImageGeneration={handleCancelImageGeneration}
              uiText={currentText}
              onGenerateImage={handleGenerateImage}
              onImageFieldChange={updateImageField}
              onLoadImageOptions={handleLoadImageOptions}
            />
          ) : activeView === "video" ? (
            <VideoGenerationView
              activeProgress={activeVideoProgress}
              creating={creatingVideoJob}
              form={videoForm}
              generatedOutputs={generatedVideoOutputs}
              loadingOptions={loadingVideoOptions}
              message={videoMessage}
              projects={projects}
              sourceAudioPreviewUrl={videoSourceAudioPreview}
              sourceImagePreviewUrl={videoSourceImagePreview}
              uiText={currentText}
              videoResult={videoResult}
              videoOptions={videoOptions}
              onCreateJob={handleCreateVideoJob}
              onFieldChange={updateVideoField}
              onLoadOptions={handleLoadVideoOptions}
              onSourceAudioFile={handleVideoSourceAudioFile}
              onSourceImageFile={handleVideoSourceImageFile}
            />
          ) : activeView === "music" ? (
            <MusicGenerationView
              activeProgress={activeMusicProgress}
              creating={creatingMusic}
              form={musicForm}
              generatedOutputs={generatedMusicOutputs}
              loadingOptions={loadingMusicOptions}
              message={musicMessage}
              musicOptions={musicOptions}
              projects={projects}
              result={musicResult}
              comfyServerUrl={config.comfy_ui.server_url}
              uiText={currentText}
              onFieldChange={updateMusicField}
              onGenerate={handleGenerateMusic}
              onLoadOptions={handleLoadMusicOptions}
            />
          ) : activeView === "threeD" ? (
            <Model3dGenerationView
              activeProgress={activeModel3dProgress}
              creating={creatingModel3d}
              form={model3dForm}
              generatedOutputs={generatedModel3dOutputs}
              loadingOptions={loadingModel3dOptions}
              message={model3dMessage}
              model3dOptions={model3dOptions}
              projects={projects}
              result={model3dResult}
              sourceImagePreviewUrl={modelSourceImagePreview}
              comfyServerUrl={config.comfy_ui.server_url}
              uiText={currentText}
              onFieldChange={updateModel3dField}
              onGenerate={handleGenerateModel3d}
              onLoadOptions={handleLoadModel3dOptions}
              onSourceImageFile={handleModelSourceImageFile}
              stagingSourceImage={stagingModel3dSourceImage}
            />
          ) : activeView === "projects" ? (
            <ProjectsView
              activeProjectId={imageForm.projectId}
              busyProjectId={projectActionId}
              creatingProject={creatingProject}
              importingProject={importingProject}
              loadingProjects={loadingProjects}
              locale={locale}
              projectMessage={projectMessage}
              projectName={projectName}
              projects={catalogProjects}
              recoveredJobCount={recoveredJobCount}
              showArchived={showArchivedProjects}
              uiText={currentText.projects}
              onCreateProject={handleCreateProject}
              onDuplicateProject={handleDuplicateProject}
              onExportProject={handleExportProject}
              onImportAssets={handleImportProjectAssets}
              onImportProject={handleImportProject}
              onOpenProject={handleOpenProject}
              onProjectNameChange={setProjectName}
              onRefreshProjects={handleRefreshProjects}
              onRenameProject={handleRenameProject}
              onSetArchived={handleSetProjectArchived}
              onShowArchivedChange={setShowArchivedProjects}
            />
          ) : activeView === "queue" ? (
            <QueueView
              catalogJobs={catalogJobs}
              jobs={jobs}
              projects={projects}
              recoveredJobCount={recoveredJobCount}
              uiText={currentText.queue}
              onCancelJob={handleCancelJob}
              onCreateMockJob={handleCreateMockJob}
            />
          ) : activeView === "gallery" ? (
            <GalleryView
              deletingOutputIds={deletingGalleryOutputIds}
              loading={loadingGalleryOutputs}
              message={galleryMessage}
              outputs={galleryOutputs}
              uiText={currentText}
              onDelete={handleDeleteGalleryOutput}
              onRefresh={handleRefreshGallery}
            />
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
  aceStepConnectionResult: AceStepConnectionResult | null;
  aceStepProcessStatus: AceStepProcessStatus | null;
  config: AppConfig;
  loadingConfig: boolean;
  saveMessage: string | null;
  connectionResult: ComfyConnectionResult | null;
  runtimeInspection: ComfyRuntimeInspectionResult | null;
  testingConnection: boolean;
  testingAceStepConnection: boolean;
  startingAceStep: boolean;
  stoppingAceStep: boolean;
  inspectingRuntime: boolean;
  pluginRegistry: ReturnType<typeof loadPluginRegistry>;
  promptInput: string;
  promptMode: PromptEnhancerMode;
  profileId: PromptProfileId;
  enhancementResult: PromptEnhancementResult | null;
  uiText: UiText;
  onComfyFieldChange: (
    field: keyof AppConfig["comfy_ui"],
    value: string | boolean,
  ) => void;
  onAceStepFieldChange: (
    field: keyof AppConfig["ace_step"],
    value: string,
  ) => void;
  onSave: () => Promise<void>;
  onConnectionTest: () => Promise<void>;
  onAceStepConnectionTest: () => Promise<void>;
  onAceStepStart: () => Promise<void>;
  onAceStepStop: () => Promise<void>;
  onRuntimeInspection: () => Promise<void>;
  onPromptInputChange: (value: string) => void;
  onModeChange: (mode: PromptEnhancerMode) => void;
  onProfileChange: (profileId: PromptProfileId) => void;
  onMockEnhance: () => Promise<void>;
}

interface ProjectsViewProps {
  projects: CatalogProject[];
  activeProjectId: string;
  busyProjectId: string | null;
  importingProject: boolean;
  projectName: string;
  projectMessage: string | null;
  recoveredJobCount: number;
  showArchived: boolean;
  loadingProjects: boolean;
  creatingProject: boolean;
  locale: Locale;
  uiText: UiText["projects"];
  onProjectNameChange: (value: string) => void;
  onCreateProject: () => Promise<void>;
  onDuplicateProject: (project: CatalogProject) => Promise<void>;
  onExportProject: (project: CatalogProject) => Promise<void>;
  onImportAssets: (project: CatalogProject) => Promise<void>;
  onImportProject: () => Promise<void>;
  onOpenProject: (projectId: string) => void;
  onRenameProject: (projectId: string, name: string) => Promise<void>;
  onRefreshProjects: () => Promise<void>;
  onSetArchived: (project: CatalogProject, archived: boolean) => Promise<void>;
  onShowArchivedChange: (value: boolean) => void;
}

interface ImageGenerationViewProps {
  activeProgress: ComfyImageGenerationProgressEvent | null;
  cancellingImage: boolean;
  config: AppConfig;
  projects: ProjectSummary[];
  form: ImageFormState;
  imageOptions: ComfyImageGenerationOptions | null;
  imageResult: GenerateComfyCheckpointImageResult | null;
  generatedOutputs: GeneratedImageOutput[];
  generationElapsedSeconds: number;
  imageMessage: string | null;
  loadingImageOptions: boolean;
  generatingImage: boolean;
  uiText: UiText;
  onImageFieldChange: <K extends keyof ImageFormState>(
    field: K,
    value: ImageFormState[K],
  ) => void;
  onCancelImageGeneration: () => Promise<void>;
  onLoadImageOptions: () => Promise<void>;
  onGenerateImage: () => Promise<void>;
}

function ImageGenerationView(props: ImageGenerationViewProps) {
  const text = props.uiText.image;
  const diffusionModelOptions = zImageBaseModelOptions(
    props.imageOptions?.diffusion_models ?? [],
  );
  const turboModelOptions = zImageTurboModelOptions(
    props.imageOptions?.diffusion_models ?? [],
  );
  const generationBlocker = imageGenerationBlocker(
    props.projects,
    props.form,
    props.imageOptions,
    props.uiText,
  );
  const canGenerate = generationBlocker === null && !props.generatingImage;
  const generateButtonClass = props.generatingImage
    ? "bg-accent text-white"
    : canGenerate
      ? "bg-slate-900 text-white hover:bg-slate-800"
      : "border border-border bg-slate-200 text-slate-500";

  return (
    <div className="space-y-6">
      <section className="surface p-5">
        <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
          <div>
            <h3 className="text-lg font-semibold">{text.existingComfyTitle}</h3>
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
              {text.loadModels}
            </button>
            <button
              className={`inline-flex h-10 items-center gap-2 rounded-md px-3 text-sm disabled:cursor-not-allowed ${generateButtonClass}`}
              disabled={!canGenerate}
              type="button"
              title={generationBlocker ?? undefined}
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
              {props.generatingImage ? text.generating : text.generate}
            </button>
            {props.generatingImage ? (
              <button
                className="inline-flex h-10 items-center gap-2 rounded-md border border-rose-200 bg-white px-3 text-sm text-rose-700 hover:bg-rose-50 disabled:cursor-not-allowed disabled:opacity-60"
                disabled={
                  props.cancellingImage || props.activeProgress?.job_id == null
                }
                type="button"
                onClick={props.onCancelImageGeneration}
              >
                {props.cancellingImage ? (
                  <Loader2
                    aria-hidden="true"
                    className="animate-spin"
                    size={16}
                  />
                ) : (
                  <XCircle aria-hidden="true" size={16} />
                )}
                {props.cancellingImage ? text.cancelling : text.cancel}
              </button>
            ) : null}
          </div>
        </div>
        {generationBlocker && !props.generatingImage ? (
          <div className="mb-4 flex items-start gap-2 rounded-md border border-amber-200 bg-amber-50 p-3 text-sm text-amber-900">
            <Info aria-hidden="true" className="mt-0.5 shrink-0" size={16} />
            <p>{generationBlocker}</p>
          </div>
        ) : null}

        <div className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_320px]">
          <div className="space-y-4">
            <div className="grid gap-4 lg:grid-cols-2">
              <label className="block text-sm font-medium text-slate-700">
                {text.project}
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={props.form.projectId}
                  onChange={(event) =>
                    props.onImageFieldChange("projectId", event.target.value)
                  }
                >
                  {props.projects.length === 0 ? (
                    <option value="">{text.noProject}</option>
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
                {props.projects.length === 0 ? (
                  <p className="mt-2 text-xs font-normal text-amber-700">
                    {text.createProjectFirst}
                  </p>
                ) : null}
              </label>

              <div className="block text-sm font-medium text-slate-700">
                {text.generationPipeline}
                <p className="mt-2 flex min-h-10 items-center rounded-md border border-border bg-slate-50 px-3 text-sm font-normal text-slate-700">
                  {text.integratedPipeline}
                </p>
              </div>
            </div>

            <div className="grid gap-4 lg:grid-cols-3">
              <label className="block text-sm font-medium text-slate-700">
                {text.baseModel}
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={props.form.diffusionModel}
                  onChange={(event) =>
                    props.onImageFieldChange(
                      "diffusionModel",
                      event.target.value,
                    )
                  }
                >
                  {diffusionModelOptions.length ? null : (
                    <option value="">{text.loadModelsFirst}</option>
                  )}
                  {optionList(
                    diffusionModelOptions,
                    props.form.diffusionModel,
                  ).map((model) => (
                    <option key={model} value={model}>
                      {model}
                    </option>
                  ))}
                </select>
              </label>

              <label className="block text-sm font-medium text-slate-700">
                {text.textEncoder}
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={props.form.textEncoder}
                  onChange={(event) =>
                    props.onImageFieldChange("textEncoder", event.target.value)
                  }
                >
                  {props.imageOptions?.text_encoders.length ? null : (
                    <option value="">{text.loadModelsFirst}</option>
                  )}
                  {optionList(
                    props.imageOptions?.text_encoders,
                    props.form.textEncoder,
                  ).map((encoder) => (
                    <option key={encoder} value={encoder}>
                      {encoder}
                    </option>
                  ))}
                </select>
              </label>

              <label className="block text-sm font-medium text-slate-700">
                {text.vae}
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={props.form.vaeModel}
                  onChange={(event) =>
                    props.onImageFieldChange("vaeModel", event.target.value)
                  }
                >
                  {props.imageOptions?.vae_models.length ? null : (
                    <option value="">{text.loadModelsFirst}</option>
                  )}
                  {optionList(
                    props.imageOptions?.vae_models,
                    props.form.vaeModel,
                  ).map((vae) => (
                    <option key={vae} value={vae}>
                      {vae}
                    </option>
                  ))}
                </select>
              </label>

              <label className="block text-sm font-medium text-slate-700">
                {text.turboModel}
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={props.form.turboModel}
                  onChange={(event) =>
                    props.onImageFieldChange("turboModel", event.target.value)
                  }
                >
                  {turboModelOptions.length ? null : (
                    <option value="">{text.loadModelsFirst}</option>
                  )}
                  {optionList(turboModelOptions, props.form.turboModel).map(
                    (model) => (
                      <option key={model} value={model}>
                        {model}
                      </option>
                    ),
                  )}
                </select>
              </label>

              <label className="block text-sm font-medium text-slate-700">
                {text.upscaleModel}
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={props.form.upscaleModel}
                  onChange={(event) =>
                    props.onImageFieldChange("upscaleModel", event.target.value)
                  }
                >
                  {props.imageOptions?.upscale_models.length ? null : (
                    <option value="">{text.loadModelsFirst}</option>
                  )}
                  {optionList(
                    props.imageOptions?.upscale_models,
                    props.form.upscaleModel,
                  ).map((model) => (
                    <option key={model} value={model}>
                      {model}
                    </option>
                  ))}
                </select>
              </label>
            </div>

            <label className="block text-sm font-medium text-slate-700">
              {text.prompt}
              <textarea
                className="mt-2 min-h-28 w-full resize-y rounded-md border border-border bg-white p-3 text-sm"
                value={props.form.prompt}
                onChange={(event) =>
                  props.onImageFieldChange("prompt", event.target.value)
                }
              />
            </label>

            <label className="block text-sm font-medium text-slate-700">
              {text.negativePrompt}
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
                label={text.seed}
                min={-1}
                step={1}
                value={props.form.seed}
                onChange={(value) => props.onImageFieldChange("seed", value)}
              />
              <NumberField
                label={text.width}
                min={64}
                step={8}
                value={props.form.width}
                onChange={(value) => props.onImageFieldChange("width", value)}
              />
              <NumberField
                label={text.height}
                min={64}
                step={8}
                value={props.form.height}
                onChange={(value) => props.onImageFieldChange("height", value)}
              />
              <NumberField
                label={text.steps}
                min={1}
                step={1}
                value={props.form.steps}
                onChange={(value) => props.onImageFieldChange("steps", value)}
              />
              <NumberField
                label={text.cfg}
                min={1}
                step={0.5}
                value={props.form.cfg}
                onChange={(value) => props.onImageFieldChange("cfg", value)}
              />
              <label className="block text-sm font-medium text-slate-700">
                {text.sampler}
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
                {text.scheduler}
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
              blocker={generationBlocker}
              elapsedSeconds={props.generationElapsedSeconds}
              generating={props.generatingImage}
              message={props.imageMessage}
              options={props.imageOptions}
              progressEvent={props.activeProgress}
              result={props.imageResult}
              uiText={props.uiText}
            />
            {props.imageResult?.outputs.map((output) => (
              <GeneratedOutputPreview
                key={output.artifact.id}
                output={output}
                uiText={props.uiText}
              />
            ))}
          </div>
        </div>
      </section>

      <SessionOutputsView
        outputs={props.generatedOutputs}
        uiText={props.uiText}
      />
    </div>
  );
}

function NumberField({
  label,
  min,
  max,
  step,
  value,
  onChange,
}: {
  label: string;
  min: number;
  max?: number;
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
        max={max}
        step={step}
        type="number"
        value={value}
        onChange={(event) => {
          const nextValue = Number(event.target.value);
          onChange(max === undefined ? nextValue : Math.min(nextValue, max));
        }}
      />
    </label>
  );
}

function StatusPanel({
  blocker,
  elapsedSeconds,
  generating,
  message,
  options,
  progressEvent,
  result,
  uiText,
}: {
  blocker: string | null;
  elapsedSeconds: number;
  generating: boolean;
  message: string | null;
  options: ComfyImageGenerationOptions | null;
  progressEvent: ComfyImageGenerationProgressEvent | null;
  result: GenerateComfyCheckpointImageResult | null;
  uiText: UiText;
}) {
  const text = uiText.image;
  const ok = result?.ok ?? options?.ok ?? null;
  const tone = generating
    ? "border-accent/40 bg-emerald-50"
    : blocker
      ? "border-amber-200 bg-amber-50"
      : ok === true
        ? "border-emerald-200 bg-emerald-50"
        : ok === false
          ? "border-rose-200 bg-rose-50"
          : "border-border bg-slate-50";
  const title = generating
    ? text.generationInProgress
    : blocker
      ? text.generateDisabled
      : result
        ? result.ok
          ? text.imageGenerated
          : result.job.status === "cancelled"
            ? text.cancelRequested
            : result.title
        : options
          ? options.ok
            ? text.optionsLoaded
            : options.title
          : text.ready;
  const body = generating
    ? (progressEvent?.message ?? text.waitingForOutputsBody)
    : (blocker ??
      (result
        ? result.ok
          ? text.imageGeneratedBody
          : message
        : options?.ok
          ? text.optionsLoadedBody
          : message));

  return (
    <div className={`rounded-md border p-4 text-sm ${tone}`}>
      <div className="flex items-center gap-2">
        <span
          className={`status-dot ${
            generating
              ? "bg-accent"
              : blocker
                ? "bg-warning"
                : ok === true
                  ? "bg-success"
                  : ok === false
                    ? "bg-danger"
                    : "bg-slate-300"
          }`}
        />
        <p className="font-medium text-slate-900">{title}</p>
      </div>
      {body ? <p className="mt-2 text-slate-700">{body}</p> : null}
      {generating ? (
        <GenerationProgress
          elapsedSeconds={elapsedSeconds}
          progressPercent={progressEvent?.progress}
          uiText={uiText}
        />
      ) : null}
      {generating && progressEvent ? (
        <p className="mt-2 text-xs text-slate-600">
          {text.backendStage}: {progressEvent.stage}
          {progressEvent.prompt_id
            ? ` / ${text.promptId}: ${progressEvent.prompt_id}`
            : ""}
        </p>
      ) : null}
      {options?.missing_nodes.length ? (
        <p className="mt-2 text-xs text-rose-800">
          {text.missingNodes}: {options.missing_nodes.join(", ")}
        </p>
      ) : null}
      {result?.prompt_id ? (
        <p className="mt-2 text-xs text-slate-500">
          {text.promptId}: {result.prompt_id}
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

function GenerationProgress({
  elapsedSeconds,
  progressPercent,
  uiText,
}: {
  elapsedSeconds: number;
  progressPercent?: number;
  uiText: UiText;
}) {
  const text = uiText.image;
  const progress =
    progressPercent == null
      ? estimatedGenerationProgress(elapsedSeconds)
      : Math.max(1, Math.min(99, progressPercent));

  return (
    <div className="mt-4">
      <div className="flex items-center justify-between gap-3 text-xs text-slate-600">
        <span>{text.waitingForOutput}</span>
        <span>{formatElapsedSeconds(elapsedSeconds)}</span>
      </div>
      <div className="mt-2 h-2 overflow-hidden rounded-full bg-white/80">
        <div
          aria-hidden="true"
          className="generation-progress-fill h-full rounded-full bg-accent"
          style={{ width: `${progress}%` }}
        />
      </div>
      <p className="mt-2 text-xs text-slate-600">{text.progressNote}</p>
    </div>
  );
}

function GeneratedOutputPreview({
  output,
  uiText,
}: {
  output: GeneratedImageOutput;
  uiText: UiText;
}) {
  return (
    <div className="rounded-md border border-border bg-white p-3">
      <OutputImagePreview
        alt={output.artifact.relative_path}
        failureText={uiText.image.previewLoadFailed}
        path={output.absolute_path}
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
      <ImageDownloadButton
        filename={output.source.filename}
        path={output.absolute_path}
        uiText={uiText}
      />
    </div>
  );
}

function OutputImagePreview({
  alt,
  failureText = "Preview could not be loaded",
  path,
}: {
  alt: string;
  failureText?: string;
  path: string;
}) {
  const [loadFailed, setLoadFailed] = useState(false);

  useEffect(() => {
    setLoadFailed(false);
  }, [path]);

  if (loadFailed) {
    return (
      <div className="flex aspect-square w-full flex-col items-center justify-center gap-2 rounded-md border border-dashed border-border bg-slate-50 p-4 text-center text-sm text-slate-500">
        <XCircle aria-hidden="true" size={20} />
        <span>{failureText}</span>
      </div>
    );
  }

  return (
    <img
      alt={alt}
      className="aspect-square w-full rounded-md border border-border object-contain"
      src={convertFileSrc(path)}
      onError={() => setLoadFailed(true)}
    />
  );
}

function VideoGenerationView({
  activeProgress,
  creating,
  form,
  generatedOutputs,
  loadingOptions,
  message,
  projects,
  sourceAudioPreviewUrl,
  sourceImagePreviewUrl,
  uiText,
  videoResult,
  videoOptions,
  onCreateJob,
  onFieldChange,
  onLoadOptions,
  onSourceAudioFile,
  onSourceImageFile,
}: {
  activeProgress: ComfyVideoGenerationProgressEvent | null;
  creating: boolean;
  form: VideoFormState;
  generatedOutputs: GeneratedVideoOutput[];
  loadingOptions: boolean;
  message: string | null;
  projects: ProjectSummary[];
  sourceAudioPreviewUrl: string | null;
  sourceImagePreviewUrl: string | null;
  uiText: UiText;
  videoResult: GenerateComfyLtxVideoResult | null;
  videoOptions: ComfyVideoGenerationOptions | null;
  onCreateJob: () => Promise<void>;
  onFieldChange: <K extends keyof VideoFormState>(
    field: K,
    value: VideoFormState[K],
  ) => void;
  onLoadOptions: () => Promise<void>;
  onSourceAudioFile: (file: File) => void;
  onSourceImageFile: (file: File) => void;
}) {
  const text = uiText.video;

  return (
    <div className="space-y-6">
      <section className="surface p-5">
        <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
          <div>
            <h3 className="text-lg font-semibold">{text.title}</h3>
            <p className="mt-1 max-w-3xl text-sm text-slate-500">
              {text.description}
            </p>
          </div>
          <div className="flex flex-wrap gap-2">
            <button
              className="inline-flex h-10 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-60"
              disabled={loadingOptions}
              type="button"
              onClick={onLoadOptions}
            >
              {loadingOptions ? (
                <Loader2
                  aria-hidden="true"
                  className="animate-spin"
                  size={16}
                />
              ) : (
                <RefreshCw aria-hidden="true" size={16} />
              )}
              {loadingOptions ? text.loadingOptions : text.loadOptions}
            </button>
            <button
              className="inline-flex h-10 items-center gap-2 rounded-md bg-slate-900 px-3 text-sm text-white hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-60"
              disabled={creating}
              type="button"
              onClick={onCreateJob}
            >
              {creating ? (
                <Loader2
                  aria-hidden="true"
                  className="animate-spin"
                  size={16}
                />
              ) : (
                <PlayCircle aria-hidden="true" size={16} />
              )}
              {creating ? text.generating : text.generate}
            </button>
          </div>
        </div>

        <div className="grid gap-4 xl:grid-cols-[minmax(0,1fr)_320px]">
          <div className="space-y-4">
            <div className="grid gap-4 lg:grid-cols-2">
              <label className="block text-sm font-medium text-slate-700">
                {text.project}
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={form.projectId}
                  onChange={(event) =>
                    onFieldChange("projectId", event.target.value)
                  }
                >
                  {projects.length === 0 ? (
                    <option value="">{text.noProject}</option>
                  ) : null}
                  {projects.map((project) => (
                    <option
                      key={project.manifest.id}
                      value={project.manifest.id}
                    >
                      {project.manifest.name}
                    </option>
                  ))}
                </select>
              </label>

              <div className="block text-sm font-medium text-slate-700">
                {text.mode}
                <div className="mt-2 grid h-10 grid-cols-3 rounded-md border border-border bg-slate-100 p-1">
                  {(
                    [
                      ["t2v", text.t2v],
                      ["i2v", text.i2v],
                      ["ia2v", text.ia2v],
                    ] as const
                  ).map(([mode, label]) => (
                    <button
                      key={mode}
                      className={`rounded px-3 text-sm ${
                        form.mode === mode
                          ? "bg-white text-slate-950 shadow-sm"
                          : "text-slate-600 hover:text-slate-950"
                      }`}
                      type="button"
                      onClick={() => onFieldChange("mode", mode)}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
            </div>

            <div className="grid gap-4 lg:grid-cols-2">
              <VideoModelSelect
                label={text.checkpoint}
                options={videoOptions?.checkpoints}
                placeholder={text.loadOptionsFirst}
                value={form.checkpoint}
                onChange={(value) => onFieldChange("checkpoint", value)}
              />
              <VideoModelSelect
                label={text.textEncoder}
                options={videoOptions?.text_encoders}
                placeholder={text.loadOptionsFirst}
                value={form.textEncoder}
                onChange={(value) => onFieldChange("textEncoder", value)}
              />
              <VideoModelSelect
                label={text.distilledLora}
                options={videoLoraOptions(videoOptions?.loras ?? [])}
                placeholder={text.loadOptionsFirst}
                value={form.loraModel}
                onChange={(value) => onFieldChange("loraModel", value)}
              />
              <VideoModelSelect
                label={text.latentUpscaler}
                options={videoOptions?.upscale_models}
                placeholder={text.loadOptionsFirst}
                value={form.upscaleModel}
                onChange={(value) => onFieldChange("upscaleModel", value)}
              />
            </div>

            <label className="block text-sm font-medium text-slate-700">
              {text.prompt}
              <textarea
                className="mt-2 min-h-28 w-full resize-y rounded-md border border-border bg-white p-3 text-sm"
                value={form.prompt}
                onChange={(event) =>
                  onFieldChange("prompt", event.target.value)
                }
              />
            </label>

            <label className="block text-sm font-medium text-slate-700">
              {text.negativePrompt}
              <textarea
                className="mt-2 min-h-24 w-full resize-y rounded-md border border-border bg-white p-3 text-sm"
                value={form.negativePrompt}
                onChange={(event) =>
                  onFieldChange("negativePrompt", event.target.value)
                }
              />
            </label>

            {form.mode === "i2v" || form.mode === "ia2v" ? (
              <SourceImageDropZone
                path={form.sourceImagePath}
                previewUrl={sourceImagePreviewUrl}
                text={text}
                onPathChange={(value) =>
                  onFieldChange("sourceImagePath", value)
                }
                onSourceImageFile={onSourceImageFile}
              />
            ) : null}

            {form.mode === "ia2v" ? (
              <SourceAudioDropZone
                path={form.sourceAudioPath}
                previewUrl={sourceAudioPreviewUrl}
                text={text}
                onPathChange={(value) =>
                  onFieldChange("sourceAudioPath", value)
                }
                onSourceAudioFile={onSourceAudioFile}
              />
            ) : null}

            <div className="grid gap-4 md:grid-cols-3">
              <NumberField
                label={text.duration}
                min={1}
                max={LTX_VIDEO_MAX_DURATION_SECONDS}
                step={1}
                value={form.durationSeconds}
                onChange={(value) => onFieldChange("durationSeconds", value)}
              />
              <NumberField
                label={text.width}
                min={512}
                step={64}
                value={form.width}
                onChange={(value) => onFieldChange("width", value)}
              />
              <NumberField
                label={text.height}
                min={512}
                step={64}
                value={form.height}
                onChange={(value) => onFieldChange("height", value)}
              />
              <NumberField
                label={text.fps}
                min={8}
                step={1}
                value={form.fps}
                onChange={(value) => onFieldChange("fps", value)}
              />
              <NumberField
                label={text.seed}
                min={-1}
                step={1}
                value={form.seed}
                onChange={(value) => onFieldChange("seed", value)}
              />
              <label className="block text-sm font-medium text-slate-700">
                {text.outputFormat}
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={form.outputFormat}
                  onChange={(event) =>
                    onFieldChange(
                      "outputFormat",
                      event.target.value as VideoFormState["outputFormat"],
                    )
                  }
                >
                  <option value="mp4">mp4</option>
                </select>
              </label>
            </div>

            <div className="grid gap-4 md:grid-cols-3">
              <VideoSelect
                label={text.cameraIntensity}
                options={[
                  ["none", text.none],
                  ["subtle", text.subtle],
                  ["normal", text.normal],
                  ["dynamic", text.dynamic],
                ]}
                value={form.cameraIntensity}
                onChange={(value) =>
                  onFieldChange(
                    "cameraIntensity",
                    value as VideoFormState["cameraIntensity"],
                  )
                }
              />
              <VideoSelect
                label={text.motionIntensity}
                options={[
                  ["low", text.low],
                  ["medium", text.medium],
                  ["high", text.high],
                ]}
                value={form.motionIntensity}
                onChange={(value) =>
                  onFieldChange(
                    "motionIntensity",
                    value as VideoFormState["motionIntensity"],
                  )
                }
              />
              <VideoSelect
                label={text.identityPreservation}
                options={[
                  ["standard", text.standard],
                  ["strong", text.strong],
                ]}
                value={form.identityPreservation}
                onChange={(value) =>
                  onFieldChange(
                    "identityPreservation",
                    value as VideoFormState["identityPreservation"],
                  )
                }
              />
            </div>
          </div>

          <div className="space-y-4">
            <VideoOptionsStatus options={videoOptions} uiText={uiText} />
            {creating || activeProgress ? (
              <VideoProgressStatus
                activeProgress={activeProgress}
                creating={creating}
                uiText={uiText}
              />
            ) : null}
            {videoResult?.outputs[0] ? (
              <GeneratedVideoCard
                output={videoResult.outputs[0]}
                uiText={uiText}
              />
            ) : null}
            {message ? (
              <div className="rounded-md border border-border bg-white p-4 text-sm text-slate-700">
                {message}
              </div>
            ) : null}
          </div>
        </div>
      </section>
      <section className="surface p-5">
        <h3 className="text-lg font-semibold">{text.currentSessionVideos}</h3>
        <p className="mt-1 text-sm text-slate-500">
          {text.currentSessionDescription}
        </p>
        {generatedOutputs.length === 0 ? (
          <p className="mt-4 text-sm text-slate-500">{text.noSessionVideos}</p>
        ) : (
          <div className="mt-4 grid gap-4 md:grid-cols-2 xl:grid-cols-3">
            {generatedOutputs.map((output) => (
              <GeneratedVideoCard
                key={output.artifact.id}
                output={output}
                uiText={uiText}
              />
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

function VideoProgressStatus({
  activeProgress,
  creating,
  uiText,
}: {
  activeProgress: ComfyVideoGenerationProgressEvent | null;
  creating: boolean;
  uiText: UiText;
}) {
  const text = uiText.video;
  const progress = clampNumber(activeProgress?.progress ?? 1, 0, 100);

  return (
    <div className="rounded-md border border-sky-200 bg-sky-50 p-4 text-sm text-sky-950">
      <div className="flex items-start gap-2">
        {creating ? (
          <Loader2
            aria-hidden="true"
            className="mt-0.5 shrink-0 animate-spin"
            size={16}
          />
        ) : (
          <CheckCircle2
            aria-hidden="true"
            className="mt-0.5 shrink-0"
            size={16}
          />
        )}
        <div className="min-w-0 flex-1">
          <p className="font-medium">
            {creating ? text.generationInProgress : text.ready}
          </p>
          <p className="mt-2 break-words">
            {activeProgress?.message ?? text.submitting}
          </p>
          <div className="mt-3 h-2 overflow-hidden rounded-full bg-white">
            <div
              className="h-full rounded-full bg-sky-600 transition-all"
              style={{ width: `${progress}%` }}
            />
          </div>
          <div className="mt-2 flex items-center justify-between gap-3 text-xs text-sky-800">
            <span>
              {text.backendStage}: {activeProgress?.stage ?? "preparing"}
            </span>
            <span>{progress}%</span>
          </div>
          {activeProgress?.prompt_id ? (
            <p className="mt-2 break-all text-xs text-sky-800">
              {text.promptId}: {activeProgress.prompt_id}
            </p>
          ) : null}
        </div>
      </div>
    </div>
  );
}

function GeneratedVideoCard({
  output,
  uiText,
}: {
  output: GeneratedVideoOutput;
  uiText: UiText;
}) {
  const filename = output.artifact.relative_path.split(/[\\/]/).pop();

  return (
    <article className="rounded-md border border-border bg-white p-3">
      <VideoPreview
        path={output.absolute_path}
        label={output.artifact.relative_path}
        failureText={uiText.video.previewLoadFailed}
      />
      <p className="mt-3 truncate text-sm font-semibold text-slate-950">
        {filename ?? output.source.filename}
      </p>
      <p className="mt-1 break-words text-xs text-slate-500">
        {output.artifact.relative_path}
      </p>
      <p className="mt-1 break-all text-xs text-slate-400">
        {output.absolute_path}
      </p>
    </article>
  );
}

function VideoPreview({
  failureText,
  label,
  path,
}: {
  failureText: string;
  label: string;
  path: string;
}) {
  const [loadFailed, setLoadFailed] = useState(false);

  if (loadFailed) {
    return (
      <div className="flex aspect-video w-full flex-col items-center justify-center gap-2 rounded-md border border-dashed border-border bg-slate-50 p-4 text-center text-sm text-slate-500">
        <XCircle aria-hidden="true" size={20} />
        <span>{failureText}</span>
      </div>
    );
  }

  return (
    <video
      aria-label={label}
      className="aspect-video w-full rounded-md border border-border bg-slate-950 object-contain"
      controls
      preload="metadata"
      src={convertFileSrc(path)}
      onError={() => setLoadFailed(true)}
    />
  );
}

function MusicGenerationView({
  activeProgress,
  creating,
  form,
  generatedOutputs,
  loadingOptions,
  message,
  musicOptions,
  projects,
  result,
  comfyServerUrl,
  uiText,
  onFieldChange,
  onGenerate,
  onLoadOptions,
}: {
  activeProgress: ComfyImageGenerationProgressEvent | null;
  creating: boolean;
  form: MusicFormState;
  generatedOutputs: GeneratedMusicOutput[];
  loadingOptions: boolean;
  message: string | null;
  musicOptions: ComfyAceStepMusicOptions | null;
  projects: ProjectSummary[];
  result: GenerateAceStepMusicResult | null;
  comfyServerUrl: string;
  uiText: UiText;
  onFieldChange: <K extends keyof MusicFormState>(
    field: K,
    value: MusicFormState[K],
  ) => void;
  onGenerate: () => Promise<void>;
  onLoadOptions: () => Promise<void>;
}) {
  const text = uiText.music;
  const modelOptions = musicOptions?.checkpoints ?? [];
  const canGenerate =
    !creating &&
    musicOptions?.ok === true &&
    form.projectId !== "" &&
    form.stylePrompt.trim() !== "" &&
    form.model !== "";
  const generateButtonClass = creating
    ? "bg-accent text-white"
    : canGenerate
      ? "bg-slate-900 text-white hover:bg-slate-800"
      : "border border-border bg-slate-200 text-slate-500";

  return (
    <div className="space-y-6">
      <section className="surface p-5">
        <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
          <div>
            <h3 className="text-lg font-semibold">{text.title}</h3>
            <p className="mt-1 max-w-3xl text-sm text-slate-500">
              {text.description}
            </p>
            <p className="mt-1 text-sm text-slate-500">
              {text.comfyServer}: {comfyServerUrl}
            </p>
          </div>
          <div className="flex gap-2">
            <button
              className="inline-flex h-10 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-60"
              disabled={loadingOptions || creating}
              type="button"
              onClick={onLoadOptions}
            >
              {loadingOptions ? (
                <Loader2
                  aria-hidden="true"
                  className="animate-spin"
                  size={16}
                />
              ) : (
                <RefreshCw aria-hidden="true" size={16} />
              )}
              {loadingOptions ? text.loadingModels : text.loadModels}
            </button>
            <button
              className={`inline-flex h-10 items-center gap-2 rounded-md px-3 text-sm disabled:cursor-not-allowed ${generateButtonClass}`}
              disabled={!canGenerate}
              type="button"
              onClick={onGenerate}
            >
              {creating ? (
                <Loader2
                  aria-hidden="true"
                  className="animate-spin"
                  size={16}
                />
              ) : (
                <PlayCircle aria-hidden="true" size={16} />
              )}
              {creating ? text.generating : text.generate}
            </button>
          </div>
        </div>

        {musicOptions && !musicOptions.ok ? (
          <div className="mb-5 rounded-md border border-sky-200 bg-sky-50 p-4 text-sm text-slate-700">
            <p className="font-medium text-slate-900">
              {uiText.music.engineNotReady}
            </p>
            <p className="mt-1">{musicOptions.message}</p>
          </div>
        ) : null}

        <div className="grid gap-4 lg:grid-cols-3">
          <label className="block text-sm font-medium text-slate-700">
            {text.project}
            <select
              className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
              value={form.projectId}
              onChange={(event) =>
                onFieldChange("projectId", event.target.value)
              }
            >
              {projects.length === 0 ? (
                <option value="">{text.noProject}</option>
              ) : null}
              {projects.map((project) => (
                <option key={project.manifest.id} value={project.manifest.id}>
                  {project.manifest.name}
                </option>
              ))}
            </select>
          </label>
          <label className="block text-sm font-medium text-slate-700">
            {text.model}
            <select
              className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
              disabled={loadingOptions}
              value={form.model}
              onChange={(event) => onFieldChange("model", event.target.value)}
            >
              <option value="">
                {musicOptions
                  ? text.selectComfyCheckpoint
                  : text.loadModelsFirst}
              </option>
              {modelOptions.map((model) => (
                <option key={model} value={model}>
                  {model}
                </option>
              ))}
            </select>
          </label>
          <label className="block text-sm font-medium text-slate-700">
            {text.qualityPreset}
            <select
              className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
              value={form.qualityPreset}
              onChange={(event) =>
                onFieldChange(
                  "qualityPreset",
                  event.target.value as MusicFormState["qualityPreset"],
                )
              }
            >
              <option value="draft">{text.draft}</option>
              <option value="balanced">{text.balanced}</option>
              <option value="high">{text.high}</option>
            </select>
          </label>
        </div>

        <div className="mt-4 grid gap-4 lg:grid-cols-2">
          <label className="block text-sm font-medium text-slate-700">
            {text.stylePrompt}
            <textarea
              className="mt-2 min-h-28 w-full resize-y rounded-md border border-border bg-white p-3 text-sm"
              value={form.stylePrompt}
              onChange={(event) =>
                onFieldChange("stylePrompt", event.target.value)
              }
            />
          </label>
          <label className="block text-sm font-medium text-slate-700">
            {text.lyrics}
            <textarea
              className="mt-2 min-h-28 w-full resize-y rounded-md border border-border bg-white p-3 text-sm"
              value={form.lyrics}
              onChange={(event) => onFieldChange("lyrics", event.target.value)}
            />
          </label>
        </div>

        <div className="mt-4 grid gap-4 md:grid-cols-3">
          <label className="flex h-10 items-center gap-2 self-end text-sm font-medium text-slate-700">
            <input
              checked={form.instrumental}
              disabled={form.lyrics.trim() !== ""}
              type="checkbox"
              onChange={(event) =>
                onFieldChange("instrumental", event.target.checked)
              }
            />
            {text.instrumental}
          </label>
          <NumberField
            label={text.duration}
            min={10}
            step={1}
            value={form.durationSeconds}
            onChange={(value) => onFieldChange("durationSeconds", value)}
          />
          <NumberField
            label={text.seed}
            min={-1}
            step={1}
            value={form.seed}
            onChange={(value) => onFieldChange("seed", value)}
          />
          <label className="block text-sm font-medium text-slate-700">
            {text.language}
            <select
              className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
              value={form.language}
              onChange={(event) =>
                onFieldChange(
                  "language",
                  event.target.value as MusicFormState["language"],
                )
              }
            >
              <option value="auto">{text.auto}</option>
              <option value="ja">{text.japanese}</option>
              <option value="en">{text.english}</option>
            </select>
          </label>
          <NumberField
            label={text.candidates}
            min={1}
            step={1}
            value={form.candidateCount}
            onChange={(value) => onFieldChange("candidateCount", value)}
          />
          <label className="block text-sm font-medium text-slate-700">
            {text.outputFormat}
            <select
              className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
              value={form.outputFormat}
              onChange={(event) =>
                onFieldChange(
                  "outputFormat",
                  event.target.value as MusicFormState["outputFormat"],
                )
              }
            >
              <option value="mp3">mp3</option>
            </select>
          </label>
        </div>

        {creating || activeProgress ? (
          <GenericProgressStatus
            activeProgress={activeProgress}
            creating={creating}
            readyLabel={text.ready}
            stageLabel={text.backendStage}
            title={creating ? text.generationInProgress : text.ready}
            fallbackMessage={text.submitting}
          />
        ) : null}
        {message ? (
          <div className="mt-4 rounded-md border border-border bg-white p-4 text-sm text-slate-700">
            {message}
          </div>
        ) : null}
        {result?.technical_details ? (
          <p className="mt-3 text-xs text-slate-500">
            {text.adapterMode}: {result.adapter_mode} /{" "}
            {result.technical_details}
          </p>
        ) : null}
      </section>

      <section className="surface p-5">
        <h3 className="text-lg font-semibold">{text.currentSessionMusic}</h3>
        <p className="mt-1 text-sm text-slate-500">
          {text.currentSessionDescription}
        </p>
        {generatedOutputs.length === 0 ? (
          <p className="mt-4 text-sm text-slate-500">{text.noSessionMusic}</p>
        ) : (
          <div className="mt-4 grid gap-4 md:grid-cols-2 xl:grid-cols-3">
            {generatedOutputs.map((output) => (
              <GeneratedMusicCard
                key={output.artifact.id}
                output={output}
                uiText={uiText}
              />
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

function Model3dGenerationView({
  activeProgress,
  creating,
  form,
  generatedOutputs,
  loadingOptions,
  message,
  model3dOptions,
  projects,
  result,
  sourceImagePreviewUrl,
  comfyServerUrl,
  uiText,
  onFieldChange,
  onGenerate,
  onLoadOptions,
  onSourceImageFile,
  stagingSourceImage,
}: {
  activeProgress: ComfyImageGenerationProgressEvent | null;
  creating: boolean;
  form: Model3dFormState;
  generatedOutputs: GeneratedModel3dOutput[];
  loadingOptions: boolean;
  message: string | null;
  model3dOptions: ComfyHunyuan3dOptions | null;
  projects: ProjectSummary[];
  result: GenerateHunyuan3dModelResult | null;
  sourceImagePreviewUrl: string | null;
  comfyServerUrl: string;
  uiText: UiText;
  onFieldChange: <K extends keyof Model3dFormState>(
    field: K,
    value: Model3dFormState[K],
  ) => void;
  onGenerate: () => Promise<void>;
  onLoadOptions: () => Promise<void>;
  onSourceImageFile: (file: File) => Promise<void>;
  stagingSourceImage: boolean;
}) {
  const text = uiText.model3d;
  const modelOptions = model3dOptions?.checkpoints ?? [];
  const canGenerate =
    !creating &&
    !stagingSourceImage &&
    model3dOptions?.ok === true &&
    form.projectId !== "" &&
    form.model !== "" &&
    form.sourceImagePath.trim() !== "";
  const generateButtonClass = creating
    ? "bg-accent text-white"
    : canGenerate
      ? "bg-slate-900 text-white hover:bg-slate-800"
      : "border border-border bg-slate-200 text-slate-500";

  return (
    <div className="space-y-6">
      <section className="surface p-5">
        <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
          <div>
            <h3 className="text-lg font-semibold">{text.title}</h3>
            <p className="mt-1 max-w-3xl text-sm text-slate-500">
              {text.description}
            </p>
            <p className="mt-1 text-sm text-slate-500">
              {text.comfyServer}: {comfyServerUrl}
            </p>
          </div>
          <div className="flex gap-2">
            <button
              className="inline-flex h-10 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-60"
              disabled={loadingOptions || creating}
              type="button"
              onClick={onLoadOptions}
            >
              {loadingOptions ? (
                <Loader2
                  aria-hidden="true"
                  className="animate-spin"
                  size={16}
                />
              ) : (
                <RefreshCw aria-hidden="true" size={16} />
              )}
              {loadingOptions ? text.loadingModels : text.loadModels}
            </button>
            <button
              className={`inline-flex h-10 items-center gap-2 rounded-md px-3 text-sm disabled:cursor-not-allowed ${generateButtonClass}`}
              disabled={!canGenerate}
              type="button"
              onClick={onGenerate}
            >
              {creating ? (
                <Loader2
                  aria-hidden="true"
                  className="animate-spin"
                  size={16}
                />
              ) : (
                <PlayCircle aria-hidden="true" size={16} />
              )}
              {creating ? text.generating : text.generate}
            </button>
          </div>
        </div>

        {model3dOptions && !model3dOptions.ok ? (
          <div className="mb-5 rounded-md border border-sky-200 bg-sky-50 p-4 text-sm text-slate-700">
            <p className="font-medium text-slate-900">{text.engineNotReady}</p>
            <p className="mt-1">{model3dOptions.message}</p>
          </div>
        ) : null}

        <div className="grid gap-4 lg:grid-cols-[minmax(0,1fr)_340px]">
          <div className="space-y-4">
            <div className="grid gap-4 md:grid-cols-3">
              <label className="block text-sm font-medium text-slate-700">
                {text.project}
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={form.projectId}
                  onChange={(event) =>
                    onFieldChange("projectId", event.target.value)
                  }
                >
                  {projects.length === 0 ? (
                    <option value="">{text.noProject}</option>
                  ) : null}
                  {projects.map((project) => (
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
                {text.model}
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  disabled={loadingOptions}
                  value={form.model}
                  onChange={(event) =>
                    onFieldChange("model", event.target.value)
                  }
                >
                  <option value="">
                    {model3dOptions
                      ? text.selectComfyCheckpoint
                      : text.loadModelsFirst}
                  </option>
                  {modelOptions.map((model) => (
                    <option key={model} value={model}>
                      {model}
                    </option>
                  ))}
                </select>
              </label>
              <label className="block text-sm font-medium text-slate-700">
                {text.qualityPreset}
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={form.qualityPreset}
                  onChange={(event) =>
                    onFieldChange(
                      "qualityPreset",
                      event.target.value as Model3dFormState["qualityPreset"],
                    )
                  }
                >
                  <option value="draft">{text.draft}</option>
                  <option value="standard">{text.standard}</option>
                  <option value="high">{text.high}</option>
                </select>
              </label>
            </div>

            <ModelSourceImageDropZone
              path={form.sourceImagePath}
              previewUrl={sourceImagePreviewUrl}
              text={text}
              onPathChange={(value) => onFieldChange("sourceImagePath", value)}
              onSourceImageFile={onSourceImageFile}
              stagingSourceImage={stagingSourceImage}
            />

            <div className="grid gap-4 md:grid-cols-2">
              <label className="block text-sm font-medium text-slate-700">
                {text.simplification}
                <select
                  className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
                  value={form.simplification}
                  onChange={(event) =>
                    onFieldChange(
                      "simplification",
                      event.target.value as Model3dFormState["simplification"],
                    )
                  }
                >
                  <option value="none">{text.none}</option>
                  <option value="medium">{text.medium}</option>
                  <option value="strong">{text.strong}</option>
                </select>
              </label>
              <NumberField
                label={text.seed}
                min={-1}
                step={1}
                value={form.seed}
                onChange={(value) => onFieldChange("seed", value)}
              />
            </div>
          </div>

          <div className="space-y-4">
            {generatedOutputs[0] ? (
              <GeneratedModel3dCard
                output={generatedOutputs[0]}
                uiText={uiText}
              />
            ) : (
              <div className="flex aspect-square items-center justify-center rounded-md border border-dashed border-border bg-slate-50 text-sm text-slate-500">
                {text.noPreview}
              </div>
            )}
            {creating || activeProgress ? (
              <GenericProgressStatus
                activeProgress={activeProgress}
                creating={creating}
                readyLabel={text.ready}
                stageLabel={text.backendStage}
                title={creating ? text.generationInProgress : text.ready}
                fallbackMessage={text.submitting}
              />
            ) : null}
            {message ? (
              <div className="rounded-md border border-border bg-white p-4 text-sm text-slate-700">
                {message}
              </div>
            ) : null}
            {result?.technical_details ? (
              <p className="text-xs text-slate-500">
                {text.adapterMode}: {result.adapter_mode} /{" "}
                {result.technical_details}
              </p>
            ) : null}
          </div>
        </div>
      </section>

      <section className="surface p-5">
        <h3 className="text-lg font-semibold">{text.currentSessionModels}</h3>
        <p className="mt-1 text-sm text-slate-500">
          {text.currentSessionDescription}
        </p>
        {generatedOutputs.length === 0 ? (
          <p className="mt-4 text-sm text-slate-500">{text.noSessionModels}</p>
        ) : (
          <div className="mt-4 grid gap-4 md:grid-cols-2 xl:grid-cols-3">
            {generatedOutputs.map((output) => (
              <GeneratedModel3dCard
                key={output.artifact.id}
                output={output}
                uiText={uiText}
              />
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

function GenericProgressStatus({
  activeProgress,
  creating,
  fallbackMessage,
  readyLabel,
  stageLabel,
  title,
}: {
  activeProgress: ComfyImageGenerationProgressEvent | null;
  creating: boolean;
  fallbackMessage: string;
  readyLabel: string;
  stageLabel: string;
  title: string;
}) {
  const progress = clampNumber(activeProgress?.progress ?? 1, 0, 100);

  return (
    <div className="mt-4 rounded-md border border-sky-200 bg-sky-50 p-4 text-sm text-sky-950">
      <div className="flex items-start gap-2">
        {creating ? (
          <Loader2
            aria-hidden="true"
            className="mt-0.5 shrink-0 animate-spin"
            size={16}
          />
        ) : (
          <CheckCircle2
            aria-hidden="true"
            className="mt-0.5 shrink-0"
            size={16}
          />
        )}
        <div className="min-w-0 flex-1">
          <p className="font-medium">{title || readyLabel}</p>
          <p className="mt-2 break-words">
            {activeProgress?.message ?? fallbackMessage}
          </p>
          <div className="mt-3 h-2 overflow-hidden rounded-full bg-white">
            <div
              className="h-full rounded-full bg-sky-600 transition-all"
              style={{ width: `${progress}%` }}
            />
          </div>
          <div className="mt-2 flex items-center justify-between gap-3 text-xs text-sky-800">
            <span>
              {stageLabel}: {activeProgress?.stage ?? "preparing"}
            </span>
            <span>{progress}%</span>
          </div>
        </div>
      </div>
    </div>
  );
}

function GeneratedMusicCard({
  output,
  uiText,
}: {
  output: GeneratedMusicOutput;
  uiText: UiText;
}) {
  const text = uiText.music;

  return (
    <article className="rounded-md border border-border bg-white p-3">
      <div className="rounded-md border border-border bg-slate-50 p-3">
        <audio
          aria-label={output.artifact.relative_path}
          className="w-full"
          controls
          src={convertFileSrc(output.absolute_path)}
        />
      </div>
      <p className="mt-3 truncate text-sm font-semibold text-slate-950">
        {output.filename}
      </p>
      <dl className="mt-2 grid grid-cols-2 gap-2 text-xs text-slate-500">
        <div>
          <dt>{text.duration}</dt>
          <dd className="font-medium text-slate-700">
            {output.duration_seconds}s
          </dd>
        </div>
        <div>
          <dt>{text.sampleRate}</dt>
          <dd className="font-medium text-slate-700">{output.sample_rate}Hz</dd>
        </div>
      </dl>
      <p className="mt-2 break-words text-xs text-slate-500">
        {output.artifact.relative_path}
      </p>
      <p className="mt-1 break-all text-xs text-slate-400">
        {output.absolute_path}
      </p>
    </article>
  );
}

function GeneratedModel3dCard({
  output,
  uiText,
}: {
  output: GeneratedModel3dOutput;
  uiText: UiText;
}) {
  const text = uiText.model3d;

  return (
    <article className="rounded-md border border-border bg-white p-3">
      <Model3dPreview
        failureText={text.previewLoadFailed}
        label={output.artifact.relative_path}
        path={output.absolute_path}
      />
      <p className="mt-3 truncate text-sm font-semibold text-slate-950">
        {output.filename}
      </p>
      <p className="mt-1 text-xs text-slate-500">
        {text.triangleCount}: {output.triangle_count}
      </p>
      <p className="mt-1 break-words text-xs text-slate-500">
        {output.artifact.relative_path}
      </p>
      <p className="mt-1 break-all text-xs text-slate-400">
        {output.absolute_path}
      </p>
    </article>
  );
}

function Model3dPreview({
  failureText,
  label,
  path,
}: {
  failureText: string;
  label: string;
  path: string;
}) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const [loadFailed, setLoadFailed] = useState(false);

  useEffect(() => {
    const container = containerRef.current;
    if (!container) {
      return;
    }

    setLoadFailed(false);
    if (typeof window.WebGLRenderingContext === "undefined") {
      setLoadFailed(true);
      return;
    }

    const width = Math.max(container.clientWidth, 280);
    const height = Math.max(container.clientHeight, 280);
    const scene = new THREE.Scene();
    scene.background = new THREE.Color(0xf8fafc);
    const camera = new THREE.PerspectiveCamera(45, width / height, 0.01, 100);
    camera.position.set(2.2, 1.7, 2.6);
    camera.lookAt(0, 0, 0);
    const ambient = new THREE.HemisphereLight(0xffffff, 0x94a3b8, 1.8);
    scene.add(ambient);
    const directional = new THREE.DirectionalLight(0xffffff, 1.8);
    directional.position.set(3, 4, 2);
    scene.add(directional);
    const grid = new THREE.GridHelper(3, 12, 0x94a3b8, 0xcbd5e1);
    grid.position.y = -0.65;
    scene.add(grid);

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({ antialias: true, alpha: false });
    } catch {
      setLoadFailed(true);
      return;
    }
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
    renderer.setSize(width, height);
    renderer.outputColorSpace = THREE.SRGBColorSpace;
    renderer.domElement.setAttribute("aria-label", label);
    renderer.domElement.className = "h-full w-full rounded-md";
    container.replaceChildren(renderer.domElement);
    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.dampingFactor = 0.08;
    controls.enablePan = false;
    controls.target.set(0, 0, 0);
    controls.update();

    let frame = 0;
    let loadedRoot: THREE.Object3D | null = null;
    const modelPivot = new THREE.Group();
    scene.add(modelPivot);
    const loader = new GLTFLoader();
    loader.load(
      convertFileSrc(path),
      (gltf) => {
        loadedRoot = gltf.scene;
        modelPivot.add(loadedRoot);
        if (
          !frameModel3dPreview(camera, controls, directional, grid, modelPivot)
        ) {
          setLoadFailed(true);
        }
      },
      undefined,
      () => {
        setLoadFailed(true);
      },
    );

    const render = () => {
      frame = window.requestAnimationFrame(render);
      if (loadedRoot) {
        modelPivot.rotation.y += 0.006;
      }
      controls.update();
      renderer.render(scene, camera);
    };
    render();

    return () => {
      window.cancelAnimationFrame(frame);
      controls.dispose();
      renderer.dispose();
      container.replaceChildren();
    };
  }, [label, path]);

  if (loadFailed) {
    return (
      <div
        aria-label={label}
        className="flex aspect-square w-full flex-col items-center justify-center gap-2 rounded-md border border-dashed border-border bg-slate-50 p-4 text-center text-sm text-slate-500"
      >
        <XCircle aria-hidden="true" size={20} />
        <span>{failureText}</span>
      </div>
    );
  }

  return (
    <div
      aria-label={label}
      ref={containerRef}
      className="aspect-square w-full overflow-hidden rounded-md border border-border bg-slate-50"
    />
  );
}

function ModelSourceImageDropZone({
  onPathChange,
  onSourceImageFile,
  path,
  previewUrl,
  stagingSourceImage,
  text,
}: {
  onPathChange: (value: string) => void;
  onSourceImageFile: (file: File) => Promise<void>;
  path: string;
  previewUrl: string | null;
  stagingSourceImage: boolean;
  text: UiText["model3d"];
}) {
  const handleFile = (file: File | undefined) => {
    if (file) {
      void onSourceImageFile(file);
    }
  };
  const handleDrop = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    event.stopPropagation();
    handleFile(event.dataTransfer.files[0]);
  };
  const handleChange = (event: ChangeEvent<HTMLInputElement>) => {
    handleFile(event.target.files?.[0]);
    event.target.value = "";
  };

  return (
    <div className="space-y-3">
      <div className="text-sm font-medium text-slate-700">
        {text.sourceImage}
      </div>
      <div
        className="grid gap-4 rounded-md border border-dashed border-border bg-slate-50 p-4 md:grid-cols-[160px_minmax(0,1fr)]"
        role="button"
        tabIndex={0}
        onDragEnter={(event) => event.preventDefault()}
        onDragOver={(event) => {
          event.preventDefault();
          event.dataTransfer.dropEffect = "copy";
        }}
        onDrop={handleDrop}
      >
        <div className="flex aspect-square items-center justify-center overflow-hidden rounded-md border border-border bg-white">
          {previewUrl ? (
            <img
              alt={text.sourceImageThumbnail}
              className="h-full w-full object-contain"
              src={previewUrl}
            />
          ) : (
            <Image aria-hidden="true" className="text-slate-400" size={32} />
          )}
        </div>
        <div className="min-w-0 space-y-3">
          <div>
            <p className="text-sm font-semibold text-slate-950">
              {text.sourceImageDropTitle}
            </p>
            <p className="mt-1 text-sm text-slate-500">
              {text.sourceImageDropBody}
            </p>
          </div>
          <label
            className={`inline-flex h-10 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm ${
              stagingSourceImage
                ? "cursor-wait text-slate-500"
                : "cursor-pointer hover:bg-slate-50"
            }`}
          >
            {stagingSourceImage ? (
              <Loader2 aria-hidden="true" className="animate-spin" size={16} />
            ) : (
              <Image aria-hidden="true" size={16} />
            )}
            {stagingSourceImage
              ? text.sourceImagePreparing
              : text.chooseSourceImage}
            <input
              accept="image/*"
              className="sr-only"
              disabled={stagingSourceImage}
              type="file"
              onChange={handleChange}
            />
          </label>
          {path ? (
            <p className="break-all text-xs text-slate-500">
              {text.sourceImageSelected}: {path}
            </p>
          ) : null}
        </div>
      </div>
      <input
        className="h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
        placeholder="C:\\path\\to\\source-image.png"
        value={path}
        onChange={(event) => onPathChange(event.target.value)}
      />
    </div>
  );
}

function SourceImageDropZone({
  onPathChange,
  onSourceImageFile,
  path,
  previewUrl,
  text,
}: {
  onPathChange: (value: string) => void;
  onSourceImageFile: (file: File) => void;
  path: string;
  previewUrl: string | null;
  text: UiText["video"];
}) {
  const handleFile = (file: File | undefined) => {
    if (file) {
      onSourceImageFile(file);
    }
  };
  const handleDrop = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    event.stopPropagation();
    handleFile(event.dataTransfer.files[0]);
  };
  const handleChange = (event: ChangeEvent<HTMLInputElement>) => {
    handleFile(event.target.files?.[0]);
    event.target.value = "";
  };

  return (
    <div className="space-y-3">
      <div className="text-sm font-medium text-slate-700">
        {text.sourceImage}
      </div>
      <div
        className="grid gap-4 rounded-md border border-dashed border-border bg-slate-50 p-4 md:grid-cols-[160px_minmax(0,1fr)]"
        role="button"
        tabIndex={0}
        onDragEnter={(event) => event.preventDefault()}
        onDragOver={(event) => {
          event.preventDefault();
          event.dataTransfer.dropEffect = "copy";
        }}
        onDrop={handleDrop}
      >
        <div className="flex aspect-square items-center justify-center overflow-hidden rounded-md border border-border bg-white">
          {previewUrl ? (
            <img
              alt={text.sourceImageThumbnail}
              className="h-full w-full object-contain"
              src={previewUrl}
            />
          ) : (
            <Image aria-hidden="true" className="text-slate-400" size={32} />
          )}
        </div>
        <div className="min-w-0 space-y-3">
          <div>
            <p className="text-sm font-semibold text-slate-950">
              {text.sourceImageDropTitle}
            </p>
            <p className="mt-1 text-sm text-slate-500">
              {text.sourceImageDropBody}
            </p>
          </div>
          <label className="inline-flex h-10 cursor-pointer items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50">
            <Image aria-hidden="true" size={16} />
            {text.chooseSourceImage}
            <input
              accept="image/*"
              className="sr-only"
              type="file"
              onChange={handleChange}
            />
          </label>
          {path ? (
            <p className="break-all text-xs text-slate-500">
              {text.sourceImageSelected}: {path}
            </p>
          ) : null}
        </div>
      </div>
      <input
        className="h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
        placeholder="C:\\path\\to\\source-image.png"
        value={path}
        onChange={(event) => onPathChange(event.target.value)}
      />
    </div>
  );
}

function SourceAudioDropZone({
  onPathChange,
  onSourceAudioFile,
  path,
  previewUrl,
  text,
}: {
  onPathChange: (value: string) => void;
  onSourceAudioFile: (file: File) => void;
  path: string;
  previewUrl: string | null;
  text: UiText["video"];
}) {
  const handleFile = (file: File | undefined) => {
    if (file) {
      onSourceAudioFile(file);
    }
  };
  const handleDrop = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault();
    event.stopPropagation();
    handleFile(event.dataTransfer.files[0]);
  };
  const handleChange = (event: ChangeEvent<HTMLInputElement>) => {
    handleFile(event.target.files?.[0]);
    event.target.value = "";
  };

  return (
    <div className="space-y-3">
      <div className="text-sm font-medium text-slate-700">
        {text.sourceAudio}
      </div>
      <div
        className="rounded-md border border-dashed border-border bg-slate-50 p-4"
        role="button"
        tabIndex={0}
        onDragEnter={(event) => event.preventDefault()}
        onDragOver={(event) => {
          event.preventDefault();
          event.dataTransfer.dropEffect = "copy";
        }}
        onDrop={handleDrop}
      >
        <div className="flex items-start gap-3">
          <div className="flex h-12 w-12 shrink-0 items-center justify-center rounded-md border border-border bg-white">
            <Music aria-hidden="true" className="text-slate-400" size={24} />
          </div>
          <div className="min-w-0 flex-1 space-y-3">
            <div>
              <p className="text-sm font-semibold text-slate-950">
                {text.sourceAudioDropTitle}
              </p>
              <p className="mt-1 text-sm text-slate-500">
                {text.sourceAudioDropBody}
              </p>
            </div>
            <label className="inline-flex h-10 cursor-pointer items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50">
              <Music aria-hidden="true" size={16} />
              {text.chooseSourceAudio}
              <input
                accept="audio/*,.wav,.mp3,.flac,.m4a,.ogg,.aac"
                className="sr-only"
                type="file"
                onChange={handleChange}
              />
            </label>
            {path ? (
              <p className="break-all text-xs text-slate-500">
                {text.sourceAudioSelected}: {path}
              </p>
            ) : null}
          </div>
        </div>
      </div>
      <input
        className="h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
        placeholder="C:\\path\\to\\source-audio.wav"
        value={path}
        onChange={(event) => onPathChange(event.target.value)}
      />
      {path && previewUrl ? (
        <div className="space-y-2">
          <p className="text-xs font-medium text-slate-600">
            {text.sourceAudioPreview}
          </p>
          <audio
            aria-label={text.sourceAudioPreview}
            className="w-full"
            controls
            preload="metadata"
            src={previewUrl}
          />
        </div>
      ) : null}
    </div>
  );
}

function VideoSelect({
  label,
  options,
  value,
  onChange,
}: {
  label: string;
  options: Array<[string, string]>;
  value: string;
  onChange: (value: string) => void;
}) {
  return (
    <label className="block text-sm font-medium text-slate-700">
      {label}
      <select
        className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
        value={value}
        onChange={(event) => onChange(event.target.value)}
      >
        {options.map(([optionValue, optionLabel]) => (
          <option key={optionValue} value={optionValue}>
            {optionLabel}
          </option>
        ))}
      </select>
    </label>
  );
}

function VideoModelSelect({
  label,
  options,
  placeholder,
  value,
  onChange,
}: {
  label: string;
  options: string[] | undefined;
  placeholder: string;
  value: string;
  onChange: (value: string) => void;
}) {
  const values = optionList(options, value);

  return (
    <label className="block text-sm font-medium text-slate-700">
      {label}
      <select
        className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm"
        value={value}
        onChange={(event) => onChange(event.target.value)}
      >
        {values.length === 0 ? <option value="">{placeholder}</option> : null}
        {values.length > 0 ? <option value="">{placeholder}</option> : null}
        {values.map((option) => (
          <option key={option} value={option}>
            {option}
          </option>
        ))}
      </select>
    </label>
  );
}

function VideoOptionsStatus({
  options,
  uiText,
}: {
  options: ComfyVideoGenerationOptions | null;
  uiText: UiText;
}) {
  const text = uiText.video;
  const tone =
    options == null
      ? "border-amber-200 bg-amber-50 text-amber-900"
      : options.ok
        ? "border-emerald-200 bg-emerald-50 text-emerald-950"
        : "border-rose-200 bg-rose-50 text-rose-950";
  const title =
    options == null
      ? text.pendingStatus
      : options.ok
        ? text.optionsLoaded
        : options.title;

  return (
    <div className={`rounded-md border p-4 text-sm ${tone}`}>
      <div className="flex items-start gap-2">
        <Info aria-hidden="true" className="mt-0.5 shrink-0" size={16} />
        <div className="min-w-0">
          <p className="font-medium">{title}</p>
          <p className="mt-2">
            {options == null ? text.pendingStatus : options.message}
          </p>
          {options ? (
            <dl className="mt-4 space-y-2 text-xs">
              <div>
                <dt className="font-medium">{text.modelCandidates}</dt>
                <dd className="mt-1 break-words text-slate-700">
                  {[...options.checkpoints, ...options.text_encoders].length > 0
                    ? [...options.checkpoints, ...options.text_encoders].join(
                        ", ",
                      )
                    : text.noneFound}
                </dd>
              </div>
              <div>
                <dt className="font-medium">{text.detectedNodes}</dt>
                <dd className="mt-1 break-words text-slate-700">
                  {options.detected_nodes.length > 0
                    ? options.detected_nodes.join(", ")
                    : text.noneFound}
                </dd>
              </div>
              {options.missing_nodes.length > 0 ? (
                <div>
                  <dt className="font-medium">{text.missingNodes}</dt>
                  <dd className="mt-1 break-words text-slate-700">
                    {options.missing_nodes.join(", ")}
                  </dd>
                </div>
              ) : null}
            </dl>
          ) : null}
        </div>
      </div>
    </div>
  );
}

function ProjectsView(props: ProjectsViewProps) {
  const text = props.uiText;
  const [renamingProjectId, setRenamingProjectId] = useState<string | null>(
    null,
  );
  const [renameValue, setRenameValue] = useState("");
  const [savingRename, setSavingRename] = useState(false);

  const beginRename = (project: CatalogProject) => {
    setRenamingProjectId(project.id);
    setRenameValue(project.name);
  };

  const cancelRename = () => {
    setRenamingProjectId(null);
    setRenameValue("");
  };

  const saveRename = async () => {
    if (!renamingProjectId || renameValue.trim() === "") {
      return;
    }

    setSavingRename(true);
    try {
      await props.onRenameProject(renamingProjectId, renameValue.trim());
      cancelRename();
    } finally {
      setSavingRename(false);
    }
  };

  return (
    <div className="space-y-6">
      <section className="surface p-5">
        <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
          <div>
            <h3 className="text-lg font-semibold">{text.title}</h3>
            <p className="mt-1 text-sm text-slate-500">{text.description}</p>
          </div>
          <div className="flex flex-wrap gap-2">
            <button
              className="inline-flex h-10 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-60"
              disabled={props.importingProject}
              title={text.importProject}
              type="button"
              onClick={props.onImportProject}
            >
              {props.importingProject ? (
                <Loader2
                  aria-hidden="true"
                  className="animate-spin"
                  size={16}
                />
              ) : (
                <FileInput aria-hidden="true" size={16} />
              )}
              {props.importingProject
                ? text.importingProject
                : text.importProject}
            </button>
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
              {props.loadingProjects ? text.refreshing : text.refresh}
            </button>
          </div>
        </div>

        <div className="grid gap-3 md:grid-cols-[minmax(0,1fr)_auto]">
          <label className="block text-sm font-medium text-slate-700">
            {text.projectName}
            <input
              className="mt-2 h-10 w-full rounded-md border border-border bg-white px-3 text-sm text-slate-900 placeholder:text-slate-400"
              placeholder={text.placeholder}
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
            {props.creatingProject ? text.creating : text.create}
          </button>
        </div>

        {props.projectMessage ? (
          <p className="mt-4 text-sm text-slate-700">{props.projectMessage}</p>
        ) : null}
        {props.recoveredJobCount > 0 ? (
          <p className="mt-3 rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-900">
            {text.recoveredJobs.replace(
              "{count}",
              String(props.recoveredJobCount),
            )}
          </p>
        ) : null}
      </section>

      <section className="surface overflow-hidden">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-border px-5 py-4">
          <h3 className="text-lg font-semibold">{text.catalog}</h3>
          <label className="inline-flex cursor-pointer items-center gap-2 text-sm text-slate-600">
            <input
              checked={props.showArchived}
              className="h-4 w-4 accent-slate-900"
              type="checkbox"
              onChange={(event) =>
                props.onShowArchivedChange(event.target.checked)
              }
            />
            {text.showArchived}
          </label>
        </div>
        {props.projects.length === 0 ? (
          <div className="p-5 text-sm text-slate-500">{text.empty}</div>
        ) : (
          <div className="divide-y divide-border">
            {props.projects.map((project) => {
              const isArchived = project.archived_at !== null;
              const isActive =
                !isArchived && props.activeProjectId === project.id;
              const isBusy = props.busyProjectId === project.id;
              const isRenaming = renamingProjectId === project.id;

              return (
                <div key={project.id} className="px-5 py-4">
                  <div className="flex flex-wrap items-start justify-between gap-4">
                    <div className="min-w-0 flex-1">
                      <div className="flex flex-wrap items-center gap-2">
                        {isRenaming ? (
                          <div className="flex min-w-[18rem] flex-1 items-center gap-2">
                            <input
                              autoFocus
                              className="h-10 min-w-0 flex-1 rounded-md border border-border px-3 text-sm"
                              value={renameValue}
                              onChange={(event) =>
                                setRenameValue(event.target.value)
                              }
                              onKeyDown={(event) => {
                                if (event.key === "Enter") {
                                  void saveRename();
                                } else if (event.key === "Escape") {
                                  cancelRename();
                                }
                              }}
                            />
                            <button
                              aria-label={text.saveRename}
                              className="inline-flex h-10 w-10 shrink-0 items-center justify-center rounded-md bg-slate-900 text-white hover:bg-slate-800 disabled:opacity-60"
                              disabled={
                                savingRename || renameValue.trim() === ""
                              }
                              title={text.saveRename}
                              type="button"
                              onClick={() => void saveRename()}
                            >
                              {savingRename ? (
                                <Loader2
                                  aria-hidden="true"
                                  className="animate-spin"
                                  size={16}
                                />
                              ) : (
                                <Check aria-hidden="true" size={16} />
                              )}
                            </button>
                            <button
                              aria-label={text.cancelRename}
                              className="inline-flex h-10 w-10 shrink-0 items-center justify-center rounded-md border border-border bg-white hover:bg-slate-50"
                              title={text.cancelRename}
                              type="button"
                              onClick={cancelRename}
                            >
                              <X aria-hidden="true" size={16} />
                            </button>
                          </div>
                        ) : (
                          <p className="font-medium text-slate-900">
                            {project.name}
                          </p>
                        )}
                        {isActive ? (
                          <span className="rounded bg-emerald-100 px-2 py-1 text-xs font-medium text-emerald-800">
                            {text.active}
                          </span>
                        ) : null}
                        {isArchived ? (
                          <span className="rounded bg-slate-200 px-2 py-1 text-xs font-medium text-slate-700">
                            {text.archivedLabel}
                          </span>
                        ) : null}
                      </div>
                      <p className="mt-1 text-xs text-slate-500">
                        {project.id} / {text.updated}{" "}
                        {formatProjectDate(project.updated_at, props.locale)}
                      </p>
                      <p className="mt-2 truncate text-xs text-slate-500">
                        {project.directory_path}
                      </p>
                    </div>

                    {!isRenaming ? (
                      <div className="flex max-w-3xl flex-wrap justify-end gap-2">
                        <button
                          className="inline-flex h-9 items-center gap-2 rounded-md bg-slate-900 px-3 text-sm text-white hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-50"
                          disabled={isArchived || isBusy}
                          title={text.open}
                          type="button"
                          onClick={() => props.onOpenProject(project.id)}
                        >
                          <FolderOpen aria-hidden="true" size={16} />
                          {text.open}
                        </button>
                        <button
                          className="inline-flex h-9 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-50"
                          disabled={isArchived || isBusy}
                          title={text.importAssets}
                          type="button"
                          onClick={() => void props.onImportAssets(project)}
                        >
                          <Upload aria-hidden="true" size={16} />
                          {text.importAssets}
                        </button>
                        <button
                          className="inline-flex h-9 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-50"
                          disabled={isBusy}
                          title={text.rename}
                          type="button"
                          onClick={() => beginRename(project)}
                        >
                          <Pencil aria-hidden="true" size={16} />
                          {text.rename}
                        </button>
                        <button
                          className="inline-flex h-9 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-50"
                          disabled={isArchived || isBusy}
                          title={text.duplicate}
                          type="button"
                          onClick={() => void props.onDuplicateProject(project)}
                        >
                          <Copy aria-hidden="true" size={16} />
                          {text.duplicate}
                        </button>
                        <button
                          className="inline-flex h-9 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-50"
                          disabled={isBusy}
                          title={text.exportProject}
                          type="button"
                          onClick={() => void props.onExportProject(project)}
                        >
                          <Download aria-hidden="true" size={16} />
                          {text.exportProject}
                        </button>
                        <button
                          className="inline-flex h-9 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-50"
                          disabled={isBusy}
                          title={isArchived ? text.restore : text.archive}
                          type="button"
                          onClick={() =>
                            void props.onSetArchived(project, !isArchived)
                          }
                        >
                          {isArchived ? (
                            <ArchiveRestore aria-hidden="true" size={16} />
                          ) : (
                            <Archive aria-hidden="true" size={16} />
                          )}
                          {isArchived ? text.restore : text.archive}
                        </button>
                      </div>
                    ) : null}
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

interface QueueViewProps {
  projects: ProjectSummary[];
  jobs: GenerationJob[];
  catalogJobs: CatalogJob[];
  recoveredJobCount: number;
  uiText: UiText["queue"];
  onCreateMockJob: (projectId?: string) => void;
  onCancelJob: (jobId: string) => void;
}

function QueueView(props: QueueViewProps) {
  const text = props.uiText;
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
      {props.recoveredJobCount > 0 ? (
        <section className="rounded-md border border-amber-200 bg-amber-50 px-4 py-3 text-sm text-amber-900">
          {text.recoveredJobs.replace(
            "{count}",
            String(props.recoveredJobCount),
          )}
        </section>
      ) : null}
      <section className="grid gap-4 md:grid-cols-4">
        <Metric label={text.statuses.queued} value={`${queuedCount}`} />
        <Metric label={text.statuses.running} value={`${runningCount}`} />
        <Metric label={text.statuses.completed} value={`${completedCount}`} />
        <div className="surface flex items-center justify-between gap-3 p-5">
          <div>
            <p className="text-sm text-slate-500">{text.mockAdapter}</p>
            <p className="mt-2 text-xl font-semibold">{text.ready}</p>
          </div>
          <button
            className="inline-flex h-10 items-center gap-2 rounded-md bg-slate-900 px-3 text-sm text-white hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-60"
            disabled={props.projects.length === 0}
            type="button"
            onClick={() => props.onCreateMockJob()}
          >
            <Plus aria-hidden="true" size={16} />
            {text.add}
          </button>
        </div>
      </section>

      <section className="surface overflow-hidden">
        <div className="border-b border-border px-5 py-4">
          <h3 className="text-lg font-semibold">{text.title}</h3>
          <p className="mt-1 text-sm text-slate-500">{text.description}</p>
        </div>

        {props.jobs.length === 0 && props.catalogJobs.length === 0 ? (
          <div className="p-5 text-sm text-slate-500">{text.empty}</div>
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
                      <JobStatusBadge
                        labels={text.statuses}
                        status={job.status}
                      />
                    </div>
                    <p className="mt-1 text-sm text-slate-600">
                      {project?.manifest.name ?? job.project_id} /{" "}
                      {job.plugin_id} /{" "}
                      {queueCapabilityLabel(job.capability, text.capabilities)}
                    </p>
                    <p className="mt-2 truncate text-xs text-slate-500">
                      {job.accepted_prompt}
                    </p>
                  </div>

                  <div className="min-w-0">
                    <div className="mb-2 flex justify-between text-xs text-slate-500">
                      <span>{jobStatusLabel(job.status, text.statuses)}</span>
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
                        {text.cancel}
                      </button>
                    ) : (
                      <span className="text-xs text-slate-400">
                        {text.noAction}
                      </span>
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
                      <CatalogJobStatusBadge
                        labels={text.statuses}
                        status={job.status}
                      />
                    </div>
                    <p className="mt-1 text-sm text-slate-600">
                      {project?.manifest.name ?? job.project_id} /{" "}
                      {job.plugin_id} /{" "}
                      {queueCapabilityLabel(job.capability, text.capabilities)}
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
                      <span>{jobStatusLabel(job.status, text.statuses)}</span>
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
                    <span className="text-xs text-slate-400">
                      {text.catalog}
                    </span>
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
  const text = props.uiText;

  return (
    <div
      className="grid gap-6 2xl:grid-cols-[minmax(0,1fr)_420px]"
      data-testid="settings-layout"
    >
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
              description={text.settings.activeInMvp}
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
                {text.settings.comfyDescription}
              </p>
            </div>
            <div
              className="flex flex-wrap justify-end gap-2"
              data-testid="comfyui-actions"
            >
              <button
                className="inline-flex h-10 shrink-0 items-center gap-2 whitespace-nowrap rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50"
                type="button"
                onClick={props.onSave}
              >
                <Save aria-hidden="true" size={16} />
                {text.settings.save}
              </button>
              <button
                className="inline-flex h-10 shrink-0 items-center gap-2 whitespace-nowrap rounded-md bg-slate-900 px-3 text-sm text-white hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-60"
                disabled={props.startingAceStep || props.stoppingAceStep}
                type="button"
                onClick={props.onAceStepStart}
              >
                {props.startingAceStep ? (
                  <Loader2
                    aria-hidden="true"
                    className="animate-spin"
                    size={16}
                  />
                ) : (
                  <PlayCircle aria-hidden="true" size={16} />
                )}
                {props.startingAceStep
                  ? text.settings.startingAceStep
                  : text.settings.startAceStep}
              </button>
              <button
                className="inline-flex h-10 shrink-0 items-center gap-2 whitespace-nowrap rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-60"
                disabled={
                  props.stoppingAceStep ||
                  props.startingAceStep ||
                  !props.aceStepProcessStatus?.managed
                }
                type="button"
                onClick={props.onAceStepStop}
              >
                {props.stoppingAceStep ? (
                  <Loader2
                    aria-hidden="true"
                    className="animate-spin"
                    size={16}
                  />
                ) : (
                  <XCircle aria-hidden="true" size={16} />
                )}
                {props.stoppingAceStep
                  ? text.settings.stoppingAceStep
                  : text.settings.stopAceStep}
              </button>
              <button
                className="inline-flex h-10 shrink-0 items-center gap-2 whitespace-nowrap rounded-md bg-slate-900 px-3 text-sm text-white hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-60"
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
                className="inline-flex h-10 shrink-0 items-center gap-2 whitespace-nowrap rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-60"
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
                {text.settings.runtimeInspect}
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
            <TextField
              label={text.settings.diffusionModelsPath}
              placeholder="D:\\AI\\Data\\Models\\DiffusionModels"
              value={props.config.comfy_ui.diffusion_models_path}
              onChange={(value) =>
                props.onComfyFieldChange("diffusion_models_path", value)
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

          <ConnectionStatus
            endpoint="/system_stats"
            result={props.connectionResult}
            uiText={text}
          />
          <RuntimeInspectionStatus result={props.runtimeInspection} />
        </section>

        <section className="surface p-5">
          <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
            <div>
              <div className="flex items-center gap-2">
                <Music aria-hidden="true" size={20} />
                <h3 className="text-lg font-semibold">
                  {text.settings.aceStepSettings}
                </h3>
              </div>
              <p className="mt-1 text-sm text-slate-500">
                {text.settings.aceStepDescription}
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
                disabled={props.testingAceStepConnection}
                type="button"
                onClick={props.onAceStepConnectionTest}
              >
                {props.testingAceStepConnection ? (
                  <Loader2
                    aria-hidden="true"
                    className="animate-spin"
                    size={16}
                  />
                ) : (
                  <TestTube2 aria-hidden="true" size={16} />
                )}
                {text.settings.testAceStepConnection}
              </button>
            </div>
          </div>

          <div className="grid gap-4 lg:grid-cols-2">
            <TextField
              label={text.settings.aceStepRootPath}
              placeholder="C:\\AI\\ACE-Step-1.5"
              value={props.config.ace_step.root_path}
              onChange={(value) =>
                props.onAceStepFieldChange("root_path", value)
              }
            />
            <TextField
              label={text.settings.aceStepServerUrl}
              placeholder="http://127.0.0.1:8001"
              value={props.config.ace_step.server_url}
              onChange={(value) =>
                props.onAceStepFieldChange("server_url", value)
              }
            />
          </div>

          <AceStepProcessStatusPanel
            status={props.aceStepProcessStatus}
            uiText={text}
          />

          <ConnectionStatus
            endpoint="/health"
            result={props.aceStepConnectionResult}
            uiText={text}
          />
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
          uiText={text}
        />
      </div>

      <PluginPanel
        registry={props.pluginRegistry}
        runtimeInspection={props.runtimeInspection}
        uiText={text}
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
  endpoint,
  result,
  uiText,
}: {
  endpoint: string;
  result: ComfyConnectionResult | AceStepConnectionResult | null;
  uiText: UiText;
}) {
  if (result === null) {
    return (
      <div className="mt-5 rounded-md border border-border bg-slate-50 p-4 text-sm text-slate-600">
        <p className="font-medium text-slate-900">
          {uiText.settings.status}: {uiText.settings.notTested}
        </p>
        <p className="mt-1">
          {uiText.settings.connectionTestHint.replace("{endpoint}", endpoint)}
        </p>
      </div>
    );
  }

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
          {uiText.settings.errorDetails}: {result.technical_details}
        </p>
      ) : null}
    </div>
  );
}

function AceStepProcessStatusPanel({
  status,
  uiText,
}: {
  status: AceStepProcessStatus | null;
  uiText: UiText;
}) {
  const isReady = status?.state === "ready";
  const isStarting = status?.state === "starting";
  const tone = isReady
    ? "border-emerald-200 bg-emerald-50"
    : isStarting
      ? "border-sky-200 bg-sky-50"
      : "border-border bg-slate-50";

  return (
    <div className={`mt-5 rounded-md border p-4 text-sm ${tone}`}>
      <div className="flex items-center gap-2">
        {isStarting ? (
          <Loader2
            aria-hidden="true"
            className="animate-spin text-sky-700"
            size={16}
          />
        ) : (
          <span
            className={`status-dot ${isReady ? "bg-success" : "bg-slate-400"}`}
          />
        )}
        <p className="font-medium text-slate-900">
          {uiText.settings.aceStepProcessStatus}:{" "}
          {status?.title ?? uiText.settings.aceStepNotConfigured}
        </p>
      </div>
      <p className="mt-2 text-slate-700">
        {status?.message ?? uiText.settings.aceStepProcessHint}
      </p>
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
  uiText,
}: {
  registry: ReturnType<typeof loadPluginRegistry>;
  runtimeInspection: ComfyRuntimeInspectionResult | null;
  uiText: UiText;
}) {
  const text = uiText;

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

function SessionOutputsView({
  outputs,
  uiText,
}: {
  outputs: GeneratedImageOutput[];
  uiText: UiText;
}) {
  const text = uiText.image;
  return (
    <div className="space-y-6">
      <section className="surface p-5">
        <div className="mb-4">
          <h3 className="text-lg font-semibold">{text.currentSessionImages}</h3>
          <p className="mt-1 text-sm text-slate-500">
            {text.currentSessionDescription}
          </p>
        </div>
        {outputs.length === 0 ? (
          <p className="text-sm text-slate-500">{text.noSessionImages}</p>
        ) : (
          <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
            {outputs.map((output) => (
              <GeneratedOutputPreview
                key={output.artifact.id}
                output={output}
                uiText={uiText}
              />
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

function GalleryView({
  deletingOutputIds,
  outputs,
  loading,
  message,
  uiText,
  onDelete,
  onRefresh,
}: {
  deletingOutputIds: string[];
  outputs: GalleryOutputRecord[];
  loading: boolean;
  message: string | null;
  uiText: UiText;
  onDelete: (output: GalleryOutputRecord) => Promise<void>;
  onRefresh: () => Promise<void>;
}) {
  const text = uiText.gallery;

  return (
    <div className="space-y-6">
      <section className="surface p-5">
        <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
          <div>
            <h3 className="text-lg font-semibold">{text.title}</h3>
            <p className="mt-1 text-sm text-slate-500">{text.description}</p>
          </div>
          <button
            className="inline-flex h-10 items-center gap-2 rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:cursor-not-allowed disabled:opacity-60"
            disabled={loading}
            type="button"
            onClick={onRefresh}
          >
            <RefreshCw
              aria-hidden="true"
              className={loading ? "animate-spin" : undefined}
              size={16}
            />
            {loading ? text.refreshing : text.refresh}
          </button>
        </div>
        {message ? (
          <p className="mb-4 text-sm text-slate-600">{message}</p>
        ) : null}
        {outputs.length === 0 ? (
          <p className="text-sm text-slate-500">{text.empty}</p>
        ) : (
          <div className="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
            {outputs.map((output) => (
              <GalleryOutputPreview
                key={output.artifact.id}
                deleting={deletingOutputIds.includes(output.artifact.id)}
                output={output}
                uiText={uiText}
                onDelete={() => onDelete(output)}
              />
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

function GalleryOutputPreview({
  deleting,
  output,
  uiText,
  onDelete,
}: {
  deleting: boolean;
  output: GalleryOutputRecord;
  uiText: UiText;
  onDelete: () => Promise<void>;
}) {
  const mediaPath = output.file_exists ? (output.absolute_path ?? null) : null;
  const supportedMedia = ["image", "video", "music", "3d"].includes(
    output.artifact.kind,
  );

  return (
    <div className="rounded-md border border-border bg-white p-3">
      {mediaPath && output.artifact.kind === "image" ? (
        <OutputImagePreview
          alt={output.artifact.relative_path}
          path={mediaPath}
        />
      ) : mediaPath && output.artifact.kind === "video" ? (
        <VideoPreview
          failureText={uiText.video.previewLoadFailed}
          label={output.artifact.relative_path}
          path={mediaPath}
        />
      ) : mediaPath && output.artifact.kind === "music" ? (
        <GalleryAudioPreview
          failureText={uiText.gallery.fileNotAvailable}
          label={output.artifact.relative_path}
          path={mediaPath}
        />
      ) : mediaPath && output.artifact.kind === "3d" ? (
        <Model3dPreview
          failureText={uiText.model3d.previewLoadFailed}
          label={output.artifact.relative_path}
          path={mediaPath}
        />
      ) : (
        <div className="flex aspect-video w-full items-center justify-center rounded-md border border-dashed border-border bg-slate-50 p-4 text-center text-sm text-slate-500">
          {output.file_exists
            ? uiText.gallery.unsupportedPreview
            : uiText.gallery.fileNotAvailable}
        </div>
      )}
      <p className="mt-3 truncate text-sm font-medium text-slate-900">
        {output.filename}
      </p>
      <p className="mt-1 truncate text-xs text-slate-500">
        {output.artifact.project_name} / {output.artifact.plugin_id}
      </p>
      <p className="mt-1 break-words text-xs text-slate-500">
        {output.artifact.relative_path}
      </p>
      {output.absolute_path ? (
        <p className="mt-1 break-words text-xs text-slate-400">
          {output.absolute_path}
        </p>
      ) : null}
      {output.artifact.sha256 ? (
        <p className="mt-1 truncate text-xs text-slate-400">
          SHA-256: {output.artifact.sha256}
        </p>
      ) : null}
      {supportedMedia ? (
        <GalleryOutputActions
          deleting={deleting}
          filename={output.filename}
          path={mediaPath}
          uiText={uiText}
          onDelete={onDelete}
        />
      ) : null}
    </div>
  );
}

function GalleryAudioPreview({
  failureText,
  label,
  path,
}: {
  failureText: string;
  label: string;
  path: string;
}) {
  const [loadFailed, setLoadFailed] = useState(false);

  if (loadFailed) {
    return (
      <div className="flex aspect-video w-full items-center justify-center rounded-md border border-dashed border-border bg-slate-50 p-4 text-center text-sm text-slate-500">
        {failureText}
      </div>
    );
  }

  return (
    <div className="flex aspect-video w-full items-center rounded-md border border-border bg-slate-50 p-4">
      <audio
        aria-label={label}
        className="w-full"
        controls
        preload="metadata"
        src={convertFileSrc(path)}
        onError={() => setLoadFailed(true)}
      />
    </div>
  );
}

function GalleryOutputActions({
  deleting,
  filename,
  path,
  uiText,
  onDelete,
}: {
  deleting: boolean;
  filename: string;
  path: string | null;
  uiText: UiText;
  onDelete: () => Promise<void>;
}) {
  const [confirmingDelete, setConfirmingDelete] = useState(false);
  const [downloading, setDownloading] = useState(false);
  const [downloadMessage, setDownloadMessage] = useState<string | null>(null);
  const text = uiText.gallery;

  const handleDownload = async () => {
    if (!path) {
      return;
    }
    setDownloading(true);
    setDownloadMessage(null);
    try {
      const result = await downloadProjectOutput({ source_path: path });
      setDownloadMessage(
        `${text.downloadComplete}: ${result.destination_path}`,
      );
    } catch (error) {
      setDownloadMessage(`${text.downloadFailed}: ${safeMessage(error)}`);
    } finally {
      setDownloading(false);
    }
  };

  const handleDelete = async () => {
    await onDelete();
    setConfirmingDelete(false);
  };

  return (
    <div className="mt-3 space-y-2 border-t border-border pt-3">
      {confirmingDelete ? (
        <div className="space-y-2" role="alert">
          <p className="text-sm font-medium text-slate-900">
            {text.deleteConfirm}
          </p>
          <p className="text-xs text-slate-600">{text.deleteConfirmBody}</p>
          <div className="grid grid-cols-2 gap-2">
            <button
              className="inline-flex h-10 items-center justify-center rounded-md border border-border bg-white px-3 text-sm hover:bg-slate-50 disabled:opacity-60"
              disabled={deleting}
              type="button"
              onClick={() => setConfirmingDelete(false)}
            >
              {text.cancelDelete}
            </button>
            <button
              aria-label={`${text.confirmDelete}: ${filename}`}
              className="inline-flex h-10 items-center justify-center gap-2 rounded-md bg-rose-700 px-3 text-sm font-medium text-white hover:bg-rose-800 disabled:opacity-60"
              disabled={deleting}
              type="button"
              onClick={() => void handleDelete()}
            >
              {deleting ? (
                <Loader2
                  aria-hidden="true"
                  className="animate-spin"
                  size={16}
                />
              ) : (
                <Trash2 aria-hidden="true" size={16} />
              )}
              {deleting ? text.deleting : text.confirmDelete}
            </button>
          </div>
        </div>
      ) : (
        <div className={path ? "grid grid-cols-2 gap-2" : undefined}>
          {path ? (
            <button
              aria-label={`${text.download}: ${filename}`}
              className="inline-flex h-10 items-center justify-center gap-2 rounded-md bg-slate-900 px-3 text-sm font-medium text-white hover:bg-slate-800 disabled:opacity-60"
              disabled={downloading || deleting}
              type="button"
              onClick={() => void handleDownload()}
            >
              {downloading ? (
                <Loader2
                  aria-hidden="true"
                  className="animate-spin"
                  size={16}
                />
              ) : (
                <Download aria-hidden="true" size={16} />
              )}
              {downloading ? text.downloading : text.download}
            </button>
          ) : null}
          <button
            aria-label={`${text.delete}: ${filename}`}
            className="inline-flex h-10 w-full items-center justify-center gap-2 rounded-md border border-rose-300 bg-white px-3 text-sm font-medium text-rose-700 hover:bg-rose-50 disabled:opacity-60"
            disabled={deleting}
            type="button"
            onClick={() => setConfirmingDelete(true)}
          >
            <Trash2 aria-hidden="true" size={16} />
            {text.delete}
          </button>
        </div>
      )}
      {downloadMessage ? (
        <p className="break-all text-xs text-slate-600" role="status">
          {downloadMessage}
        </p>
      ) : null}
    </div>
  );
}

function ImageDownloadButton({
  filename,
  path,
  uiText,
}: {
  filename: string;
  path: string;
  uiText: UiText;
}) {
  const [downloading, setDownloading] = useState(false);
  const [downloadMessage, setDownloadMessage] = useState<string | null>(null);
  const text = uiText.image;

  const handleDownload = async () => {
    setDownloading(true);
    setDownloadMessage(null);
    try {
      const result = await downloadProjectOutput({ source_path: path });
      setDownloadMessage(
        `${text.downloadComplete}: ${result.destination_path}`,
      );
    } catch (error) {
      setDownloadMessage(`${text.downloadFailed}: ${safeMessage(error)}`);
    } finally {
      setDownloading(false);
    }
  };

  return (
    <div className="mt-3 space-y-2 border-t border-border pt-3">
      <button
        aria-label={`${text.download}: ${filename}`}
        className="inline-flex h-10 w-full items-center justify-center gap-2 rounded-md bg-slate-900 px-3 text-sm font-medium text-white hover:bg-slate-800 disabled:cursor-not-allowed disabled:opacity-60"
        disabled={downloading}
        type="button"
        onClick={handleDownload}
      >
        {downloading ? (
          <Loader2 aria-hidden="true" className="animate-spin" size={16} />
        ) : (
          <Download aria-hidden="true" size={16} />
        )}
        {downloading ? text.downloading : text.download}
      </button>
      {downloadMessage ? (
        <p className="break-all text-xs text-slate-600" role="status">
          {downloadMessage}
        </p>
      ) : null}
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
  uiText,
  onPromptInputChange,
  onModeChange,
  onProfileChange,
  onMockEnhance,
}: {
  promptInput: string;
  promptMode: PromptEnhancerMode;
  profileId: PromptProfileId;
  enhancementResult: PromptEnhancementResult | null;
  uiText: UiText;
  onPromptInputChange: (value: string) => void;
  onModeChange: (mode: PromptEnhancerMode) => void;
  onProfileChange: (profileId: PromptProfileId) => void;
  onMockEnhance: () => Promise<void>;
}) {
  const text = uiText;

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

function JobStatusBadge({
  labels,
  status,
}: {
  labels: UiText["queue"]["statuses"];
  status: GenerationJobState;
}) {
  return <StatusPill labels={labels} status={status} />;
}

function CatalogJobStatusBadge({
  labels,
  status,
}: {
  labels: UiText["queue"]["statuses"];
  status: string;
}) {
  return <StatusPill labels={labels} status={status} />;
}

function StatusPill({
  labels,
  status,
}: {
  labels: UiText["queue"]["statuses"];
  status: string;
}) {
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
      {jobStatusLabel(status, labels)}
    </span>
  );
}

function canCancel(status: GenerationJobState): boolean {
  return status === "queued" || status === "running";
}

function jobStatusLabel(
  status: string,
  labels: UiText["queue"]["statuses"],
): string {
  const localizedLabels: Record<string, string> = {
    draft: labels.draft,
    validating: labels.validating,
    enhancing_prompt: labels.enhancingPrompt,
    queued: labels.queued,
    starting_engine: labels.startingEngine,
    running: labels.running,
    finalizing: labels.finalizing,
    completed: labels.completed,
    cancel_requested: labels.cancelRequested,
    cancelled: labels.cancelled,
    failed: labels.failed,
    interrupted: labels.interrupted,
  };

  return localizedLabels[status] ?? formatMachineLabel(status);
}

function queueCapabilityLabel(
  capability: string,
  labels: UiText["queue"]["capabilities"],
): string {
  const localizedLabels: Record<string, string> = {
    "text-to-image": labels.textToImage,
    "diffusion-model-text-to-image": labels.diffusionTextToImage,
    "text-to-image-with-turbo-upscale": labels.textToImageWithUpscale,
    "reference-image": labels.referenceImage,
    "text-to-video": labels.textToVideo,
    "image-to-video": labels.imageToVideo,
    "image-audio-to-video": labels.imageAudioToVideo,
    "text-to-music": labels.textToMusic,
    "image-to-mesh": labels.imageToMesh,
    "image-to-3d": labels.imageTo3d,
    "faithful-upscale": labels.faithfulUpscale,
  };

  return localizedLabels[capability] ?? formatMachineLabel(capability);
}

function formatMachineLabel(value: string): string {
  return value
    .split(/[_-]/)
    .map((part) => part[0]?.toUpperCase() + part.slice(1))
    .join(" ");
}

function formatProjectDate(value: string, locale: Locale): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) {
    return value;
  }

  return date.toLocaleString(locale === "ja" ? "ja-JP" : "en-US");
}

function safeMessage(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }

  if (typeof error === "string") {
    return error;
  }

  if (error !== null && typeof error === "object") {
    const payload = error as { message?: unknown; details?: unknown };
    if (typeof payload.message === "string") {
      return payload.message;
    }
    if (typeof payload.details === "string") {
      return payload.details;
    }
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

function mergeLoadedAppConfig(
  defaults: AppConfig,
  loaded: AppConfig,
): AppConfig {
  const loadedPreferences =
    loaded.generation_preferences ?? defaults.generation_preferences;
  return {
    ...defaults,
    ...loaded,
    prompt_enhancer: {
      ...defaults.prompt_enhancer,
      ...loaded.prompt_enhancer,
    },
    comfy_ui: { ...defaults.comfy_ui, ...loaded.comfy_ui },
    ace_step: { ...defaults.ace_step, ...loaded.ace_step },
    generation_preferences: {
      image: {
        ...defaults.generation_preferences.image,
        ...loadedPreferences.image,
      },
      video: {
        ...defaults.generation_preferences.video,
        ...loadedPreferences.video,
      },
      music: {
        ...defaults.generation_preferences.music,
        ...loadedPreferences.music,
      },
      model3d: {
        ...defaults.generation_preferences.model3d,
        ...loadedPreferences.model3d,
      },
    },
    ui: { ...defaults.ui, ...loaded.ui },
  };
}

function imagePreferencesToForm(
  preferences: AppConfig["generation_preferences"]["image"],
): ImageFormState {
  return {
    projectId: preferences.project_id,
    modelSource: preferences.model_source,
    diffusionModel: preferences.diffusion_model,
    turboModel: preferences.turbo_model,
    upscaleModel: preferences.upscale_model,
    checkpoint: preferences.checkpoint,
    textEncoder: preferences.text_encoder,
    vaeModel: preferences.vae_model,
    prompt: preferences.prompt,
    negativePrompt: preferences.negative_prompt,
    seed: preferences.seed,
    width: preferences.width,
    height: preferences.height,
    steps: preferences.steps,
    cfg: preferences.cfg,
    samplerName: preferences.sampler_name,
    scheduler: preferences.scheduler,
  };
}

function videoPreferencesToForm(
  preferences: AppConfig["generation_preferences"]["video"],
): VideoFormState {
  return {
    projectId: preferences.project_id,
    mode: preferences.mode,
    prompt: preferences.prompt,
    checkpoint: preferences.checkpoint,
    textEncoder: preferences.text_encoder,
    vaeModel: preferences.vae_model,
    loraModel: preferences.lora_model,
    upscaleModel: preferences.upscale_model,
    negativePrompt: preferences.negative_prompt,
    sourceImagePath: preferences.source_image_path,
    sourceAudioPath: preferences.source_audio_path,
    durationSeconds: clampNumber(
      preferences.duration_seconds,
      1,
      LTX_VIDEO_MAX_DURATION_SECONDS,
    ),
    width: preferences.width,
    height: preferences.height,
    fps: preferences.fps,
    seed: preferences.seed,
    outputFormat: preferences.output_format,
    cameraIntensity: preferences.camera_intensity,
    motionIntensity: preferences.motion_intensity,
    identityPreservation: preferences.identity_preservation,
  };
}

function musicPreferencesToForm(
  preferences: AppConfig["generation_preferences"]["music"],
): MusicFormState {
  return {
    projectId: preferences.project_id,
    model: preferences.model,
    stylePrompt: preferences.style_prompt,
    lyrics: preferences.lyrics,
    instrumental: preferences.instrumental && preferences.lyrics.trim() === "",
    durationSeconds: preferences.duration_seconds,
    language: preferences.language,
    seed: preferences.seed,
    qualityPreset: preferences.quality_preset,
    candidateCount: preferences.candidate_count,
    outputFormat: preferences.output_format,
  };
}

function model3dPreferencesToForm(
  preferences: AppConfig["generation_preferences"]["model3d"],
): Model3dFormState {
  return {
    projectId: preferences.project_id,
    model: preferences.model,
    sourceImagePath: preferences.source_image_path,
    qualityPreset: preferences.quality_preset,
    simplification: preferences.simplification,
    seed: preferences.seed,
    outputFormat: preferences.output_format,
  };
}

function generationPreferencesFromForms(
  image: ImageFormState,
  video: VideoFormState,
  music: MusicFormState,
  model3d: Model3dFormState,
): AppConfig["generation_preferences"] {
  return {
    image: {
      project_id: image.projectId,
      model_source: image.modelSource,
      diffusion_model: image.diffusionModel,
      turbo_model: image.turboModel,
      upscale_model: image.upscaleModel,
      checkpoint: image.checkpoint,
      text_encoder: image.textEncoder,
      vae_model: image.vaeModel,
      prompt: image.prompt,
      negative_prompt: image.negativePrompt,
      seed: image.seed,
      width: image.width,
      height: image.height,
      steps: image.steps,
      cfg: image.cfg,
      sampler_name: image.samplerName,
      scheduler: image.scheduler,
    },
    video: {
      project_id: video.projectId,
      mode: video.mode,
      prompt: video.prompt,
      checkpoint: video.checkpoint,
      text_encoder: video.textEncoder,
      vae_model: video.vaeModel,
      lora_model: video.loraModel,
      upscale_model: video.upscaleModel,
      negative_prompt: video.negativePrompt,
      source_image_path: video.sourceImagePath,
      source_audio_path: video.sourceAudioPath,
      duration_seconds: video.durationSeconds,
      width: video.width,
      height: video.height,
      fps: video.fps,
      seed: video.seed,
      output_format: video.outputFormat,
      camera_intensity: video.cameraIntensity,
      motion_intensity: video.motionIntensity,
      identity_preservation: video.identityPreservation,
    },
    music: {
      project_id: music.projectId,
      model: music.model,
      style_prompt: music.stylePrompt,
      lyrics: music.lyrics,
      instrumental: music.instrumental && music.lyrics.trim() === "",
      duration_seconds: music.durationSeconds,
      language: music.language,
      seed: music.seed,
      quality_preset: music.qualityPreset,
      candidate_count: music.candidateCount,
      output_format: music.outputFormat,
    },
    model3d: {
      project_id: model3d.projectId,
      model: model3d.model,
      source_image_path: model3d.sourceImagePath,
      quality_preset: model3d.qualityPreset,
      simplification: model3d.simplification,
      seed: model3d.seed,
      output_format: model3d.outputFormat,
    },
  };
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

function nextImageModelSelection(
  current: ImageFormState,
  options: ComfyImageGenerationOptions,
): Partial<ImageFormState> {
  const diffusionModels = zImageBaseModelOptions(options.diffusion_models);
  const turboModels = zImageTurboModelOptions(options.diffusion_models);
  const modelSource: ComfyImageModelSource = "diffusion_model";

  const diffusionModel = chooseOption(
    current.diffusionModel,
    diffusionModels,
    "zImageBase_base.safetensors",
  );
  const defaults = zImageDefaults(diffusionModel);

  return {
    modelSource,
    diffusionModel,
    turboModel: chooseOption(
      current.turboModel,
      turboModels,
      "z_image_turbo_bf16.safetensors",
    ),
    upscaleModel: chooseOption(
      current.upscaleModel,
      options.upscale_models,
      "RealESRGAN_x4plus.safetensors",
    ),
    textEncoder: chooseOption(
      current.textEncoder,
      options.text_encoders,
      "qwen_3_4b.safetensors",
    ),
    vaeModel: chooseOption(
      current.vaeModel,
      options.vae_models,
      "ae.safetensors",
    ),
    checkpoint: current.checkpoint,
    samplerName: chooseOption(
      current.samplerName,
      options.samplers,
      modelSource === "diffusion_model" ? "res_multistep" : "euler",
    ),
    scheduler: chooseOption(
      current.scheduler,
      options.schedulers,
      modelSource === "diffusion_model" ? defaults.scheduler : "normal",
    ),
    ...(modelSource !== current.modelSource ||
    diffusionModel !== current.diffusionModel
      ? {
          steps: defaults.steps,
          cfg: defaults.cfg,
        }
      : {}),
  };
}

function zImageBaseModelOptions(models: string[]): string[] {
  return models.filter((model) => {
    const normalized = model.toLowerCase();
    return (
      normalized.includes("zimagebase") || normalized.includes("z_image_base")
    );
  });
}

function zImageTurboModelOptions(models: string[]): string[] {
  return models.filter((model) =>
    model.toLowerCase().includes("z_image_turbo"),
  );
}

function nextVideoModelSelection(
  current: VideoFormState,
  options: ComfyVideoGenerationOptions,
): Partial<VideoFormState> {
  const loraOptions = videoLoraOptions(options.loras);
  return {
    checkpoint: chooseOption(
      current.checkpoint,
      options.checkpoints,
      "ltx-2.3-22b-dev-fp8.safetensors",
    ),
    textEncoder: chooseOption(
      current.textEncoder,
      options.text_encoders,
      "gemma_3_12B_it_fp4_mixed.safetensors",
    ),
    vaeModel: chooseOption(
      current.vaeModel,
      options.vae_models,
      "taeltx2_3.safetensors",
    ),
    loraModel: chooseOption(
      current.loraModel,
      loraOptions,
      "ltx_2.3_22b_distilled_1.1_lora_dynamic_fro09_avg_rank_111_bf16.safetensors",
    ),
    upscaleModel: chooseOption(
      current.upscaleModel,
      options.upscale_models,
      "ltx-2.3-spatial-upscaler-x2-1.1.safetensors",
    ),
  };
}

function videoLoraOptions(models: string[]): string[] {
  return models.filter((model) => {
    const normalized = model.toLowerCase();
    const isIdLora =
      normalized.includes("id-lora") || normalized.includes("idlora");
    return (
      normalized.includes("ltx") && normalized.includes("distill") && !isIdLora
    );
  });
}

function zImageDefaults(modelName: string): {
  steps: number;
  cfg: number;
  samplerName: string;
  scheduler: string;
} {
  const turbo = modelName.toLowerCase().includes("turbo");
  return {
    steps: turbo ? 8 : 30,
    cfg: turbo ? 1 : 4,
    samplerName: "res_multistep",
    scheduler: "simple",
  };
}

function clampNumber(value: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, Number.isFinite(value) ? value : min));
}

function normalizeVideoUiDimension(value: number): number {
  const clamped = clampNumber(value, 512, 1920);
  return Math.round(clamped / 64) * 64;
}

function isImageSourceFile(file: File): boolean {
  return file.type.startsWith("image/") || isImagePath(file.name);
}

function isAbsoluteLocalPath(path: string | undefined): path is string {
  return (
    typeof path === "string" && /^(?:[a-z]:[\\/]|\\\\|\/)/i.test(path.trim())
  );
}

function readFileAsDataUrl(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () =>
      reject(new Error("Selected source image could not be read."));
    reader.onload = () => {
      if (typeof reader.result === "string") {
        resolve(reader.result);
      } else {
        reject(new Error("Selected source image could not be read."));
      }
    };
    reader.readAsDataURL(file);
  });
}

function isAudioSourceFile(file: File): boolean {
  return file.type.startsWith("audio/") || isAudioPath(file.name);
}

function isImagePath(path: string): boolean {
  return /\.(png|jpe?g|webp|gif|bmp)$/i.test(path.trim());
}

function isAudioPath(path: string): boolean {
  return /\.(wav|mp3|flac|m4a|ogg|aac)$/i.test(path.trim());
}

function normalizeAudioPreviewDataUrl(dataUrl: string, filename: string) {
  const genericPrefix = [
    "data:;base64,",
    "data:application/octet-stream;base64,",
  ].find((prefix) => dataUrl.startsWith(prefix));
  if (!genericPrefix) {
    return dataUrl;
  }

  const extension = filename.split(".").pop()?.toLowerCase();
  const mimeTypes: Record<string, string> = {
    wav: "audio/wav",
    mp3: "audio/mpeg",
    flac: "audio/flac",
    m4a: "audio/mp4",
    ogg: "audio/ogg",
    aac: "audio/aac",
  };
  const mimeType = mimeTypes[extension ?? ""] ?? "application/octet-stream";
  return dataUrl.replace(genericPrefix, `data:${mimeType};base64,`);
}

function imageModelSelectionReady(form: ImageFormState): boolean {
  return (
    form.diffusionModel !== "" &&
    form.turboModel !== "" &&
    form.upscaleModel !== "" &&
    form.textEncoder !== "" &&
    form.vaeModel !== ""
  );
}

function imageGenerationBlocker(
  projects: ProjectSummary[],
  form: ImageFormState,
  options: ComfyImageGenerationOptions | null,
  uiText: UiText,
): string | null {
  const text = uiText.image;
  if (projects.length === 0) {
    return text.blockerCreateProject;
  }

  if (form.projectId === "") {
    return text.blockerSelectProject;
  }

  if (options === null) {
    return text.blockerLoadModels;
  }

  const missing = [
    form.diffusionModel === "" ? text.missingDiffusionModel : null,
    form.turboModel === "" ? text.missingTurboModel : null,
    form.upscaleModel === "" ? text.missingUpscaleModel : null,
    form.textEncoder === "" ? text.missingTextEncoder : null,
    form.vaeModel === "" ? text.missingVae : null,
  ].filter(Boolean);

  if (missing.length > 0) {
    return `${text.blockerSelectPrefix} ${missing.join(", ")} ${text.blockerSelectSuffix}`;
  }

  if (form.prompt.trim() === "") {
    return text.blockerEnterPrompt;
  }

  return null;
}

function estimatedGenerationProgress(elapsedSeconds: number): number {
  if (elapsedSeconds <= 0) {
    return 12;
  }

  return Math.min(92, 16 + elapsedSeconds * 3);
}

function formatElapsedSeconds(totalSeconds: number): string {
  const seconds = Math.max(0, Math.floor(totalSeconds));
  const minutes = Math.floor(seconds / 60);
  const remainingSeconds = seconds % 60;
  return `${minutes}:${remainingSeconds.toString().padStart(2, "0")}`;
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

function normalizeLocale(value: string): Locale {
  return value === "en" ? "en" : defaultLocale;
}

function viewTitle(view: ViewId, uiText: UiText): string {
  if (view === "threeD") {
    return uiText.viewTitles.threeD;
  }

  return uiText.viewTitles[view];
}
