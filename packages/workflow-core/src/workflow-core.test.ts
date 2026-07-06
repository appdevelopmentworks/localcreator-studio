import { beforeEach, describe, expect, it } from "vitest";

import {
  advanceMockQueue,
  createMockGenerationJob,
  failJob,
  requestCancelJob,
  resetMockJobIdsForTests,
} from "./index";

const now = "2026-07-06T00:00:00.000Z";

describe("mock generation queue", () => {
  beforeEach(() => {
    resetMockJobIdsForTests();
  });

  it("runs queued jobs one at a time in FIFO order", () => {
    const first = createMockGenerationJob({
      projectId: "project-1",
      jobType: "image",
      pluginId: "z-image",
      pluginVersion: "0.1.0",
      capability: "text-to-image",
      prompt: "first",
    });
    const second = createMockGenerationJob({
      projectId: "project-1",
      jobType: "video",
      pluginId: "ltx-2.3-t2v",
      pluginVersion: "0.1.0",
      capability: "text-to-video",
      prompt: "second",
    });

    let jobs = advanceMockQueue([first, second], { now });
    expect(jobs.map((job) => job.status)).toEqual(["running", "queued"]);

    jobs = advanceMockQueue(jobs, {
      now: "2026-07-06T00:00:01.000Z",
      progressStep: 100,
    });
    expect(jobs[0]?.status).toBe("completed");
    expect(jobs[1]?.status).toBe("queued");

    jobs = advanceMockQueue(jobs, { now: "2026-07-06T00:00:02.000Z" });
    expect(jobs.map((job) => job.status)).toEqual(["completed", "running"]);
  });

  it("cancels queued jobs immediately and running jobs on the next tick", () => {
    const first = createMockGenerationJob({
      projectId: "project-1",
      jobType: "music",
      pluginId: "ace-step-1.5",
      pluginVersion: "0.1.0",
      capability: "text-to-music",
      prompt: "song",
    });
    const second = createMockGenerationJob({
      projectId: "project-1",
      jobType: "3d",
      pluginId: "hunyuan3d-2.1",
      pluginVersion: "0.1.0",
      capability: "image-to-3d",
      prompt: "mesh",
    });

    let jobs = advanceMockQueue([first, second], { now });
    jobs = requestCancelJob(jobs, "mock-job-1", now);
    jobs = requestCancelJob(jobs, "mock-job-2", now);

    expect(jobs.map((job) => job.status)).toEqual([
      "cancel_requested",
      "cancelled",
    ]);

    jobs = advanceMockQueue(jobs, { now: "2026-07-06T00:00:01.000Z" });
    expect(jobs[0]?.status).toBe("cancelled");
  });

  it("normalizes mock failures", () => {
    const job = createMockGenerationJob({
      projectId: "project-1",
      jobType: "image",
      pluginId: "flux-2",
      pluginVersion: "0.1.0",
      capability: "text-to-image",
      prompt: "prompt",
    });

    const jobs = failJob([job], "mock-job-1", {
      code: "MOCK_FAILURE",
      title: "Mock failed",
      message: "The test adapter failed intentionally.",
    });

    expect(jobs[0]?.status).toBe("failed");
    expect(jobs[0]?.error?.code).toBe("MOCK_FAILURE");
  });
});
