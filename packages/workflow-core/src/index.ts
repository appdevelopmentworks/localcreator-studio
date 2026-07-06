import type {
  GenerationJob,
  GenerationJobState,
  GenerationJobType,
  NormalizedJobError,
} from "@localcreator/shared-types";

export type WorkflowAdapterKind =
  "comfy_workflow" | "rest_engine" | "process_engine";

export interface WorkflowHealthInterface {
  detect(): Promise<
    "available" | "missing_engine" | "missing_model" | "not_configured"
  >;
}

export interface CreateMockJobInput {
  projectId: string;
  jobType: GenerationJobType;
  pluginId: string;
  pluginVersion: string;
  capability: string;
  prompt: string;
  seed?: number | null;
  settings?: Record<string, unknown>;
}

export interface AdvanceMockQueueOptions {
  now?: string;
  progressStep?: number;
}

let nextMockJobNumber = 1;

export function createMockGenerationJob(
  input: CreateMockJobInput,
  now = new Date().toISOString(),
): GenerationJob {
  const id = `mock-job-${nextMockJobNumber++}`;
  return {
    id,
    project_id: input.projectId,
    job_type: input.jobType,
    plugin_id: input.pluginId,
    plugin_version: input.pluginVersion,
    capability: input.capability,
    original_prompt: input.prompt,
    accepted_prompt: input.prompt,
    seed: input.seed ?? null,
    settings: input.settings ?? {},
    status: "queued",
    progress: 0,
    attempt: 1,
    correlation_id: `mock-correlation-${id}`,
    created_at: now,
    updated_at: now,
    queued_at: now,
    outputs: [],
  };
}

export function advanceMockQueue(
  jobs: GenerationJob[],
  options: AdvanceMockQueueOptions = {},
): GenerationJob[] {
  const now = options.now ?? new Date().toISOString();
  const progressStep = options.progressStep ?? 35;
  let consumedGpuSlot = false;

  const advanced = jobs.map((job) => {
    if (job.status === "cancel_requested") {
      consumedGpuSlot = true;
      return withStatus(job, "cancelled", now, {
        progress: Math.min(job.progress, 99),
        cancelled_at: now,
      });
    }

    if (job.status === "running") {
      consumedGpuSlot = true;
      const progress = Math.min(100, job.progress + progressStep);
      if (progress >= 100) {
        return withStatus(job, "completed", now, {
          progress: 100,
          completed_at: now,
          outputs: [
            {
              id: `${job.id}-output-1`,
              kind: job.job_type,
              relative_path: `outputs/${outputDirectory(job.job_type)}/${job.id}.mock`,
            },
          ],
        });
      }

      return {
        ...job,
        progress,
        updated_at: now,
      };
    }

    return job;
  });

  if (consumedGpuSlot) {
    return advanced;
  }

  const nextQueuedIndex = advanced.findIndex((job) => job.status === "queued");
  if (nextQueuedIndex === -1) {
    return advanced;
  }

  return advanced.map((job, index) =>
    index === nextQueuedIndex
      ? withStatus(job, "running", now, {
          progress: Math.max(job.progress, 5),
          started_at: now,
        })
      : job,
  );
}

export function requestCancelJob(
  jobs: GenerationJob[],
  jobId: string,
  now = new Date().toISOString(),
): GenerationJob[] {
  return jobs.map((job) => {
    if (job.id !== jobId) {
      return job;
    }

    if (job.status === "queued") {
      return withStatus(job, "cancelled", now, { cancelled_at: now });
    }

    if (job.status === "running" || job.status === "starting_engine") {
      return withStatus(job, "cancel_requested", now);
    }

    return job;
  });
}

export function failJob(
  jobs: GenerationJob[],
  jobId: string,
  error: NormalizedJobError,
  now = new Date().toISOString(),
): GenerationJob[] {
  return jobs.map((job) =>
    job.id === jobId && isActiveJob(job.status)
      ? withStatus(job, "failed", now, { error, failed_at: now })
      : job,
  );
}

export function resetMockJobIdsForTests(): void {
  nextMockJobNumber = 1;
}

function isActiveJob(status: GenerationJobState): boolean {
  return (
    status === "queued" ||
    status === "starting_engine" ||
    status === "running" ||
    status === "cancel_requested"
  );
}

function withStatus(
  job: GenerationJob,
  status: GenerationJobState,
  now: string,
  patch: Partial<GenerationJob> = {},
): GenerationJob {
  return {
    ...job,
    ...patch,
    status,
    updated_at: now,
  };
}

function outputDirectory(jobType: GenerationJobType): string {
  if (jobType === "image") {
    return "images";
  }

  if (jobType === "3d") {
    return "models3d";
  }

  return jobType;
}
