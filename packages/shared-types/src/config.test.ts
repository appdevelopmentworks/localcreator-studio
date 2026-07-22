import { describe, expect, it } from "vitest";

import { DEFAULT_COMFY_URL, defaultAppConfig } from "./index";

describe("defaultAppConfig", () => {
  it("keeps API keys out of persisted config defaults", () => {
    const config = defaultAppConfig();

    expect(JSON.stringify(config)).not.toContain("OPENROUTER_API_KEY");
    expect(JSON.stringify(config)).not.toContain("GROQ_API_KEY");
    expect(config.comfy_ui.server_url).toBe(DEFAULT_COMFY_URL);
    expect(config.comfy_ui.diffusion_models_path).toBe("");
    expect(config.prompt_enhancer.secret_present).toBe(false);
    expect(config.generation_preferences.image.steps).toBe(30);
    expect(config.generation_preferences.video.seed).toBe(-1);
    expect(config.generation_preferences.music.seed).toBe(-1);
    expect(config.generation_preferences.model3d.seed).toBe(-1);
  });
});
