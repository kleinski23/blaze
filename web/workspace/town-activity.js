export const minuteText = minute => `${String(Math.floor(minute / 60)).padStart(2, '0')}:${String(minute % 60).padStart(2, '0')}`;
export const minuteValue = text => /^(?:[01]\d|2[0-3]):[0-5]\d$/.test(text) ? Number(text.slice(0, 2)) * 60 + Number(text.slice(3)) : NaN;

export function activityProblems(activity) {
  if (activity === undefined) return [];
  if (!activity || typeof activity !== 'object' || Array.isArray(activity)) return ['Activity must be an object'];
  const { routes = {}, shops = {} } = activity;
  if (!routes || typeof routes !== 'object' || Array.isArray(routes) || Object.keys(routes).length > 64) return ['Activity holds at most 64 villager routes'];
  const minute = value => Number.isInteger(value) && value >= 0 && value < 1440;
  for (const [person, stops] of Object.entries(routes)) {
    if (!/^[a-z][a-z0-9_-]{0,63}$/.test(person) || !Array.isArray(stops) || !stops.length || stops.length > 16) return ['Each villager route needs 1–16 timed stops'];
    for (const [i, stop] of stops.entries()) {
      if (!minute(stop?.minute) || i && stop.minute <= stops[i - 1].minute) return ['Route times must be distinct and in daily order'];
      if (!Array.isArray(stop.at) || stop.at.length !== 2 || !stop.at.every(Number.isFinite) || stop.at[0] < -140 || stop.at[0] > 28 || stop.at[1] < -46 || stop.at[1] > 58) return ['Route stops must be inside the current world'];
    }
  }
  if (!shops || typeof shops !== 'object' || Array.isArray(shops)) return ['Shop hours must be an object'];
  for (const [shop, hours] of Object.entries(shops)) {
    if (!['stand', 'greenhouse'].includes(shop) || !minute(hours?.open) || !minute(hours?.close) || hours.open === hours.close) return ['Shop hours need different opening and closing times'];
  }
  return [];
}

export function wireActivity({ editor, people, say, prepare, showRoute }) {
  const $ = id => document.getElementById(id);
  const panel = $('town-activity'), person = $('town-route-person'), shop = $('town-hours-shop');
  let pending;
  for (const look of people.filter(look => !look.captain)) {
    const option = document.createElement('option'); option.value = look.id; option.textContent = look.name; person.append(option);
  }
  const current = () => JSON.parse(JSON.stringify(editor.town.activity ?? { routes: {}, shops: {} }));
  function keep(activity) {
    const errors = activityProblems(activity);
    if (errors.length) { say(errors[0]); return false; }
    editor.setActivity(activity); return true;
  }
  function render() {
    const activity = current(), stops = activity.routes?.[person.value] ?? [];
    if (panel.contains(document.activeElement) && document.activeElement.matches('input')) { showRoute(panel.hidden ? [] : stops); return; }
    const list = $('town-route-stops'); list.replaceChildren();
    for (const [index, stop] of stops.entries()) {
      let rowMinute = stop.minute;
      const row = document.createElement('div'); row.className = 'town-stop';
      for (const [label, key, value] of [['Time', 'minute', minuteText(stop.minute)], ['X', 0, stop.at[0]], ['Z', 1, stop.at[1]]]) {
        const field = document.createElement('label'); field.textContent = label;
        const input = document.createElement('input'); input.type = key === 'minute' ? 'time' : 'number'; input.step = key === 'minute' ? '60' : '0.25'; input.value = value;
        input.addEventListener('change', () => {
          const next = current(); const entry = next.routes[person.value].find(stop => stop.minute === rowMinute);
          if (key === 'minute') entry.minute = minuteValue(input.value); else entry.at[key] = Number(input.value);
          next.routes[person.value].sort((a,b) => a.minute - b.minute); if (keep(next)) rowMinute = entry.minute;
        });
        field.append(input); row.append(field);
      }
      const remove = document.createElement('button'); remove.type = 'button'; remove.className = 'button'; remove.textContent = 'Remove'; remove.setAttribute('aria-label', `Remove ${minuteText(stop.minute)} stop`);
      remove.addEventListener('click', () => { const next = current(); next.routes[person.value] = next.routes[person.value].filter(stop => stop.minute !== rowMinute); if (!next.routes[person.value].length) delete next.routes[person.value]; keep(next); });
      row.append(remove); list.append(row);
    }
    if (!stops.length) { const empty = document.createElement('p'); empty.textContent = 'No timed stops'; list.append(empty); }
    const hours = activity.shops?.[shop.value];
    $('town-hours-open').value = minuteText(hours?.open ?? 540); $('town-hours-close').value = minuteText(hours?.close ?? 1080);
    $('town-hours-state').textContent = hours ? 'Scheduled' : 'Open all day';
    showRoute(panel.hidden ? [] : stops);
  }
  $('town-activity-toggle').addEventListener('click', () => { panel.hidden = !panel.hidden; pending = undefined; render(); });
  person.addEventListener('change', () => { pending = undefined; render(); }); shop.addEventListener('change', render);
  $('town-route-add').addEventListener('click', () => {
    const minute = minuteValue($('town-route-time').value);
    const stops = current().routes?.[person.value] ?? [];
    if (!Number.isInteger(minute) || minute < 0 || minute >= 1440 || stops.length >= 16 || stops.some(stop => stop.minute === minute)) return say('Choose a new time; a route holds up to 16 stops.');
    prepare(); pending = { person: person.value, minute }; say('Click the ground for this stop. Escape cancels.');
  });
  $('town-hours-save').addEventListener('click', () => { const next = current(); next.shops ??= {}; next.shops[shop.value] = { open: minuteValue($('town-hours-open').value), close: minuteValue($('town-hours-close').value) }; keep(next); });
  $('town-hours-clear').addEventListener('click', () => { const next = current(); delete next.shops?.[shop.value]; keep(next); });
  panel.addEventListener('focusout', () => { setTimeout(() => { if (!panel.contains(document.activeElement)) render(); }, 0); });
  render();
  return {
    render,
    cancel() { pending = undefined; },
    pick(point) {
      if (!pending) return false;
      if (!point) return true;
      const next = current(); next.routes ??= {}; next.routes[pending.person] ??= [];
      next.routes[pending.person].push({ minute: pending.minute, at: [point.x, point.z].map(value => Math.round(value * 4) / 4) });
      next.routes[pending.person].sort((a,b) => a.minute - b.minute);
      if (keep(next)) { pending = undefined; say('Timed stop added.'); }
      return true;
    },
  };
}
