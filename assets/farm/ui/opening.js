// The pages before the farm. The game says which one is up (`page` in src/startup.rs) through the
// data attributes of #opening, and reads the answer back from data-answer.
const opening = document.querySelector("#opening");
const title = document.querySelector("#opening-title");
const tally = document.querySelector("#opening-tally");
const note = document.querySelector("#opening-note");
const go = document.querySelector("#opening-go");
const status = document.querySelector("#status");
const canvas = document.querySelector("#yard");

/** "Eggs in the coop: 3" is a row of the recap; any other line is said below the rows. */
function lines(text) {
  const rows = [], said = [];
  for (const line of text.split("\n").filter(Boolean)) {
    const [, name, count] = /^(.+): (\d+)$/.exec(line) ?? [];
    if (!name) { said.push(line); continue; }
    rows.push(Object.assign(document.createElement("dt"), { textContent: name }));
    rows.push(Object.assign(document.createElement("dd"), { textContent: count }));
  }
  return { rows, said };
}

function turn() {
  const { kind, title: heading = "", body = "", action = "" } = opening.dataset;
  if (kind === "failed") return;
  const { rows, said } = lines(body);
  // The wordmark is the heading of the first page.
  title.hidden = kind === "title" || kind === "loading";
  // The recap goes by its day: "Farm day 3" heads it.
  const day = /^Farm (day \d+)$/.exec(said[0] ?? "");
  if (day) said.shift();
  title.textContent = day ? day[1].replace("d", "D") : heading;
  tally.replaceChildren(...rows);
  note.textContent = said.join(" ");
  status.textContent = kind === "loading" ? heading || "Loading" : "";
  go.hidden = !action;
  go.textContent = action;
  if (action) go.focus({ preventScroll: true });
}

function leave() {
  if (opening.hidden) return;
  canvas.focus({ preventScroll: true });
}

go.addEventListener("click", () => { opening.dataset.answer = "go"; });
opening.addEventListener("keydown", event => {
  if (event.key === "Escape") opening.dataset.answer = "back";
});
new MutationObserver(changes => {
  if (changes.some(change => change.attributeName === "data-gone") && "gone" in opening.dataset) leave();
  else turn();
}).observe(opening, { attributes: true, attributeFilter: ["data-page", "data-gone"] });
