import { describe, expect, it } from "vitest";

import {
  EnvironmentSecretStore,
  MockPromptProvider,
  createProviderAdapter,
  getPromptProfile,
  isPromptEnhancerMode,
  maskSecret,
  redactSecrets,
} from "./index";

describe("prompt profiles", () => {
  it("selects model-specific profiles", () => {
    expect(getPromptProfile("ltx-2.3-i2v").guidance).toContain("motion");
    expect(getPromptProfile("flux-2").target).toBe("image");
  });

  it("validates enhancer modes", () => {
    expect(isPromptEnhancerMode("strict_preserve")).toBe(true);
    expect(isPromptEnhancerMode("rewrite_everything")).toBe(false);
  });
});

describe("mock prompt enhancer", () => {
  it("returns schema-valid Japanese prompt conversion for the foundation sample", async () => {
    const provider = new MockPromptProvider();
    const result = await provider.enhance({
      mode: "enhance",
      profile_id: "ltx-2.3-t2v",
      original_prompt:
        "雨の東京で女性がゆっくり振り返り、カメラが少しだけ近づく",
      input_language: "ja",
      protected_literals: [],
      provider: "mock",
      model_id: "mock-local",
    });

    expect(result.detected_language).toBe("ja");
    expect(result.faithful_translation).toContain("rainy Tokyo");
    expect(result.enhanced_prompt).toContain("cinematic");
    expect(result.warnings.join(" ")).toContain("Mock provider");
  });

  it("keeps Off mode exact", async () => {
    const provider = createProviderAdapter({ providerId: "mock" });
    const result = await provider.enhance({
      mode: "off",
      profile_id: "z-image",
      original_prompt: "plain prompt",
      input_language: "en",
      protected_literals: [],
      provider: "mock",
      model_id: "mock-local",
    });

    expect(result.faithful_translation).toBe("plain prompt");
    expect(result.enhanced_prompt).toBe("plain prompt");
  });
});

describe("secret redaction", () => {
  it("masks and redacts known provider secrets", () => {
    expect(maskSecret("sk-or-v1-1234567890abcdef")).toBe("sk-o...cdef");

    const text = redactSecrets(
      "Authorization: Bearer sk-or-v1-secret OPENROUTER_API_KEY=sk-or-v1-secret GROQ_API_KEY=gsk_secret",
    );

    expect(text).not.toContain("sk-or-v1-secret");
    expect(text).not.toContain("gsk_secret");
    expect(text).toContain("[REDACTED]");
  });

  it("uses environment fallback without exposing values", async () => {
    process.env.OPENROUTER_API_KEY = "sk-or-v1-testsecretvalue";
    const store = new EnvironmentSecretStore();

    expect(await store.exists("openrouter")).toBe(true);
    expect(await store.mask("openrouter")).toBe("sk-o...alue");
    delete process.env.OPENROUTER_API_KEY;
  });
});
