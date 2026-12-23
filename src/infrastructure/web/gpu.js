// The worker serializes edits, so error scopes and readbacks never overlap.
let context;
let disabled = false;
export function available() {
  return !disabled && !!navigator.gpu;
}

async function setup(code) {
  const adapter = await navigator.gpu.requestAdapter();
  if (!adapter) throw new Error("No compute adapter");
  const device = await adapter.requestDevice();
  device.lost.then(() => { disabled = true; });
  const module = device.createShaderModule({ code });
  const pipeline = await device.createComputePipelineAsync({
    layout: "auto", compute: { module, entryPoint: "main" }
  });
  return { device, pipeline };
}

export async function pixelate(code, pixels, width, passes) {
  const { device, pipeline } = await (context ??= setup(code).catch(error => {
    disabled = true;
    throw error;
  }));
  const size = pixels.byteLength;
  if (size > device.limits.maxStorageBufferBindingSize) throw new Error("GPU size limit");
  const buffers = [];
  const buffer = (size, usage) => {
    const result = device.createBuffer({ size, usage });
    buffers.push(result);
    return result;
  };
  const U = GPUBufferUsage;
  device.pushErrorScope("out-of-memory");
  device.pushErrorScope("validation");
  try {
    const source = buffer(size, U.STORAGE | U.COPY_SRC | U.COPY_DST);
    const readback = buffer(size, U.COPY_DST | U.MAP_READ);
    device.queue.writeBuffer(source, 0, pixels);
    const encoder = device.createCommandEncoder();
    // Run overlapping regions in the same order as the desktop renderer.
    for (let i = 0; i < passes.length; i += 6) {
      const [x, y, w, h, cols, rows] = passes.subarray(i, i + 6);
      const area = buffer(24, U.UNIFORM | U.COPY_DST);
      device.queue.writeBuffer(area, 0, new Uint32Array([x, y, w, h, width, 0]));
      const group = device.createBindGroup({
        layout: pipeline.getBindGroupLayout(0),
        entries: [source, area].map((buffer, binding) => ({binding, resource: {buffer}}))
      });
      const pass = encoder.beginComputePass();
      pass.setPipeline(pipeline);
      pass.setBindGroup(0, group);
      pass.dispatchWorkgroups(cols, rows);
      pass.end();
    }
    encoder.copyBufferToBuffer(source, 0, readback, 0, size);
    device.queue.submit([encoder.finish()]);
    await readback.mapAsync(GPUMapMode.READ);
    return new Uint8Array(readback.getMappedRange()).slice();
  } finally {
    for (const b of buffers) b.destroy();
    const errors = await Promise.all([device.popErrorScope(), device.popErrorScope()]);
    const error = errors.find(Boolean);
    if (error || disabled) throw error || new Error("GPU device lost");
  }
}
