onmessage = async e => {
  const a = await navigator.gpu.requestAdapter(), d = await a.requestDevice({ label: 'worker device' }), x = e.data.getContext('webgpu'), format = navigator.gpu.getPreferredCanvasFormat();
  x.configure({ device: d, format });
  const m = d.createShaderModule({ label: 'wash', code: '@vertex fn v(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4 - 1, f32(i >> 1u) * 4 - 1, 0, 1); } @fragment fn f(@builtin(position) p: vec4f) -> @location(0) vec4f { return vec4f(0.1, 0.8, 0.2, 1); }' });
  const p = d.createRenderPipeline({ label: 'wash', layout: 'auto', vertex: { module: m }, fragment: { module: m, targets: [{ format }] } });
  const f = () => { const t = performance.now(); while (performance.now() - t < 2); const c = d.createCommandEncoder(), r = c.beginRenderPass({ label: 'worker pass', colorAttachments: [{ view: x.getCurrentTexture().createView(), loadOp: 'clear', storeOp: 'store' }] }); r.setPipeline(p); r.draw(3); r.end(); d.queue.submit([c.finish()]); requestAnimationFrame(f); };
  requestAnimationFrame(f);
};
