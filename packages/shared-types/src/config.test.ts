import { describe, expect, it } from "vitest";

import { DEFAULT_COMFY_URL, defaultAppConfig } from "./index";

describe("defaultAppConfig", () => {
  it("keeps API keys out of persisted config defaults", () => {
    const config = defaultAppConfig();

    expect(JSON.stringify(config)).not.toContain("OPENROUTER_API_KEY");
    expect(JSON.stringify(config)).not.toContain("GROQ_API_KEY");
    expect(config.comfy_ui.server_url).toBe(DEFAULT_COMFY_URL);
    expect(config.prompt_enhancer.secret_present).toBe(false);
  });
});
