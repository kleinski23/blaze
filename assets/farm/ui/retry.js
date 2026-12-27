// Asks again for files the host turned away. GitHub Pages answers 429 for some minutes when one
// address asks for too much, and a model or picture that failed would stay missing until a reload.
// A plain script, so that it runs before anything else on the page asks for a file.
{
  const REFUSED = new Set([408, 425, 429, 500, 502, 503, 504]);
  /** Seconds before each new try, nearly five minutes in all. */
  const WAITS = [1, 2, 4, 8, 16, ...Array(8).fill(30)];
  // Spread out, so that files refused together do not all come back together.
  const pause = seconds => new Promise(done => setTimeout(done, seconds * (700 + 600 * Math.random())));
  const ask = window.fetch.bind(window);
  // A build made to share has a small copy of each model and of the game: see scripts/pack-web.mjs.
  const packed = 'packed' in document.documentElement.dataset && 'DecompressionStream' in window;

  // The game's models, sounds and shaders all come through here.
  window.fetch = async (what, options) => {
    const request = new Request(what, options);
    const url = new URL(request.url);
    if (request.method !== 'GET' || url.origin !== location.origin) return ask(what, options);
    if (packed && /\.(glb|wasm)$/.test(url.pathname)) {
      url.pathname += '.gz';
      const small = await persist(new Request(url, { signal: request.signal }));
      if (small.ok) return unpack(small, request.url);
    }
    return persist(request);
  };

  function unpack(answer, address) {
    // Some hosts say the file is gzipped, and then the browser has unpacked it already.
    const body = answer.headers.has('Content-Encoding') ? answer.body : answer.body.pipeThrough(new DecompressionStream('gzip'));
    return new Response(body, { headers: { 'Content-Type': address.includes('.wasm') ? 'application/wasm' : 'model/gltf-binary' } });
  }

  async function persist(request) {
    for (const wait of WAITS) {
      try {
        const answer = await ask(request.clone());
        if (!REFUSED.has(answer.status)) return answer;
      } catch (error) {
        if (request.signal.aborted) throw error;
      }
      await pause(wait);
    }
    return ask(request);
  }

  // The browser gets pictures and style sheets itself and never tries again. Once such a file can be
  // had, it is put back under a slightly different address, which makes the browser look again.
  const tries = new Map();
  const busy = new Set();
  /** Where the files that came back are now, by their own address. */
  const mended = new Map();
  const plain = address => {
    const url = new URL(address, document.baseURI);
    url.searchParams.delete('again');
    return url.href;
  };

  async function mend(address) {
    const url = plain(address);
    const count = (tries.get(url) ?? 0) + 1;
    if (!url.startsWith(location.origin) || busy.has(url) || count > 3) return;
    tries.set(url, count);
    busy.add(url);
    try {
      const again = new URL(url);
      again.searchParams.set('again', count);
      const answer = await fetch(again.href);
      if (!answer.ok) return;
      await answer.blob();
      mended.set(url, again.href);
      for (const image of document.images) if (image.src && plain(image.src) === url) image.src = again.href;
      for (const link of document.querySelectorAll('link[rel=stylesheet]')) if (plain(link.href) === url) link.href = again.href;
      restyle(url, again.href);
    } catch (error) {
      console.warn(`${url} could not be loaded.`, error);
    } finally {
      busy.delete(url);
    }
  }

  function restyle(url, fresh) {
    const swap = style => {
      if (!style?.cssText.includes('url(')) return;
      const text = style.cssText.replace(/url\((["']?)([^"')]+)\1\)/g, (whole, _, address) => {
        if (/^(data|blob):|^#/.test(address)) return whole;
        // A style sheet's addresses start from its own folder, so compare the ends.
        const tail = address.replace(/^(\.{0,2}\/)+/, '').replace(/[?&]again=\d+$/, '');
        return url === tail || url.endsWith(`/${tail}`) ? `url("${fresh}")` : whole;
      });
      if (text !== style.cssText) style.cssText = text;
    };
    const walk = rules => {
      for (const rule of rules) {
        swap(rule.style);
        const inner = rule.styleSheet?.cssRules ?? rule.cssRules;
        if (inner) walk(inner);
      }
    };
    for (const sheet of document.styleSheets) {
      try { walk(sheet.cssRules); } catch { /* A sheet that is itself still missing. */ }
    }
    for (const element of document.querySelectorAll('[style*="url("]')) swap(element.style);
  }

  document.addEventListener('error', event => {
    if (event.target instanceof HTMLImageElement && event.target.src) mend(event.target.src);
  }, true);
  // A style sheet that came late still has the addresses that failed before it.
  document.addEventListener('load', event => {
    if (event.target instanceof HTMLLinkElement && event.target.rel === 'stylesheet') mended.forEach((fresh, url) => restyle(url, fresh));
  }, true);
  // Pictures named in styles raise no error. This is the only sign of them, where a browser has it.
  new PerformanceObserver(list => {
    for (const { initiatorType, responseStatus, name } of list.getEntries()) {
      if (REFUSED.has(responseStatus) && ['css', 'img', 'link'].includes(initiatorType)) mend(name);
    }
  }).observe({ type: 'resource', buffered: true });
}
