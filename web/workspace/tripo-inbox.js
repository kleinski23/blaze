import { openCandidate } from './coop-compare.js';

const inbox = window.orchardDesktop?.tripoInbox;
const status = document.querySelector('#inbox-status');
const list = document.querySelector('#inbox-list');
const timestamp = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });
let refreshId = 0;

function exportRow(entry) {
  const row = document.createElement('li');
  const info = document.createElement('div');
  const name = document.createElement('strong');
  const details = document.createElement('span');
  const compare = document.createElement('button');
  name.textContent = entry.name;
  details.textContent = (entry.bytes / 1048576).toFixed(2) + ' MiB · ' + timestamp.format(entry.received);
  compare.type = 'button';
  compare.className = 'button';
  compare.textContent = 'Compare with coop';
  compare.setAttribute('aria-label', 'Compare ' + entry.name + ' with coop');
  compare.addEventListener('click', () => {
    openCandidate(async () => {
      const file = await inbox.read(entry.id);
      return file && new File([file.data], file.name, { type: 'model/gltf-binary' });
    });
    document.querySelector('#coop-compare').scrollIntoView({ block: 'start' });
  });
  const copy = document.createElement('button');
  copy.type = 'button';
  copy.className = 'button';
  copy.textContent = 'Copy path';
  copy.setAttribute('aria-label', 'Copy path for ' + entry.name);
  copy.addEventListener('click', async () => {
    try {
      const file = await inbox.location(entry.id);
      if (!file) throw new Error('Missing export');
      await navigator.clipboard.writeText(file);
      status.textContent = 'Path copied. Paste it into the agent terminal.';
    } catch {
      status.textContent = 'Could not copy the export path. Check that the file is still in the inbox.';
    }
  });
  info.append(name, details);
  row.append(info, compare, copy);
  return row;
}

async function refresh(message) {
  const request = ++refreshId;
  try {
    const entries = await inbox.list();
    if (request !== refreshId) return;
    list.replaceChildren(...entries.map(exportRow));
    list.hidden = !entries.length;
    status.textContent = message ?? (entries.length ? '' : 'No Studio GLB downloads yet.');
  } catch (error) {
    if (request !== refreshId) return;
    console.error('Could not read the Tripo export inbox:', error);
    status.textContent = 'The Tripo export inbox could not load. Reopen the workspace to retry.';
  }
}

if (inbox) {
  status.textContent = 'Loading exports…';
  inbox.onChange(refresh);
  refresh();
}
