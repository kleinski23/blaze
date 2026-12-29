// The breeding table, close up. The game owns what is on it and sends that as `data-state`; this
// lays it out over the rendered table, and moves the brush, the bell and the cloth.
// The pictures and where things are in them come from scripts/render-breeding-table.py.
const ART = "assets/farm/breeding/";
const KINDS = ["kelp", "shell", "egg", "flowers", "glass"];
const RARITY = ["", "Uncommon", "Rare", "Epic", "Legendary"];
const UNDER_BELL = 0.7, UNCOVERED = 0.95, ON_SHELF = 0.26;

export function setupBench(bench, controls, canvas) {
  const make = (tag, name, parent, attributes = {}) => {
    const made = document.createElement(tag);
    if (name) made.className = name;
    for (const [key, value] of Object.entries(attributes)) made.setAttribute(key, value);
    parent?.append(made);
    return made;
  };
  const button = (name, parent, label) => make("button", name, parent, { type: "button", ...(label && { "aria-label": label }) });
  const image = (name, parent, src) => make("img", name, parent, { alt: "", draggable: "false", ...(src && { src }) });
  const send = command => { controls.dataset.command = command; };

  let made, layouts, pieces, kind, state, open = false, before = null, moving = [];
  const still = () => controls.closest("#farm-ui")?.dataset.calm === "true" || matchMedia("(prefers-reduced-motion: reduce)").matches;

  function build() {
    const table = make("div", "table", bench);
    const ground = image("ground", table);
    const shelf = Array.from({ length: 11 }, () => image("plant", table));
    const held = [0, 1].map(() => make("i", "part", table));
    const filled = KINDS.map(() => make("i", "part", table));
    const pots = [0, 1].map(() => image("plant", table));
    const light = make("i", "light", table);
    const grown = image("plant", table);
    const bell = image("bell", table, `${ART}bell.webp`);
    const cloth = image("cloth", table, `${ART}cloth.webp`);
    const brush = image("brush", table, `${ART}brush.webp`);
    const dust = make("div", "dust", table);
    const potAt = [0, 1].map(i => button("spot", table));
    const boxAt = KINDS.map(() => {
      const spot = button("spot box", table);
      make("span", "tag", spot);
      make("b", "", spot);
      return spot;
    });
    const dishAt = [0, 1].map(() => button("spot", table));
    const bellAt = button("spot", table);
    const tray = make("div", "tray", bench);
    const seeds = make("div", "seeds", tray, { role: "group", "aria-label": "Seeds" });
    const result = make("div", "result", tray, { role: "status" });
    const act = button("act", tray);
    const said = make("p", "said", bench, { role: "status" });
    const shut = button("shut", bench, "Leave the table");
    shut.textContent = "×";
    shut.addEventListener("click", () => send("lab-close"));
    act.addEventListener("click", () => send("lab-breed"));
    bellAt.addEventListener("click", () => send("lab-breed"));
    potAt.forEach((spot, i) => spot.addEventListener("click", () => state.pots[i] !== null && send(`lab-pot-${i}`)));
    dishAt.forEach((spot, i) => spot.addEventListener("click", () => state.dishes[i] !== null && send(`lab-dish-${i}`)));
    boxAt.forEach((spot, i) => drag(spot, () => filled[i], () => send(`lab-mix-${i}`), dishAt, () => {
      if (!state.dishes.includes(i)) send(`lab-mix-${i}`);
    }));
    // The bred ones come first.
    const packets = [];
    const order = state.strains.map((strain, i) => i).sort((a, b) => (state.strains[b][2] > 0) - (state.strains[a][2] > 0));
    for (const i of order) {
      const [, name, , art] = state.strains[i];
      const packet = button("packet", seeds);
      const picture = image("", packet, `assets/farm/items/kush-rarity/r0${art[1] + 1}-c0${art[0] + 1}.png`);
      make("b", "", packet);
      make("span", "", packet).textContent = name;
      drag(packet, () => picture, () => send(`lab-seed-${i}`), potAt, pot => send(`lab-put-${pot}-${i}`));
      packets[i] = packet;
    }
    // A wheel over the packets runs along them.
    seeds.addEventListener("wheel", event => {
      if (event.deltaY) { seeds.scrollLeft += event.deltaY; event.preventDefault(); }
    }, { passive: false });
    return { table, ground, shelf, held, filled, pots, light, grown, bell, cloth, brush, dust, potAt, boxAt, dishAt, bellAt, tray, seeds, result, act, said, packets };
  }

  // Tapped, or picked up and dropped on one of `targets`.
  function drag(source, picture, tapped, targets, dropped) {
    let from, ghost, over;
    const stop = () => {
      ghost?.remove();
      over?.classList.remove("over");
      from = ghost = over = undefined;
    };
    source.addEventListener("pointerdown", event => {
      if (event.button || source.getAttribute("aria-disabled") === "true") return;
      from = event;
      // Held from the start, as a quick mouse is off it before its next move.
      if (event.pointerType !== "touch") source.setPointerCapture(event.pointerId);
    });
    source.addEventListener("pointermove", event => {
      if (!from || event.pointerId !== from.pointerId) return;
      if (!ghost) {
        const [x, y] = [event.clientX - from.clientX, event.clientY - from.clientY];
        if (Math.hypot(x, y) < 8 || (event.pointerType === "touch" && Math.abs(x) > Math.abs(y))) return;
        const size = picture().getBoundingClientRect();
        ghost = picture().cloneNode();
        ghost.className = `${ghost.className} ghost`;
        Object.assign(ghost.style, { width: `${size.width}px`, height: `${size.height}px` });
        bench.append(ghost);
        source.setPointerCapture(event.pointerId);
      }
      ghost.style.left = `${event.clientX}px`;
      ghost.style.top = `${event.clientY}px`;
      const under = targets.find(target => {
        const box = target.getBoundingClientRect();
        return event.clientX >= box.left && event.clientX <= box.right && event.clientY >= box.top && event.clientY <= box.bottom;
      });
      if (under !== over) {
        over?.classList.remove("over");
        under?.classList.add("over");
        over = under;
      }
    });
    source.addEventListener("pointerup", () => {
      if (ghost) {
        if (over) dropped(targets.indexOf(over));
        // The click that follows is the end of the drag.
        const swallow = event => event.stopImmediatePropagation();
        source.addEventListener("click", swallow, { capture: true });
        setTimeout(() => source.removeEventListener("click", swallow, { capture: true }), 0);
      }
      stop();
    });
    source.addEventListener("pointercancel", stop);
    source.addEventListener("click", () => { if (source.getAttribute("aria-disabled") !== "true") tapped(); });
  }

  const share = value => `${value * 100}%`;
  function box(element, [left, top, right, bottom]) {
    Object.assign(element.style, { left: share(left), top: share(top), width: share(right - left), height: share(bottom - top) });
  }
  // Stands a piece with its foot at a spot on the table.
  function stand(element, name, [x, y, metre], size = 1) {
    const [across, shape, footX, footY] = pieces[name];
    const [wide, high] = layouts[kind].size;
    const width = across * metre * size, height = width * wide / high / shape;
    box(element, [x - footX * width, y - footY * height, x + (1 - footX) * width, y + (1 - footY) * height]);
    element.style.transformOrigin = `${share(footX)} ${share(footY)}`;
  }
  // Shows the part of a picture that belongs in `at`, when the whole picture covers `whole`.
  function part(element, picture, at, whole) {
    box(element, at);
    const [wide, high] = [whole[2] - whole[0], whole[3] - whole[1]];
    const [across, down] = [at[2] - at[0], at[3] - at[1]];
    element.style.backgroundImage = `url("${ART}${picture}.webp")`;
    element.style.backgroundSize = `${share(wide / across)} ${share(high / down)}`;
    element.style.backgroundPosition = `${share(wide > across ? (at[0] - whole[0]) / (wide - across) : 0)} ${share(high > down ? (at[1] - whole[1]) / (high - down) : 0)}`;
  }
  const plant = (element, strain, spot, size) => {
    element.hidden = strain === null || strain === undefined;
    if (element.hidden) return;
    const name = state.strains[strain][0];
    if (element.dataset.name !== name) {
      element.dataset.name = name;
      element.src = `${ART}${name}.webp`;
    }
    stand(element, name, spot, size);
  };

  // The picture fills the window, with the table above the tray.
  function arrange() {
    const [across, down] = [bench.clientWidth, bench.clientHeight];
    if (!across || !layouts) return;
    kind = across / down < 0.85 ? "tall" : "wide";
    const { size: [wide, high], safe } = layouts[kind];
    const scale = Math.max(across / wide, down / high);
    const [width, height] = [wide * scale, high * scale];
    const free = down - made.tray.offsetHeight;
    const middle = (safe[1] + safe[3]) / 2 * height;
    const top = Math.min(0, Math.max(down - height, free / 2 - middle));
    Object.assign(made.table.style, { width: `${width}px`, height: `${height}px`, left: `${(across - width) / 2}px`, top: `${top}px` });
    const picture = `${ART}${kind}.webp`;
    if (made.ground.getAttribute("src") !== picture) made.ground.src = picture;
    bench.dataset.kind = kind;
  }

  function draw() {
    const at = layouts[kind];
    const { phase, strains, extras, pots, dishes, shown } = state;
    const rares = strains.map((strain, i) => [i, strain]).filter(([, strain]) => strain[2] > 0);
    rares.forEach(([i, strain], n) => plant(made.shelf[n], strain[5] ? i : null, at.shelf[n], ON_SHELF));
    pots.forEach((strain, i) => {
      plant(made.pots[i], phase === "shown" ? null : strain, at.pots[i], 1);
      box(made.potAt[i], at.potAt[i]);
      made.potAt[i].setAttribute("aria-label", strain === null ? `Pot ${i + 1}, empty` : `Take out ${strains[strain][1]}`);
      made.potAt[i].disabled = phase !== "open";
    });
    dishes.forEach((extra, i) => {
      made.held[i].hidden = extra === null;
      if (extra !== null) part(made.held[i], `${kind}-${KINDS[extra]}`, at.dishes[i], at.held);
      box(made.dishAt[i], at.dishes[i]);
      made.dishAt[i].setAttribute("aria-label", extra === null ? `Dish ${i + 1}, empty` : `Take out ${extras[extra][0]}`);
      made.dishAt[i].disabled = phase !== "open";
    });
    extras.forEach(([name, does, stock], i) => {
      // What is in a dish is no longer in its box.
      const left = stock - (dishes.includes(i) ? 1 : 0);
      made.filled[i].hidden = left <= 0;
      part(made.filled[i], `${kind}-boxes`, at.boxes[i], at.full);
      const spot = made.boxAt[i];
      box(spot, at.boxes[i]);
      spot.setAttribute("aria-label", `${name}, ${does}, ${left} left`);
      spot.setAttribute("aria-disabled", stock === 0 || phase === "waiting" || phase === "ready");
      spot.setAttribute("aria-pressed", dishes.includes(i));
      spot.children[0].textContent = does;
      spot.children[1].textContent = left;
    });
    strains.forEach(([, name, rarity, , stock], i) => {
      const packet = made.packets[i];
      const left = stock - (phase === "open" && pots.includes(i) ? 1 : 0);
      packet.hidden = stock === 0;
      packet.dataset.rarity = rarity;
      packet.setAttribute("aria-pressed", phase === "open" && pots.includes(i));
      packet.setAttribute("aria-label", `${name} seeds, ${left} left`);
      packet.children[1].textContent = left;
    });
    const covered = phase === "waiting" || phase === "ready";
    box(made.bellAt, at.standAt);
    made.bellAt.hidden = phase !== "ready";
    made.bellAt.setAttribute("aria-label", "Lift the bell");
    stand(made.bell, "bell", at.stand);
    stand(made.cloth, "cloth", at.stand);
    made.bell.hidden = phase === "shown";
    made.cloth.hidden = !covered;
    if (covered) {
      made.grown.hidden = false;
      made.grown.dataset.name = "sprout";
      made.grown.src = `${ART}sprout.webp`;
      stand(made.grown, "sprout", at.stand, 1.4);
    } else {
      plant(made.grown, shown?.crop ?? null, at.stand, UNCOVERED);
    }
    stand(made.brush, "brush", at.brush);
    made.brush.hidden = kind === "tall";
    box(made.light, [at.stand[0] - 0.28 * at.stand[2], at.standAt[1] - 0.04, at.stand[0] + 0.28 * at.stand[2], at.standAt[3] + 0.02]);
    const tone = phase === "ready" ? state.light : phase === "shown" ? (shown.rare ? strains[shown.crop][2] : 0) : state.hint;
    made.light.dataset.rarity = tone;
    made.light.hidden = phase === "waiting" || (phase === "open" && !state.hint) || (phase === "shown" && !shown.rare);
    bench.dataset.phase = phase;

    made.seeds.hidden = phase !== "open";
    made.result.hidden = phase !== "shown";
    if (shown) showResult(shown);
    const chance = state.chance;
    made.act.dataset.rarity = phase === "open" ? state.hint : 0;
    made.act.disabled = phase === "waiting" || (phase === "open" && chance === null);
    made.act.replaceChildren({ open: "Breed", waiting: "Ready tomorrow", ready: "Lift the bell", shown: "Breed again" }[phase]);
    if (phase === "open" && chance !== null) make("b", "", made.act).textContent = `${chance}%`;
    made.act.setAttribute("aria-label", phase === "open" && chance !== null
      ? `Breed, ${chance}% chance of a rare strain${state.hint ? `, this pair favours one that is ${RARITY[state.hint]}` : ""}` : made.act.textContent);
  }

  function showResult({ crop, parents, seeds, rare, first, stronger, line }) {
    made.result.replaceChildren();
    for (const strain of rare ? [crop] : parents) {
      const [, , , art] = state.strains[strain];
      const packet = make("span", "won", made.result);
      image("", packet, `assets/farm/items/kush-rarity/r0${art[1] + 1}-c0${art[0] + 1}.png`);
      make("b", "", packet).textContent = `×${seeds}`;
    }
    const words = make("div", "", made.result);
    const [, name, rarity] = state.strains[crop];
    make("strong", "", words).textContent = rare || stronger ? name : parents.map(strain => state.strains[strain][1]).join(" and ");
    const note = make("span", "", words);
    note.textContent = rare ? `${RARITY[rarity]}${first ? " · New strain" : ""}` : stronger ? line : "Seeds";
    if (rare) note.dataset.rarity = rarity;
  }

  // ---- Moving things. Everything is drawn as it ends up; these only lead up to that.

  function play(element, frames, options) {
    const animation = element.animate(frames, { fill: "backwards", easing: "ease-in-out", ...options });
    moving.push(animation);
    return animation;
  }
  function finish() {
    for (const animation of moving) if (animation.playState === "running") animation.finish();
    moving = [];
  }
  const middle = spot => [spot[0] * made.table.clientWidth, spot[1] * made.table.clientHeight];
  function motes(from, to, count, delay, spread, tone = "") {
    for (let i = 0; i < count; i += 1) {
      const mote = make("i", "", made.dust);
      if (tone) mote.dataset.rarity = tone;
      const turn = Math.random() * Math.PI * 2, far = spread * (0.35 + Math.random() * 0.65);
      const at = (point, x = 0, y = 0) => `translate(${point[0] + x}px, ${point[1] + y}px)`;
      const [x, y] = [Math.cos(turn) * far, Math.sin(turn) * far];
      const frames = to
        ? [{ transform: at(from, x * 0.3, y * 0.3), opacity: 0 }, { transform: at(from, x, y - 20), opacity: 1, offset: 0.35 }, { transform: at(to, x * 0.25, y * 0.25), opacity: 0 }]
        : [{ transform: at(from), opacity: 0 }, { transform: at(from, x, y - spread * 0.35), opacity: 1, offset: 0.45, easing: "ease-in" }, { transform: at(from, x * 1.2, y + spread * 0.5), opacity: 0 }];
      play(mote, frames, { duration: 900 + Math.random() * 600, delay: delay + Math.random() * 250, easing: "ease-out" })
        .addEventListener("finish", () => mote.remove());
    }
  }

  function bred() {
    const at = layouts[kind];
    const heads = at.pots.map(([x, y, metre]) => middle([x, y - 0.26 * metre * at.size[0] / at.size[1]]));
    const bed = middle(at.stand);
    const rest = middle(at.brush);
    const shift = ([x, y], tilt) => `translate(${x - rest[0]}px, ${y - rest[1]}px) rotate(${tilt}deg)`;
    made.brush.hidden = false;
    const sweep = play(made.brush, [
      { transform: "none" },
      { transform: shift(heads[0], 24), offset: 0.2 },
      { transform: shift([heads[0][0] + 14, heads[0][1] + 16], 10), offset: 0.28 },
      { transform: shift([heads[0][0] - 6, heads[0][1] + 4], 28), offset: 0.36 },
      { transform: shift(heads[1], 18), offset: 0.58 },
      { transform: shift([heads[1][0] + 12, heads[1][1] + 16], 6), offset: 0.66 },
      { transform: shift([bed[0], bed[1] - 30], 30), offset: 0.82 },
      { transform: "none" },
    ], { duration: 1900 });
    sweep.addEventListener("finish", () => { made.brush.hidden = kind === "tall"; });
    motes(heads[0], bed, 16, 480, 46);
    motes(heads[1], bed, 16, 1080, 46);
    const lifted = "translateY(-46%)";
    play(made.bell, [{ transform: "none" }, { transform: lifted, offset: 0.14 }, { transform: lifted, offset: 0.78 }, { transform: "none" }], { duration: 2350 });
    play(made.grown, [{ transform: "scale(0)" }, { transform: "scale(1.18)", offset: 0.7 }, { transform: "none" }], { duration: 420, delay: 1500 });
    play(made.cloth, [{ transform: "translateY(-55%) scale(1.08, .9)", opacity: 0 }, { opacity: 1, offset: 0.35 }, { transform: "translateY(2%) scale(1.03, .97)", offset: 0.8 }, { transform: "none", opacity: 1 }], { duration: 620, delay: 2350 });
    play(made.act, [{ opacity: 0 }, { opacity: 0, offset: 0.9 }, { opacity: 1 }], { duration: 3000 });
  }

  function uncovered(shown) {
    const at = layouts[kind];
    const tone = shown.rare ? state.strains[shown.crop][2] : 0;
    const bed = middle([at.stand[0], at.stand[1] - 0.2 * at.stand[2] * at.size[0] / at.size[1]]);
    // A rare one keeps the bell shaking a moment longer.
    const wait = shown.rare ? 650 : 120;
    made.cloth.hidden = made.bell.hidden = false;
    const gone = element => () => { element.hidden = state.phase === "shown"; };
    if (shown.rare) {
      play(made.cloth, [0, -1.6, 1.8, -2, 2.2, -1.4, 0].map(turn => ({ transform: `rotate(${turn}deg)` })), { duration: wait, fill: "none" });
    }
    play(made.cloth, [{ transform: "none", opacity: 1 }, { transform: "translate(12%, -46%) rotate(9deg)", opacity: 1, offset: 0.55 }, { transform: "translate(60%, -78%) rotate(24deg)", opacity: 0 }], { duration: 620, delay: wait, fill: "forwards" })
      .addEventListener("finish", event => { gone(made.cloth)(); event.target.cancel(); });
    play(made.bell, [{ transform: "none", opacity: 1 }, { transform: "translateY(-52%)", opacity: 1, offset: 0.6 }, { transform: "translateY(-95%)", opacity: 0 }], { duration: 640, delay: wait + 260, fill: "forwards" })
      .addEventListener("finish", event => { gone(made.bell)(); event.target.cancel(); });
    play(made.grown, [{ transform: "scale(0)" }, { transform: "scale(1.16, 1.1)", offset: 0.55 }, { transform: "scale(.96, .98)", offset: 0.78 }, { transform: "none" }], { duration: 620, delay: wait + 420 });
    motes(bed, null, shown.rare ? 22 + tone * 12 : 10, wait + 520, shown.rare ? 120 + tone * 45 : 80, String(tone || ""));
    if (shown.first) {
      const place = state.strains.filter(strain => strain[2] > 0).indexOf(state.strains[shown.crop]);
      play(made.shelf[place], [{ transform: "scale(0)" }, { transform: "scale(1.3)", offset: 0.6 }, { transform: "none" }], { duration: 500, delay: wait + 1150 });
      motes(middle(at.shelf[place]), null, 10, wait + 1250, 40, String(tone));
    }
    play(made.result, [{ opacity: 0, transform: "translateY(12px)" }, { opacity: 1, transform: "none" }], { duration: 250, delay: wait + 900 });
    play(made.act, [{ opacity: 0 }, { opacity: 1 }], { duration: 250, delay: wait + 1000 });
  }

  function say(last) {
    // Without a mouse to point at the box, what was just mixed in says what it does.
    const added = state.dishes.find((extra, i) => extra !== null && extra !== last?.dishes[i]);
    const line = state.phase === "open" && last?.phase === "open" && added !== undefined && !state.said && !matchMedia("(hover: hover)").matches
      ? state.extras[added].slice(0, 2).join(" · ")
      // The tray already tells what came up.
      : state.phase === "shown" ? "" : state.said;
    if (made.said.textContent !== line) {
      made.said.textContent = line;
      if (line && !still()) made.said.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 180 });
    }
  }

  async function update() {
    const next = bench.dataset.state;
    if (bench.hidden || !next) return;
    state = JSON.parse(next);
    if (!layouts) {
      if (made) return;
      made = build();
      try {
        const read = async name => {
          const answer = await fetch(`${ART}${name}.json`);
          if (!answer.ok) throw new Error(`${name}: ${answer.status}`);
          return answer.json();
        };
        const [wide, tall, all] = await Promise.all(["wide", "tall", "pieces"].map(read));
        layouts = { wide, tall };
        pieces = all;
      } catch {
        // Built afresh the next time the table is opened.
        bench.replaceChildren();
        made = undefined;
        send("lab-close");
        controls.querySelector("#farm-message").textContent = "The table could not be loaded. Check your connection and try again.";
        return;
      }
      if (bench.hidden) return;
    }
    const last = before;
    before = state;
    finish();
    arrange();
    draw();
    // The tray changes height with what is in it.
    arrange();
    // A button that has just gone or been turned off does not keep the keys.
    if (!bench.contains(document.activeElement) || document.activeElement.disabled || !document.activeElement.getClientRects().length) bench.focus({ preventScroll: true });
    say(last);
    if (last && !still()) {
      if (last.phase === "open" && state.phase === "waiting") bred();
      else if (last.phase === "ready" && state.phase === "shown") uncovered(state.shown);
      else if (state.phase === "open") {
        state.pots.forEach((strain, i) => {
          if (strain !== null && strain !== last.pots[i]) play(made.pots[i], [{ transform: "scale(0)" }, { transform: "scale(1.1)", offset: 0.65 }, { transform: "none" }], { duration: 250 });
        });
        state.dishes.forEach((extra, i) => {
          if (extra !== null && extra !== last.dishes[i]) play(made.held[i], [{ transform: "translateY(-30%)", opacity: 0 }, { transform: "none", opacity: 1 }], { duration: 200 });
        });
      }
    }
  }

  new MutationObserver(update).observe(bench, { attributes: true, attributeFilter: ["data-state"] });
  new MutationObserver(() => {
    if (open !== bench.hidden) return;
    open = !bench.hidden;
    // The top layer, so the bar it sits in cannot box it in.
    bench.togglePopover(open);
    if (open) {
      update();
      bench.focus({ preventScroll: true });
    } else {
      finish();
      before = null;
      canvas.focus({ preventScroll: true });
    }
  }).observe(bench, { attributes: true, attributeFilter: ["hidden"] });
  new ResizeObserver(() => {
    if (!open || !state || !layouts) return;
    finish();
    arrange();
    draw();
    arrange();
  }).observe(bench);
  // A press while things move brings them to their end.
  bench.addEventListener("pointerdown", () => { if (moving.some(animation => animation.playState === "running")) finish(); }, { capture: true });
  // Caught before the game's own keys, wherever the focus is.
  document.addEventListener("keydown", event => {
    if (!open) return;
    event.stopPropagation();
    if (event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
    if (event.code === "Escape") { event.preventDefault(); send("lab-close"); }
    else if (event.code === "KeyF" && state?.phase !== "waiting") send("lab-breed");
    else if (/^Digit[1-5]$/.test(event.code)) send(`lab-mix-${event.code.at(-1) - 1}`);
  }, { capture: true });
}
