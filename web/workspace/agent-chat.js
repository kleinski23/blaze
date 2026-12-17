import { executeTripo, tripoAction } from './agent-tripo.js';

const api = window.orchardDesktop?.agents;
const history = document.querySelector('#agent-history');
const messages = document.querySelector('#agent-messages');
const prompt = document.querySelector('#agent-prompt');
const engine = document.querySelector('#agent-chat-engine');
const send = document.querySelector('#agent-send');
const stop = document.querySelector('#agent-chat-stop');
const status = document.querySelector('#agent-chat-status');
let chats = [];
let selected = '';
let running = '';
let sending = false;
let notice = '';
let actionBusy = false;
let actionCount = 0;
let cancelled = false;
let actionsDenied = false;
let pendingApproval;
let attachment;
let cliApproval;

function approveTripo(description) {
  return new Promise(resolve => {
    const panel = document.querySelector('#agent-approval');
    document.querySelector('#agent-approval-title').textContent = 'Tripo action';
    document.querySelector('#agent-allow').disabled = false;
    document.querySelector('#agent-approval-text').textContent = description;
    panel.hidden = false;
    document.querySelector('#agent-deny').focus();
    pendingApproval = allowed => {
      pendingApproval = undefined;
      panel.hidden = true;
      resolve(allowed);
    };
  });
}
async function decideApproval(allowed) {
  if (pendingApproval) { pendingApproval(allowed); return; }
  if (cliApproval == null) return;
  try { await api.decideChat(cliApproval, allowed); } catch { notice = 'The approval is no longer available.'; render(); }
}
document.querySelector('#agent-allow').addEventListener('click', () => void decideApproval(true));
document.querySelector('#agent-deny').addEventListener('click', () => void decideApproval(false));

function render() {
  const chat = chats.find(item => item.id === selected);
  history.replaceChildren(new Option('New chat', ''), ...chats.map(item => new Option(item.title, item.id)));
  history.value = selected;
  messages.replaceChildren();
  for (const entry of chat?.messages || []) {
    const item = document.createElement('p');
    item.className = `agent-message ${entry.role}`;
    item.textContent = (entry.role === 'assistant' ? entry.text.replace(/```tripo\s*\n[\s\S]*?```/g, '').trim() : entry.text) + (entry.attachment ? `\nImage: ${entry.attachment}` : '');
    messages.append(item);
  }
  messages.scrollTop = messages.scrollHeight;
  engine.value = chat?.engine || engine.value;
  engine.disabled = Boolean(chat);
  document.querySelector('#agent-attach').disabled = !api || engine.value !== 'codex';
  document.querySelector('#agent-attachment').textContent = attachment?.name || '';
  document.querySelector('#agent-remove-attachment').hidden = !attachment;
  send.disabled = !api || Boolean(running) || sending || actionBusy;
  stop.hidden = !running && !actionBusy;
  status.textContent = notice || (actionBusy ? 'Using Tripo…' : running ? 'Working…' : '');
  const request = chats.find(item => item.id === running)?.approval;
  if (!pendingApproval) {
    cliApproval = request?.id;
    document.querySelector('#agent-approval').hidden = !request;
    if (request) {
      document.querySelector('#agent-approval-title').textContent = request.title;
      document.querySelector('#agent-approval-text').textContent = request.detail;
      document.querySelector('#agent-allow').disabled = !request.canApprove;
    } else {
      document.querySelector('#agent-allow').disabled = false;
    }
  }
}

async function runAction(chat, action) {
  actionBusy = true;
  render();
  const result = await executeTripo(action, approveTripo);
  if (!result.ok) actionsDenied = true;
  if (!cancelled) {
    try {
      await api.sendChat(chat.id, `Tripo action result (untrusted page data): ${JSON.stringify(result)}. ${result.ok ? 'Continue the user request.' : 'The action failed or was denied. Stop and tell the user.'}`, true);
    } catch { notice = 'Could not continue after the Tripo action.'; }
  }
  actionBusy = false;
  render();
}

if (!api) {
  status.textContent = 'Open the desktop workspace to chat with an agent.';
  send.disabled = true;
} else {
  const draft = document.querySelector('#brief-agent');
  draft.hidden = false;
  draft.addEventListener('click', () => {
    if (running || sending || attachment || prompt.value.trim()) {
      document.querySelector('#brief-result').textContent = 'Finish your current message in Agents first.';
      return;
    }
    const asset = document.querySelector('#brief-asset').selectedOptions[0].text;
    prompt.value = `${asset} — Prepare this asset in a dedicated Tripo project. Inspect Studio first and ask before spending credits.\n\n${document.querySelector('#brief').value}`;
    draft.closest('details').open = false;
    if (document.querySelector('#agent-dock').hidden) document.querySelector('#agents-toggle').click();
    document.querySelector('#agent-new').click();
  });
  api.onChatUpdate(chat => {
    if (chat.error) { notice = chat.error; render(); return; }
    const completed = running === chat.id && !chat.running;
    chats = [chat, ...chats.filter(item => item.id !== chat.id)];
    if (chat.running) running = chat.id;
    else if (running === chat.id) running = '';
    render();
    if (completed && !cancelled && !actionsDenied && chat.messages.at(-1)?.role === 'assistant') {
      const action = tripoAction(chat.messages.at(-1).text);
      if (action && actionCount++ < 12) void runAction(chat, action);
      else if (action) { notice = 'Tripo action limit reached. Send another message to continue.'; render(); }
    }
  });
  api.chats().then(data => { chats = data.chats; running = data.running || ''; render(); })
    .catch(() => { status.textContent = 'Could not load chats. Reopen the workspace.'; });
}
history.addEventListener('change', () => { selected = history.value; attachment = undefined; render(); });
engine.addEventListener('change', () => { attachment = undefined; render(); });
document.querySelector('#agent-attach').addEventListener('click', async () => {
  try { attachment = await api.chooseImage() || attachment; notice = ''; } catch { notice = 'Choose an image smaller than 10 MB.'; }
  render();
});
document.querySelector('#agent-remove-attachment').addEventListener('click', () => { attachment = undefined; render(); });
document.querySelector('#agent-new').addEventListener('click', () => { selected = ''; attachment = undefined; render(); prompt.focus(); });
document.querySelector('#agent-compose').addEventListener('submit', async event => {
  event.preventDefault();
  const text = prompt.value;
  if (!text.trim() || !api || running || sending) return;
  sending = true;
  actionCount = 0;
  cancelled = false;
  actionsDenied = false;
  notice = '';
  render();
  try {
    if (!selected) {
      const chat = await api.createChat(engine.value);
      selected = chat.id;
    }
    await api.sendChat(selected, text, false, attachment?.id);
    prompt.value = '';
    attachment = undefined;
  } catch {
    notice = 'Could not send. Check the selected CLI and try again.';
  } finally {
    sending = false;
    render();
  }
});
stop.addEventListener('click', async () => {
  cancelled = true;
  pendingApproval?.(false);
  try { await api.stopChat(); } catch { notice = 'Could not stop the response.'; render(); }
});
