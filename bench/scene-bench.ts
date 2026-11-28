import { openAuiAbi } from "@aphrody/aui";

const abi = openAuiAbi();
try {
  const wgsl = "@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }";
  const iters = 1000;
  const t0 = performance.now();
  for (let i = 0; i < iters; i++) {
    abi.wgslValidateNaga(wgsl);
  }
  const ms = performance.now() - t0;
  console.log(JSON.stringify({ benchmark: "naga_wgsl_validate_ffi", iters, totalMs: +ms.toFixed(2), usPerCall: +((ms * 1000) / iters).toFixed(2) }));
} finally {
  abi.close();
}
