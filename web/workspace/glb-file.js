export async function readGlbInventory(file) {
  if (file.size > 64 * 1024 ** 2) throw new RangeError('size');
  const buffer = await file.slice(0, 20).arrayBuffer();
  if (buffer.byteLength !== 20) throw new Error('header');
  const header = new DataView(buffer);
  const jsonLength = header.getUint32(12, true);
  if (header.getUint32(0, true) !== 0x46546c67 ||
      header.getUint32(4, true) !== 2 || header.getUint32(8, true) !== file.size ||
      header.getUint32(16, true) !== 0x4e4f534a ||
      jsonLength > Math.min(file.size - 20, 4 * 1024 * 1024)) throw new Error('format');
  const model = JSON.parse(await file.slice(20, 20 + jsonLength).text());
  if (model?.asset?.version !== '2.0') throw new Error('version');
  return model;
}
