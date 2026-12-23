// Lets the farm stand still while a panel covers it, as the browser itself does for a hidden tab.
// On a modest graphics chip one frame of the farm can take longer than twenty of the panel's.
const request = window.requestAnimationFrame.bind(window);
const cancel = window.cancelAnimationFrame.bind(window);
/** The farm's requests for a frame while it rests. */
let held = null;
let last = 0;

/** A frame for the panel itself, which never waits. */
export { request as panelFrame, cancel as cancelPanelFrame };

export function restFarm() {
  if (held) return;
  held = new Map();
  window.requestAnimationFrame = draw => {
    // Below nought, where the browser's own numbers never go.
    last -= 1;
    held.set(last, draw);
    return last;
  };
  window.cancelAnimationFrame = id => { if (!held.delete(id)) cancel(id); };
}

export function wakeFarm() {
  if (!held) return;
  const waiting = held;
  held = null;
  window.requestAnimationFrame = request;
  // A request made while resting may still be called off before its frame comes.
  const moved = new Map();
  for (const [id, draw] of waiting) moved.set(id, request(time => { moved.delete(id); draw(time); }));
  window.cancelAnimationFrame = id => { cancel(moved.get(id) ?? id); moved.delete(id); };
}
