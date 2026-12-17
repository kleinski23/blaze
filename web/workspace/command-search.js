export function matchCommands(commands, query) {
  const terms = query.trim().toLowerCase().split(/\s+/);
  return commands.filter(([name, keywords]) => {
    const text = (name + ' ' + keywords).toLowerCase();
    return terms.every(term => text.includes(term));
  });
}
