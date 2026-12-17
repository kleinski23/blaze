const blocked = /\b(buy|purchase|upgrade|subscribe|subscription|pricing|billing|payment|checkout|delete|remove|trash|share|publish|log\s*out|sign\s*out|password|credit card)\b/i;

export function tripoAction(text) {
  const blocks = [...text.matchAll(/```tripo\s*\n([\s\S]*?)```/g)];
  if (blocks.length !== 1) return null;
  try {
    const action = JSON.parse(blocks[0][1]);
    return action && typeof action === 'object' && !Array.isArray(action) ? action : null;
  } catch { return null; }
}

function browser() {
  const route = document.querySelector('#tripo');
  const view = document.querySelector('#studio-page webview');
  if (route.hidden || !view) throw new Error('Open Tripo Studio first.');
  const url = new URL(view.getURL());
  if (url.protocol !== 'https:' || !(url.hostname === 'tripo3d.ai' || url.hostname.endsWith('.tripo3d.ai'))) {
    throw new Error('The embedded browser is not on Tripo Studio.');
  }
  return view;
}

const scan = `(() => {
  const nodes = [...document.querySelectorAll('button,a[href],input,textarea,select,[role=button],[role=tab],[contenteditable=true]')];
  document.querySelectorAll('[data-orchard-ref]').forEach(node => node.removeAttribute('data-orchard-ref'));
  const controls = [];
  for (const node of nodes) {
    const rect = node.getBoundingClientRect();
    if (!rect.width || !rect.height || rect.bottom < 0 || rect.right < 0 || rect.top > innerHeight || rect.left > innerWidth || getComputedStyle(node).visibility === 'hidden') continue;
    if (node.matches('input[type=password],input[type=hidden]')) continue;
    node.setAttribute('data-orchard-ref', String(controls.length + 1));
    controls.push({ ref: controls.length + 1, kind: node.getAttribute('role') || (node.isContentEditable ? 'textbox' : node.tagName.toLowerCase()), label: (node.getAttribute('aria-label') || node.innerText || node.title || node.getAttribute('placeholder') || '').replace(/\\s+/g, ' ').trim().slice(0, 100) });
    if (controls.length >= 80) break;
  }
  return { controls, text: document.body.innerText.slice(0, 4000) };
})()`;

const inspect = ref => `(() => {
  const node = document.querySelector('[data-orchard-ref="${ref}"]');
  if (!node || !node.isConnected) return null;
  const rect = node.getBoundingClientRect();
  if (!rect.width || !rect.height || rect.bottom < 0 || rect.right < 0 || rect.top > innerHeight || rect.left > innerWidth) return null;
  return { label: (node.getAttribute('aria-label') || node.innerText || node.title || node.getAttribute('placeholder') || '').replace(/\\s+/g, ' ').trim().slice(0, 100), kind: node.getAttribute('role') || (node.isContentEditable ? 'textbox' : node.tagName.toLowerCase()), type: node.getAttribute('type') || '', href: node.getAttribute('href') || '' };
})()`;

