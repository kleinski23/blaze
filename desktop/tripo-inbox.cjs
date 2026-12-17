const { randomUUID } = require('node:crypto');
const fs = require('node:fs');
const files = require('node:fs/promises');
const path = require('node:path');

const maxPreview = 64 * 1024 ** 2;
const exportId = /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i;

function glbName(value) {
  const name = value.split(/[\\/]/).at(-1);
  if (!name.toLowerCase().endsWith('.glb')) return null;
  const stem = name.slice(0, -4).replace(/[<>:"|?*\x00-\x1f]/g, '_').replace(/^[ .]+|[ .]+$/g, '');
  return (stem && !/^(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)/i.test(stem)
    ? stem.slice(0, 110) : 'Tripo export') + '.glb';
}

function studioPage(url) {
  if (!URL.canParse(url)) return false;
  const parsed = new URL(url);
  return parsed.protocol === 'https:' &&
    (parsed.hostname === 'tripo3d.ai' || parsed.hostname.endsWith('.tripo3d.ai'));
}

function createInbox(root) {
  const pending = path.join(root, 'pending');
  const inbox = path.join(root, 'exports');

  async function find(id) {
    if (typeof id !== 'string' || !exportId.test(id)) return null;
    const folder = path.join(inbox, id);
    try {
      if (!(await files.lstat(folder)).isDirectory()) return null;
      const entries = await files.readdir(folder, { withFileTypes: true });
      const entry = entries.find(item => item.isFile() && glbName(item.name) === item.name);
      if (!entry) return null;
      const file = path.join(folder, entry.name);
      const stat = await files.lstat(file);
      if (!stat.isFile()) return null;
      return { file, id, name: entry.name, bytes: stat.size, received: stat.mtimeMs };
    } catch (error) {
      if (error.code === 'ENOENT') return null;
      throw error;
    }
  }

  return {
    capture(item, url, notify) {
      const name = glbName(item.getFilename());
      if (!name || !studioPage(url)) return;
      const id = randomUUID();
      const staging = path.join(pending, id);
      try {
        fs.mkdirSync(staging, { recursive: true });
        fs.mkdirSync(inbox, { recursive: true });
        item.setSavePath(path.join(staging, name));
      } catch (error) {
        console.error('Could not route the Studio download:', error.message);
        notify('The inbox is unavailable. Save the GLB through the download dialog.');
        return;
      }
      item.once('done', async (_event, state) => {
        try {
          if (state === 'completed') {
            await files.rename(staging, path.join(inbox, id));
            notify('Tripo export added.');
          } else {
            // Keep incomplete downloads out of the Library.
            await files.rm(staging, { recursive: true, force: true });
            if (state !== 'cancelled') notify('The Studio download was interrupted. Export it again in Studio.');
          }
        } catch (error) {
          console.error('Could not finish the Studio download:', error.message);
          notify('The Studio download could not be added to the inbox.');
        }
      });
    },
    async list() {
      let entries;
      try {
        entries = await files.readdir(inbox, { withFileTypes: true });
      } catch (error) {
        if (error.code === 'ENOENT') return [];
        throw error;
      }
      const items = await Promise.all(entries.filter(entry => entry.isDirectory()).map(entry => find(entry.name)));
      return items.filter(Boolean).sort((a, b) => b.received - a.received).map(({ file, ...entry }) => entry);
    },
    async read(id) {
      const entry = await find(id);
      if (!entry || entry.bytes > maxPreview) return null;
      const handle = await files.open(entry.file, 'r');
      try {
        const { size } = await handle.stat();
        if (size > maxPreview) return null;
        const buffer = Buffer.alloc(size);
        let offset = 0;
        while (offset < size) {
          const { bytesRead } = await handle.read(buffer, offset, size - offset, offset);
          if (!bytesRead) return null;
          offset += bytesRead;
        }
        return { name: entry.name, data: buffer.buffer };
      } finally {
        await handle.close();
      }
    },
    async location(id) {
      const entry = await find(id);
      return entry?.file ?? null;
    },
  };
}

module.exports = { createInbox };
