// The Upgrades page: each before and after report kept in `upgrades`, newest first.
const list = document.querySelector('#upgrade-list');
const status = document.querySelector('#upgrade-status');

function entry({ folder, title, date, summary, picture }) {
  const item = document.createElement('li');
  const link = Object.assign(document.createElement('a'), {
    href: `upgrades/${folder}/index.html`, target: '_blank', rel: 'noopener',
  });
  const image = Object.assign(document.createElement('img'), {
    src: `upgrades/${folder}/${picture}`, alt: '', loading: 'lazy',
  });
  const text = document.createElement('div');
  const when = Object.assign(document.createElement('time'), { dateTime: date, textContent: date });
  text.append(
    Object.assign(document.createElement('h2'), { textContent: title }),
    when,
    Object.assign(document.createElement('p'), { textContent: summary }),
  );
  link.append(image, text);
  item.append(link);
  return item;
}

try {
  const reply = await fetch('upgrades/upgrades.json', { cache: 'no-cache' });
  if (!reply.ok) throw new Error(String(reply.status));
  const upgrades = await reply.json();
  list.replaceChildren(...upgrades.map(entry));
  status.textContent = upgrades.length ? '' : 'No upgrades recorded yet.';
} catch {
  status.textContent = 'The upgrade list did not load. Rebuild the workspace, then reload this page.';
}
