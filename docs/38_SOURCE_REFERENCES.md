# Primary Source References

> Status: Baseline specification  
> Last verified: 2026-07-21  
> Project: LocalCreator Studio

The implementation also uses the user-supplied official ComfyUI workflow artifacts `【T2V】ltx2_3_t2v公式.json`, `【I2V】ltx2_3_i2v公式.json`, and `【IA2V】ltx2_3_ia2v公式.json` as concrete API-graph compatibility references.

The user-supplied `zimage_OnePass_v2.json` is the behavioral reference for the integrated Z-Image Base/upscale/Turbo graph and sampler settings.

All items were checked by 2026-07-21. Re-check before implementation or release because APIs, model files, licenses, and supported model IDs can change.

## ComfyUI

- Server routes: https://docs.comfy.org/development/comfyui-server/comms_routes
- API examples: https://docs.comfy.org/development/comfyui-server/api-examples
- FLUX.2 Dev: https://docs.comfy.org/tutorials/flux/flux-2-dev
- FLUX.2 Klein: https://docs.comfy.org/tutorials/flux/flux-2-klein
- Z-Image: https://docs.comfy.org/tutorials/image/z-image/z-image
- Upscale: https://docs.comfy.org/tutorials/basic/upscale

## FLUX.2

- Overview: https://docs.bfl.ai/flux_2
- Prompting guide: https://docs.bfl.ai/guides/prompting_guide_flux2

## LTX-2.3

- Open source overview: https://docs.ltx.video/open-source-model/getting-started/overview
- T2V guide: https://docs.ltx.video/open-source-model/usage-guides/text-to-video
- I2V guide: https://docs.ltx.video/open-source-model/usage-guides/image-to-video
- ComfyUI LTX 2.3 examples: https://docs.comfy.org/tutorials/video/ltx/ltx-2-3
- ComfyUI nodes: https://github.com/Lightricks/ComfyUI-LTXVideo

## Prompt providers

- OpenRouter quickstart: https://openrouter.ai/docs/quickstart
- OpenRouter authentication: https://openrouter.ai/docs/api/reference/authentication
- OpenRouter structured outputs: https://openrouter.ai/docs/guides/features/structured-outputs
- Groq API reference: https://console.groq.com/docs/api-reference
- Groq models: https://console.groq.com/docs/models
- Groq structured outputs: https://console.groq.com/docs/structured-outputs

## Desktop and Codex

- Tauri Stronghold: https://v2.tauri.app/plugin/stronghold/
- Codex AGENTS.md: https://developers.openai.com/codex/guides/agents-md
- Codex ExecPlans: https://developers.openai.com/cookbook/articles/codex_exec_plans
