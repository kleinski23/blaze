const test = require("node:test");
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { join } = require("node:path");
const vm = require("node:vm");

test("the fishing panel shows the cast, bite, surge and dismissal the game reports", () => {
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
  // The game decides the word, the fill and the pull; the panel shows them as given.
  for (const given of [
    { kind: "cast", word: "Release", fill: "0.64", catch: "0" },
    { kind: "bite", word: "Hook", fill: "0", catch: "0" },
    { kind: "reel", act: "run", taut: "true", pulling: "true", holding: "true", word: "Let go", fill: "0.4", catch: "0.82" },
  ]) {
    reel.hidden = false;
    reel.dataset = given;
    paint();
    assert.equal(game.hidden, false);
    assert.equal(state(), given.word);
    assert.equal(game.style.get("--fill"), given.fill);
    assert.equal(game.style.get("--catch"), given.catch);
    for (const name of ["kind", "act", "taut", "pulling", "holding"]) assert.equal(game.dataset[name], given[name]);
  }
  reel.hidden = true;
  paint();
  assert.equal(game.hidden, true);
});