export async function executeTripo(action, approve = async () => false) {
  try {
    const view = browser();
    if (action.action === 'look') {
      const seen = await view.executeJavaScript(scan);
      const shot = await view.capturePage();
      const image = shot.resize({ width: view.clientWidth });
      const screenshot = await window.orchardDesktop.agents.saveView(image.toDataURL());
      return { ok: true, ...seen, screenshot };
    }
    if (action.action === 'attach') {
      if (typeof action.path !== 'string' || action.path.length > 500) return { ok: false, error: 'Provide a workspace-relative image path.' };
      if (!(await approve(`Attach “${action.path}” to Tripo?`))) return { ok: false, error: 'The user denied this action.' };
      if (browser() !== view) return { ok: false, error: 'The page changed. Look again.' };
      const image = await window.orchardDesktop.agents.workspaceImage(action.path);
      const payload = JSON.stringify(image);
      return await view.executeJavaScript(`(async data => {
        const box = document.querySelector('.forge3d-composer-editor,textarea,[contenteditable=true]');
        if (!box) return { ok: false, error: 'No Tripo prompt field found.' };
        const blob = await (await fetch(data.data)).blob();
        const transfer = new DataTransfer();
        transfer.items.add(new File([blob], data.name, { type: blob.type }));
        box.focus(); box.dispatchEvent(new ClipboardEvent('paste', { clipboardData: transfer, bubbles: true, cancelable: true }));
        return { ok: true, note: 'Look again to confirm that the image appeared.' };
      })(${payload})`);
    }
    if (action.action === 'scroll' || (action.action === 'click' && action.ref == null)) {
      const { x, y } = action;
      if (!Number.isInteger(x) || !Number.isInteger(y) || x < 0 || y < 0 || x >= view.clientWidth || y >= view.clientHeight) return { ok: false, error: 'Choose coordinates within the Tripo view.' };
      if (action.action === 'scroll') {
        if (!Number.isFinite(action.dy) || Math.abs(action.dy) > 2000) return { ok: false, error: 'Choose a scroll distance up to 2000.' };
        view.sendInputEvent({ type: 'mouseWheel', x, y, deltaX: 0, deltaY: -action.dy });
        return { ok: true };
      }
      const targetAt = `(() => { const n = document.elementFromPoint(${x}, ${y}); if (!n) return null; const c = n.closest('button,a[href],[role=button],input,textarea') || n; return { label: (c.getAttribute('aria-label') || c.title || c.innerText || '').replace(/\\s+/g, ' ').trim().slice(0, 100), href: c.getAttribute('href') || '', type: c.getAttribute('type') || '', tag: c.tagName }; })()`;
      const target = await view.executeJavaScript(targetAt);
      if (!target || blocked.test(`${target.label} ${target.href} ${target.type}`)) return { ok: false, error: 'This control must be operated by the user.' };
      if (!(await approve(`Click ${target.label ? `“${target.label}”` : `the Tripo canvas at ${x}, ${y}`}?\n\nThis may change your Tripo workspace or spend credits.`))) return { ok: false, error: 'The user denied this action.' };
      if (browser() !== view || JSON.stringify(await view.executeJavaScript(targetAt)) !== JSON.stringify(target)) return { ok: false, error: 'The page changed. Look again.' };
      view.sendInputEvent({ type: 'mouseMove', x, y });
      view.sendInputEvent({ type: 'mouseDown', x, y, button: 'left', clickCount: 1 });
      view.sendInputEvent({ type: 'mouseUp', x, y, button: 'left', clickCount: 1 });
      return { ok: true };
    }
    if (!['click', 'write'].includes(action.action) || !Number.isInteger(action.ref) || action.ref < 1 || action.ref > 80) return { ok: false, error: 'Look again and select a valid control.' };
    const target = await view.executeJavaScript(inspect(action.ref));
    if (!target || blocked.test(`${target.label} ${target.href} ${target.type}`)) return { ok: false, error: 'This control is unavailable or must be operated by the user.' };
    if (action.action === 'write' && (typeof action.text !== 'string' || action.text.length > 4000 || !['input', 'textarea'].includes(target.kind) && target.kind !== 'textbox')) return { ok: false, error: 'Select a text field and provide text up to 4,000 characters.' };
    const description = action.action === 'write' ? `Enter this text in “${target.label || target.kind}”:\n\n${action.text}` : `Click “${target.label || target.kind}”`;
    if (!(await approve(`${description}\n\nThis may change your Tripo workspace or spend credits.`))) return { ok: false, error: 'The user denied this action. Stop and ask what to do next.' };
    if (browser() !== view || JSON.stringify(await view.executeJavaScript(inspect(action.ref))) !== JSON.stringify(target)) return { ok: false, error: 'The page changed. Look again.' };
    const data = JSON.stringify({ ref: action.ref, action: action.action, text: action.text });
    return await view.executeJavaScript(`((data) => {
      const node = document.querySelector('[data-orchard-ref="' + data.ref + '"]');
      if (!node) return { ok: false, error: 'Control no longer exists.' };
      if (data.action === 'click') { node.click(); return { ok: true }; }
      if (node.matches('input,textarea')) {
        const setter = Object.getOwnPropertyDescriptor(node.tagName === 'INPUT' ? HTMLInputElement.prototype : HTMLTextAreaElement.prototype, 'value').set;
        setter.call(node, data.text); node.dispatchEvent(new Event('input', { bubbles: true })); node.dispatchEvent(new Event('change', { bubbles: true }));
      } else if (node.isContentEditable) { node.textContent = data.text; node.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText', data: data.text })); }
      else return { ok: false, error: 'This control is not a text field.' };
      return { ok: true };
    })(${data})`);
  } catch { return { ok: false, error: 'Could not access Tripo. Open the Tripo tab and try again.' }; }
}
