import aceStep from "../../../../plugins/builtin/ace-step-1-5/plugin.yaml?raw";
import flux2 from "../../../../plugins/builtin/flux-2/plugin.yaml?raw";
import hunyuan3d from "../../../../plugins/builtin/hunyuan3d-2-1/plugin.yaml?raw";
import imageUpscale from "../../../../plugins/builtin/image-upscale/plugin.yaml?raw";
import ltxIa2v from "../../../../plugins/builtin/ltx-2-3-ia2v/plugin.yaml?raw";
import ltxI2v from "../../../../plugins/builtin/ltx-2-3-i2v/plugin.yaml?raw";
import ltxT2v from "../../../../plugins/builtin/ltx-2-3-t2v/plugin.yaml?raw";
import zImage from "../../../../plugins/builtin/z-image/plugin.yaml?raw";

export const builtinPluginSources = [
  { path: "plugins/builtin/z-image/plugin.yaml", content: zImage },
  { path: "plugins/builtin/flux-2/plugin.yaml", content: flux2 },
  { path: "plugins/builtin/image-upscale/plugin.yaml", content: imageUpscale },
  { path: "plugins/builtin/ltx-2-3-t2v/plugin.yaml", content: ltxT2v },
  { path: "plugins/builtin/ltx-2-3-i2v/plugin.yaml", content: ltxI2v },
  { path: "plugins/builtin/ltx-2-3-ia2v/plugin.yaml", content: ltxIa2v },
  { path: "plugins/builtin/ace-step-1-5/plugin.yaml", content: aceStep },
  { path: "plugins/builtin/hunyuan3d-2-1/plugin.yaml", content: hunyuan3d },
];
