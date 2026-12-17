const test = require("node:test");
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const vm = require("node:vm");

test("cast, bite, surge and dismissal follow the game's meters", () => {
  const html = readFileSync(join(__dirname, "../web/index.html"), "utf8");
  const nodes = new Map();
  const controls = { querySelector(id) {
    assert.ok(html.includes('id="' + id.slice(1) + '"'));
    if (!nodes.has(id)) nodes.set(id, { dataset: {}, style: new Map() });
    return nodes.get(id);
  } };
  const paint = vm.runInNewContext(html.slice(html.indexOf("const reel = controls"), html.indexOf("new MutationObserver(paintFishingGame)")) + "paintFishingGame", { controls });
  const game = nodes.get("#fish-game");
  const state = () => nodes.get("#fish-game-state").textContent;
  game.style.setProperty = game.style.set;
  const reel = nodes.get("#farm-reel");
  reel.hidden = false;
  controls.querySelector("#reel-power").value = 64;
  reel.dataset.kind = "cast";
  paint();
  assert.equal(game.style.get("--fill"), 0.64);
  for (const kind of ["wait", "bite"]) {
    reel.dataset.kind = kind;
    paint();
    assert.equal(game.dataset.kind, kind);
    assert.equal(game.hidden, false);
  }
  reel.dataset.kind = "reel";
  nodes.get("#reel-tension").value = 40;
  nodes.get("#reel-catch").value = 82;
  paint();
  assert.equal(state(), "Hold");
  assert.equal(game.style.get("--fill"), 0.4);
  assert.equal(game.style.get("--catch"), 0.82);
  reel.dataset.act = "run";
  paint();
  assert.equal(state(), "Let go");
  reel.dataset.act = "calm";
  nodes.get("#reel-tension").value = 85;
  paint();
  assert.equal(state(), "Let go");
  assert.equal(game.dataset.pulling, "true");
  reel.hidden = true;
  paint();
  assert.equal(game.hidden, true);
});
