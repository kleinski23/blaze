// Football by touch: a stick under the left thumb and buttons under the right one. What they do is
// left on #football-ui for src/football/controls.rs, which takes it with every frame.
const REACH = 46;
const DEAD = 0.18;
// How long after the last touch the controls come back out of the way they went.
const REST = 700;

export function setupFootballTouch(football) {
  const layer = football.querySelector(".fb-touch");
  const zone = layer.querySelector(".fb-stick");
  const knob = zone.querySelector("i");
  const held = new Map();
  let thumb = null;
  let rest = 0;

  const byTouch = (yes) => football.toggleAttribute("data-touch", yes);
  byTouch(matchMedia("(pointer: coarse)").matches);
  addEventListener("pointerdown", (event) => { if (event.pointerType === "touch") byTouch(true); }, true);
  addEventListener("keydown", () => { if (!football.hidden) byTouch(false); }, true);

  const use = () => {
    clearTimeout(rest);
    if (thumb || held.size) football.toggleAttribute("data-using", true);
    else rest = setTimeout(() => football.toggleAttribute("data-using", false), REST);
  };
  const tell = () => {
    football.dataset.held = [...held.values()].join(" ");
    use();
  };
  const steer = (x, y) => {
    const far = Math.hypot(x, y);
    const short = Math.min(1, REACH / (far || 1));
    knob.style.translate = `${x * short}px ${y * short}px`;
    knob.style.rotate = `${x * short * 2.2}deg`;
    const push = far / REACH < DEAD ? 0 : short / REACH;
    football.dataset.stick = `${(x * push).toFixed(3)} ${(y * push).toFixed(3)}`;
  };
  const letGo = () => {
    thumb = null;
    zone.classList.remove("held");
    zone.style.removeProperty("--x");
    zone.style.removeProperty("--y");
    steer(0, 0);
    use();
  };

  // The stick comes to wherever the thumb lands.
  zone.addEventListener("pointerdown", (event) => {
    event.preventDefault();
    if (thumb || event.button !== 0) return;
    const box = zone.getBoundingClientRect();
    thumb = { id: event.pointerId, x: event.clientX, y: event.clientY };
    zone.setPointerCapture(event.pointerId);
    zone.classList.add("held");
    zone.style.setProperty("--x", `${event.clientX - box.left}px`);
    zone.style.setProperty("--y", `${event.clientY - box.top}px`);
    steer(0, 0);
    use();
  });
  zone.addEventListener("pointermove", (event) => {
    if (event.pointerId === thumb?.id) steer(event.clientX - thumb.x, event.clientY - thumb.y);
  });
  for (const type of ["pointerup", "pointercancel", "lostpointercapture"]) {
    zone.addEventListener(type, (event) => { if (event.pointerId === thumb?.id) letGo(); });
  }

  for (const button of layer.querySelectorAll("[data-act]")) {
    const { act } = button.dataset;
    button.addEventListener("pointerdown", (event) => {
      event.preventDefault();
      if (event.button !== 0) return;
      button.setPointerCapture(event.pointerId);
      button.classList.add("held");
      held.set(event.pointerId, act);
      // One let go before the game has looked still counts.
      football.dataset.tapped = `${football.dataset.tapped ?? ""} ${act}`;
      tell();
    });
    // The thumb on a shot slides over to what bends it or takes the spin off.
    if (act === "shoot") {
      button.addEventListener("pointermove", (event) => {
        if (!held.has(event.pointerId) || football.dataset.doing !== "aim") return;
        const over = document.elementFromPoint(event.clientX, event.clientY)?.closest("[data-act]");
        const also = over && ["lob", "trick"].includes(over.dataset.act) ? ` ${over.dataset.act}` : "";
        held.set(event.pointerId, act + also);
        tell();
      });
    }
    for (const type of ["pointerup", "pointercancel", "lostpointercapture"]) {
      button.addEventListener(type, (event) => {
        held.delete(event.pointerId);
        button.classList.remove("held");
        tell();
      });
    }
  }
  layer.addEventListener("contextmenu", (event) => event.preventDefault());
  addEventListener("blur", () => {
    held.clear();
    for (const button of layer.querySelectorAll(".held")) button.classList.remove("held");
    tell();
    letGo();
  });
}
