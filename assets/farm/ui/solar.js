// The engine owns circuit state. This panel only selects build pieces and explains it.
export function setupSolar(builder, stock, selectedTab) {
  const panel = builder.querySelector("#farm-solar-status");
  // Floating workshops belong to the HUD root: the toolbar's translated layout
  // otherwise becomes their fixed-position containing block and clips controls.
  const hud = builder.closest("#farm-ui");
  hud.append(panel);
  const lab = hud.querySelector("#farm-lab");
  if (lab) hud.append(lab);
  const setup = panel.querySelector(".solar-setup");
  const summary = panel.querySelector(".solar-summary");
  const warning = panel.querySelector(".solar-warning");
  const details = panel.querySelector("details");
  const list = panel.querySelector(".solar-circuits");
  const cards = new Map();
  const steps = [...panel.querySelectorAll("[data-solar-piece]")];
  const findPiece = (key) => [...stock.children].find((piece) => piece.dataset.picture === key);
  panel.addEventListener("click", (event) => {
    const button = event.target.closest("[data-solar-piece]");
    if (button) findPiece(button.dataset.solarPiece)?.click();
  });
  const setText = (node, text) => { if (node.textContent !== text) node.textContent = text; };
  function refresh() {
    const chosen = stock.querySelector("[aria-pressed=true] img");
    const solarLamp = selectedTab() === "lights" && chosen?.src.endsWith("/solar-path-light.webp");
    panel.hidden = builder.hidden || (selectedTab() !== "solar" && !solarLamp);
    setText(setup, builder.dataset.solarStatus ?? "Place a panel, controller and battery to start.");
    setText(summary, builder.dataset.solarEnergy ?? "");
    let report;
    try { report = JSON.parse(builder.dataset.solarReport ?? "null"); } catch { /* Engine not ready. */ }
    report ??= { stage: Number.parseInt(builder.dataset.solarStatus, 10) || 1, circuits: [], unconnected_banks: 0 };
    for (const button of steps) {
      const piece = findPiece(button.dataset.solarPiece);
      button.disabled = !piece;
      if (piece) button.title = `Select ${piece.getAttribute("aria-label")}`;
      const step = Number(button.dataset.solarStep);
      if (step) {
        button.toggleAttribute("data-complete", report.stage > step);
        if (report.stage === step) button.setAttribute("aria-current", "step");
        else button.removeAttribute("aria-current");
      }
    }
    const unconnected = Number(report.unconnected_banks) || 0;
    const panels = Number(report.unconnected_panels) || 0;
    warning.hidden = unconnected + panels === 0;
    setText(warning, [
      unconnected ? `${unconnected} battery ${unconnected === 1 ? "bank needs" : "banks need"} a controller beside it.` : "",
      panels ? `${panels} ${panels === 1 ? "panel is" : "panels are"} not in a complete kit yet.` : "",
    ].filter(Boolean).join(" "));
    const circuits = Array.isArray(report.circuits) ? report.circuits : [];
    details.hidden = circuits.length === 0;
    setText(panel.querySelector(".solar-count"), `Power status · ${circuits.length} ${circuits.length === 1 ? "circuit" : "circuits"}`);
    const wanted = new Set();
    for (const [index, circuit] of circuits.entries()) {
      const key = String(circuit.id);
      wanted.add(key);
      let card = cards.get(key);
      if (!card) {
        card = document.createElement("article");
        const heading = document.createElement("b");
        const state = document.createElement("span");
        const meter = document.createElement("meter");
        const values = document.createElement("p");
        const hint = document.createElement("p");
        state.className = "solar-state";
        values.className = "solar-values";
        hint.className = "solar-hint";
        meter.min = 0; meter.max = 100;
        card.append(heading, state, meter, values, hint);
        card.parts = { heading, state, meter, values, hint };
        cards.set(key, card);
        list.append(card);
      }
      const { heading, state, meter, values, hint } = card.parts;
      const name = `Circuit ${index + 1}`;
      setText(heading, name);
      setText(state, circuit.state);
      meter.setAttribute("aria-label", `${name} battery charge`);
      meter.value = Math.max(0, Math.min(100, Number(circuit.percent) || 0));
      setText(values, `${meter.value}% · ${circuit.stored_wh}/${circuit.capacity_wh} Wh · ${circuit.solar_w} W solar / ${circuit.load_w} W load`);
      const runtime = circuit.runtime_minutes;
      const estimate = Number.isFinite(runtime) ? ` About ${(runtime / 60).toFixed(1)} farm hours at this load.` : "";
      setText(hint, `${circuit.hint}${estimate}`);
    }
    for (const [key, card] of cards) if (!wanted.has(key)) { card.remove(); cards.delete(key); }
  }
  new MutationObserver(refresh).observe(builder, {
    attributes: true, attributeFilter: ["data-solar-status", "data-solar-energy", "data-solar-report", "hidden"],
  });
  return refresh;
}
