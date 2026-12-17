const services = new Map([
  ['h3', 'http://127.0.0.1:8188/'],
  ['trellis', 'http://127.0.0.1:7860/'],
]);

async function checkDesigner(url) {
  const node = 'MiniMaxH3ImageCharacterSheetDesigner';
  const models = {
    diffusion_models: 'minimax_h3_image_pruned_int8_convrot.safetensors',
    text_encoders: 'qwen3vl_32b_minimax_h3_nvfp4_awq.safetensors',
    vae: 'minimax_h3_image_vae_fp16.safetensors',
  };
  const signal = AbortSignal.timeout(5000);
  async function read(path) {
    const response = await fetch(url + path, { signal, redirect: 'error' });
    if (!response.ok) throw new Error('ComfyUI inventory unavailable');
    return response.json();
  }
  if (!(await read('object_info/' + node))[node]) return 'missing-node';
  const found = await Promise.all(Object.entries(models).map(async ([folder, name]) => {
    const files = await read('models/' + folder);
    return files.some(file => file.split(/[\\/]/).pop() === name);
  }));
  return found.every(Boolean) ? 'opened' : 'missing-models';
}

async function openAssetTool(tool, openExternal) {
  const url = services.get(tool);
  if (!url) throw new Error('Unknown asset tool');
  try {
    const response = await fetch(url, { signal: AbortSignal.timeout(3000), redirect: 'manual' });
    await response.body?.cancel();
    if (!response.ok && response.status !== 302 && response.status !== 307) return 'offline';
    await openExternal(url);
  } catch (error) {
    console.warn('Could not open asset tool', tool, error.message);
    return 'offline';
  }
  if (tool === 'trellis') return 'opened';
  try {
    return await checkDesigner(url);
  } catch (error) {
    console.warn('Could not check H3 files', error.message);
    return 'unknown';
  }
}

module.exports = { openAssetTool };
