// The farmer's banter, text only. System messages go to the corner log; the bubble over their head is
// only for what they say or think. A funny, chilled-out stoner who loves fishing, smoking, farming and boating.
import { note, say } from "./chat.js";

const told = new Set();
// Never the same joke twice until the pool has run dry.
const pick = list => {
  const fresh = list.filter(line => !told.has(line));
  const line = (fresh.length ? fresh : list)[Math.floor(Math.random() * (fresh.length || list.length))];
  if (!fresh.length) list.forEach(each => told.delete(each));
  told.add(line);
  return line;
};
const $ = id => document.getElementById(id);

const LINES = {
  blocked: [
    "Wall. Undefeated. Respect.",
    "I could walk there. I'm choosing not to. Big difference.",
    "Who put a fence in my fence-free life?",
    "Walked into it on purpose. Part of the process.",
  ],
  broke: [
    "My wallet's a very sad leaf right now.",
    "Coins: zero. Vibes: unlimited. Landlord: unconvinced.",
    "Financial plan: grow more stuff. Genius, honestly.",
  ],
  tasting: [
    s => `${s}. Oh yeah. Oh, YEAH. Okay, calm down, me.`,
    s => `${s}. Tastes like a good decision. Rare for me.`,
    s => `${s}. Hold on, what was I doing? Doesn't matter. This.`,
    s => `${s}. Chef's kiss. Farmer's cough.`,
    s => `${s}. My lungs: "Sir." Me: "Shh."`,
  ],
  harvest: [
    "Look at you, all grown up. I'm not crying, you're crying.",
    "Heavy. Like my eyelids.",
    "Farming's just waiting with extra steps and sunburn.",
    "I did that. Well, the plant did. I supervised. Vigorously.",
  ],
  planted: [
    "Sleep tight, little guy. Don't tell the others where I put you.",
    "Grow big. No pressure. Some pressure.",
    "Another future snack. Or smoke. Or both.",
  ],
  watered: ["Hydrate or die-drate.", "Drink up, buddy. Not that fast!"],
  lost: [
    "He had a family. Probably. A big one.",
    "Catch and release. Mostly release. Aggressively release.",
    "Fish 1, me 0. I let him win. For his confidence.",
    "Somewhere a fish is telling this story and he's two feet longer.",
  ],
  caught: [
    "Oh hello, handsome. Come here often?",
    "Dinner just walked in. Swam in. Flopped in.",
    "Reeled it in without spilling my chill. Look at me.",
    "Is it a big one? It feels like a big one. Don't check.",
  ],
  fishing: [
    "Fishing is just napping with a purpose.",
    "Come on, fishy. I've got snacks. Not for you.",
    "Patience is the whole game. Also snacks.",
  ],
  boat: [
    "Captain of the good ship Chill.",
    "Wind in my hair, plan in my... nothing. Love it.",
    "Anchors aweigh, or whatever the line is.",
    "If I fall off, tell my plants I love them.",
  ],
  moored: ["Parked. Nailed it. Mostly. Okay, a little bit of the dock."],
  level: [
    "Level up! I feel exactly the same. Great.",
    "Look at me, getting good at stuff. Who let that happen.",
  ],
  idle: [
    "Wonder what the seedlings talk about. Me, probably.",
    "I should drink water. Or something. Probably.",
    "Why is lunch always the best idea?",
    "I had a great thought a minute ago. It left. No forwarding address.",
    "Somebody's gotta hold the horizon up. I volunteer. Sitting down.",
    "Do fish get thirsty? ...Sorry. Forget it.",
    "I'm not procrastinating. I'm marinating.",
  ],
  dim: [
    "Can't see my own hands. Three lamps, minimum.",
    "Very moody in here. Too moody. Where'd I put a lamp?",
    "Is it dark, or are my eyes closed? ...Dark. Needs lamps.",
  ],
  phase: {
    sunrise: ["Sun's up. I'm up. Allegedly.", "Morning. Coffee first, farm second, pants maybe."],
    noon: ["Hot. Shade is my best friend and I love him."],
    afternoon: ["Perfect light for doing absolutely nothing."],
    sunset: ["Golden hour. Nobody talk to me.", "That sky should be illegal. Ten out of ten."],
    evening: ["Lanterns soon. Cozy hours. My favourite hours."],
    night: ["Night shift of one. Employee of the month, also one.", "Stars are out. So am I. Barely."],
    midnight: ["Bed. Eventually. Maybe one more thought. Gone."],
  },
  high: [
    "Colours are extra today.",
    "The grass is definitely waving at me. Hi, grass.",
    "Is it me or is the sea breathing?",
    "Wait. Are chickens just small dinosaurs? Huh. HUH.",
    "If I'm high on the farm, am I a high farmer? ...Ha. Ha ha.",
    "My hands are so big. No wait, small. Big. Whatever.",
    "I could explain it, but it wouldn't help.",
    "That tree is judging me. Quietly. Supportively.",
  ],
  songs: [
    ["♪ Water the rows and the rows water me…", "♪ Tide's coming in and I'm not going anywhere…", "♪ Hey, hey, little seedling, grow, grow, grow…"],
    ["♪ One more hit and one more hill…", "♪ Dock lights low, the kettle's on still…", "♪ La la la, don't mind me, I'm busy being free…"],
    ["♪ I caught a fish who caught my eye…", "♪ He said 'let go' and so, goodbye…", "♪ Nobody's listening. Perfect."],
    ["♪ Row, row, row my boat, gently down the… what was it…", "♪ …the thing. The wet thing. Yes.", "♪ Merrily, merrily, merrily. Nailed it."],
  ],
};

