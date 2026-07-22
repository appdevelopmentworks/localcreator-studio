import Ajv2020 from "ajv/dist/2020";
import { describe, expect, it } from "vitest";

import configSchema from "../../../docs/schemas/config.schema.json" assert { type: "json" };
import { defaultAppConfig } from "./index";

describe("config schema", () => {
  it("accepts the default foundation config shape", () => {
    const ajv = new Ajv2020({ strict: false, allErrors: true });
    const validate = ajv.compile(configSchema);
    const config = defaultAppConfig();

    expect(validate(config), JSON.stringify(validate.errors)).toBe(true);
  });

  it("rejects API key fields in config", () => {
    const ajv = new Ajv2020({ strict: false, allErrors: true });
    const validate = ajv.compile(configSchema);
    const config = {
      ...defaultAppConfig(),
      prompt_enhancer: {
        ...defaultAppConfig().prompt_enhancer,
        api_key: "sk-or-v1-secret",
      },
    };

    expect(validate(config)).toBe(false);
    expect(JSON.stringify(validate.errors)).toContain("additionalProperties");
  });

  it("rejects unknown generation preference fields", () => {
    const ajv = new Ajv2020({ strict: false, allErrors: true });
    const validate = ajv.compile(configSchema);
    const defaults = defaultAppConfig();
    const config = {
      ...defaults,
      generation_preferences: {
        ...defaults.generation_preferences,
        image: {
          ...defaults.generation_preferences.image,
          preview_data_url: "data:image/png;base64,not-persisted",
        },
      },
    };

    expect(validate(config)).toBe(false);
    expect(JSON.stringify(validate.errors)).toContain("additionalProperties");
  });
});
