const fs = require('node:fs');
const path = require('node:path');
const { randomUUID } = require('node:crypto');

const validId = id => typeof id === 'string' && /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i.test(id);

function createAgentStore(directory) {
  function file(id) {
    if (!validId(id)) throw new Error('Invalid chat ID.');
    return path.join(directory, `${id}.json`);
  }
  function read(id) {
    const data = JSON.parse(fs.readFileSync(file(id), 'utf8'));
    if (data.id !== id || !['codex', 'claude'].includes(data.engine) || !Array.isArray(data.messages)) {
      throw new Error('This chat could not be read.');
    }
    return data;
  }
  function save(chat) {
    const destination = file(chat.id);
    fs.mkdirSync(directory, { recursive: true });
    const temporary = `${destination}.${randomUUID()}.tmp`;
    try {
      fs.writeFileSync(temporary, JSON.stringify(chat), { flag: 'wx' });
      fs.renameSync(temporary, destination);
    } finally {
      if (fs.existsSync(temporary)) fs.unlinkSync(temporary);
    }
  }
  function list() {
    if (!fs.existsSync(directory)) return [];
    return fs.readdirSync(directory).filter(name => name.endsWith('.json') && validId(name.slice(0, -5)))
      .map(name => read(name.slice(0, -5)))
      .sort((a, b) => b.updated - a.updated);
  }
  return { read, save, list };
}

module.exports = { createAgentStore, validId };