let quietUntil = 0;
let lastInput = performance.now();
let lastSong = 0;

function bark(text, { hold = 30000, force = false } = {}) {
  const now = performance.now();
  if (!force && now < quietUntil) return;
  quietUntil = now + hold;
  say(text);
}

function chance(p, text, hold) {
  if (Math.random() < p) bark(typeof text === "function" ? text() : text, { hold });
}

function sing() {
  const song = pick(LINES.songs);
  lastSong = performance.now();
  quietUntil = lastSong + song.length * 3200 + 4000;
  song.forEach((line, i) => setTimeout(() => say(line), i * 3200));
}

let high = 0;
let message = { text: "", at: 0 };

function onMessage(text) {
  text = text.trim();
  const now = performance.now();
  // The page rewrites the same text every frame; only a change, or a pause, counts.
  const standing = text === message.text && now - message.at < 3000;
  if (standing) message.at = now;
  // Cleared in between, the same words are said anew.
  else if (!text) message = { text, at: now };
  if (standing || !text) return;
  message = { text, at: now };
  note(text);
  const strain = /^([A-Z][\w' ]+): .+\.$/.exec(text);
  if (strain) return bark(pick(LINES.tasting)(strain[1]), { hold: 20000, force: true });
  if (/can't walk|clear a way|does not fit/i.test(text)) return chance(0.2, () => pick(LINES.blocked));
  if (/enough coins/i.test(text)) return chance(0.35, () => pick(LINES.broke));
  if (/got away|snapped|too soon/i.test(text)) return chance(0.5, () => pick(LINES.lost));
  if (/premium harvest|bumper crop|harvest added/i.test(text)) return chance(0.3, () => pick(LINES.harvest));
  if (/boat moored/i.test(text)) return chance(0.4, () => pick(LINES.moored));
  if (/boat|sail|anchor|board/i.test(text)) return chance(0.15, () => pick(LINES.boat));
  if (/reeled|cast|bite|nibble/i.test(text)) return chance(0.1, () => pick(LINES.fishing));
  if (/level \d+ reached/i.test(text)) return bark(pick(LINES.level), { force: true });
}

new MutationObserver(() => onMessage($("farm-message").textContent)).observe($("farm-message"), {
  childList: true, characterData: true, subtree: true,
});
new MutationObserver(() => {
  const text = $("farm-reward").textContent.trim();
  if (!text) return;
  note(text);
  if (text === "Planted") chance(0.06, () => pick(LINES.planted));
  else if (text === "Watered") chance(0.04, () => pick(LINES.watered));
}).observe($("farm-reward"), { childList: true });

// Each catch card is a fresh moment worth a word.
new MutationObserver(() => {
  if (!$("farm-catch").hidden) chance(0.5, () => pick(LINES.caught));
}).observe($("farm-catch"), { attributes: true, attributeFilter: ["hidden"] });

new MutationObserver(() => {
  const now = Number($("farm-high").getAttribute("aria-valuenow")) || 0;
  if (now > high && now > 0 && high === 0) chance(0.8, () => pick(LINES.high), 30000);
  high = now;
}).observe($("farm-high"), { attributes: true, attributeFilter: ["aria-valuenow"] });

new MutationObserver(() => {
  const lines = LINES.phase[$("farm-clock").dataset.phase];
  if (lines) chance(0.4, () => pick(lines), 30000);
}).observe($("farm-clock"), { attributes: true, attributeFilter: ["data-phase"] });

// A room with hardly a lamp in it, once the sun has gone.
const dim = () => {
  const lamps = $("farm-decor").getAttribute("data-lamps");
  if (lamps === null || Number(lamps) > 2) return;
  if (["evening", "night", "midnight"].includes($("farm-clock").dataset.phase)) bark(pick(LINES.dim), { force: true });
};
let inside = false;
new MutationObserver(() => {
  const now = $("farm-decor").hasAttribute("data-lamps");
  if (now && !inside) dim();
  inside = now;
}).observe($("farm-decor"), { attributes: true, attributeFilter: ["data-lamps"] });
new MutationObserver(dim).observe($("farm-clock"), { attributes: true, attributeFilter: ["data-phase"] });

for (const type of ["pointerdown", "keydown"]) {
  document.addEventListener(type, () => { lastInput = performance.now(); }, true);
}

// Now and then, unprompted: a song when high, otherwise a passing thought.
setInterval(() => {
  const now = performance.now();
  if ($("farm-ui").hidden || document.hidden || now < quietUntil) return;
  if (high > 20 && now - lastSong > 120000 && Math.random() < 0.4) return sing();
  if (high > 20 && Math.random() < 0.25) return bark(pick(LINES.high));
  if (now - lastInput > 40000 && Math.random() < 0.35) bark(pick(LINES.idle), { hold: 60000 });
}, 9000);
