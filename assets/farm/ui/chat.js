const labels = [
  "Smile,Laugh,Love eyes,Wink,Surprised,Cry,Angry,Sleepy,Confused,Worried",
  "Wave,Thumbs up,Thumbs down,Applause,Handshake,Peace,Left,Right,Raised fist,Fingers crossed",
  "Heart,Broken heart,Star,Sparkles,Check,Cross,Warning,Question,Exclamation,Idea",
  "Hoe,Watering can,Seed packet,Seedling,Leaf,Cannabis flower,Planter,Greenhouse,Barn,Farmhouse",
  "Apple,Pear,Strawberry,Pumpkin,Corn,Leafy greens,Mushroom,Bread,Coffee,Coconut",
  "Chicken,Egg,Cow,Pig,Sheep,Goat,Duck,Dog,Cat,Bee",
  "Sailboat,Anchor,Fishing rod,Fish,Crab,Shell,Lighthouse,Compass,Map,Binoculars",
  "Sunrise,Rain,Rainbow,Moon,Storm,Snow,Wind,Cloud,Flame,Raindrop",
  "Parcel,Jar,Pouch,Coins,Basket,Crate,Backpack,Gift,Key,Lock",
  "Confetti,Party hat,Lantern,Flag,Music,Clock,Calendar,Bell,Ribbon,Trophy",
].flatMap(row => row.split(","));

const chat = document.querySelector(".farm-chat");
const log = document.querySelector("#chat-log");
const form = document.querySelector("#chat-form");
const message = document.querySelector("#chat-message");
const emotes = document.querySelector("#chat-emotes");
const bubble = document.querySelector("#chat-bubble");
const feed = document.querySelector("#farm-log");
const channel = new BroadcastChannel("orchard-farm-chat");
const SHOWN = 6;
const LINGER = 14000;

function bubbleSay(nodes) {
  bubble.replaceChildren(...nodes);
  bubble.hidden = false;
  bubble.classList.remove("fade");
  void bubble.offsetWidth;
  bubble.classList.add("fade");
}

// One line for the corner feed and the chat history.
function record(row, kind) {
  row.className = kind;
  if (log.children.length >= 100) log.firstElementChild.remove();
  log.append(row.cloneNode(true));
  log.scrollTop = log.scrollHeight;
  if (feed.children.length >= SHOWN) feed.firstElementChild.remove();
  feed.append(row);
  setTimeout(() => row.classList.add("old"), LINGER);
  setTimeout(() => row.remove(), LINGER + 1500);
}

let last = { text: "", row: null, count: 1, at: 0 };

/** A system line: what happened, what was gained, what went wrong. Repeats fold into "×3". */
export function note(text) {
  const now = performance.now();
  if (last.row?.isConnected && last.text === text && now - last.at < 6000) {
    last.count += 1;
    last.at = now;
    last.row.textContent = `${text} ×${last.count}`;
    return;
  }
  const row = document.createElement("li");
  row.textContent = text;
  record(row, "system");
  last = { text, row, count: 1, at: now };
}

/** The farmer talking or thinking: over their head, and kept in the log. */
export function say(text, kind = "say") {
  const row = document.createElement("li");
  row.textContent = text;
  record(row, kind);
  bubbleSay([document.createTextNode(text)]);
}

function sprite(index) {
  const icon = document.createElement("span");
  icon.className = "chat-emote";
  icon.style.backgroundPosition = `${(index % 10) * 100 / 9}% ${Math.floor(index / 10) * 100 / 9}%`;
  return icon;
}

function append(entry, own = false) {
  if (!entry || typeof entry !== "object") return;
  const row = document.createElement("li");
  const sender = document.createElement("b");
  sender.textContent = own ? "You " : "Farmhand ";
  row.append(sender);
  if (Number.isInteger(entry.emote) && labels[entry.emote]) {
    const icon = sprite(entry.emote);
    icon.setAttribute("role", "img");
    icon.setAttribute("aria-label", labels[entry.emote]);
    row.append(icon);
  } else if (typeof entry.text === "string" && entry.text.trim() && entry.text.length <= 280) {
    row.append(entry.text);
  } else {
    return;
  }
  record(row, own ? "mine" : "theirs");
  if (!own) return;
  // Your own line also shows over your farmer.
  bubbleSay([...row.childNodes].slice(1).map(node => node.cloneNode(true)));
}

function send(entry) {
  append(entry, true);
  channel.postMessage(entry);
}

channel.addEventListener("message", event => append(event.data));
form.addEventListener("submit", event => {
  event.preventDefault();
  const text = message.value.trim();
  if (!text) return;
  send({ text });
  message.value = "";
});

labels.forEach((label, index) => {
  const button = document.createElement("button");
  button.type = "button";
  button.title = label;
  button.setAttribute("aria-label", `Send ${label}`);
  button.append(sprite(index));
  button.addEventListener("click", () => {
    send({ emote: index });
    emotes.parentElement.open = false;
    message.focus();
  });
  emotes.append(button);
});

chat.addEventListener("toggle", () => {
  if (chat.open) message.focus();
  else emotes.parentElement.open = false;
});
for (const type of ["keydown", "keyup", "pointerdown", "pointerup"]) {
  chat.addEventListener(type, event => event.stopPropagation());
}
