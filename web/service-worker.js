const cacheName = 'skycard-shell-v7';
const scope = new URL('./', self.registration.scope);
const index = new URL('index.html', scope);
const assets = [index.href, new URL('skycard.webmanifest', scope).href,
  ...['favicon.ico', 'favicon-32.png', 'apple-touch-icon.png', 'icon-192.png', 'icon-512.png', 'icon-maskable-512.png']
    .map(name => new URL('icons/web/' + name, scope).href)];
self.addEventListener('install', event => {
  event.waitUntil(caches.open(cacheName).then(cache => cache.addAll(assets)));
});
self.addEventListener('activate', event => {
  event.waitUntil(caches.keys().then(keys => Promise.all(
    keys.filter(key => key.startsWith('skycard-shell-') && key !== cacheName).map(key => caches.delete(key))
  )));
});
self.addEventListener('fetch', event => {
  const { request } = event;
  if (request.method !== 'GET') return;
  const url = new URL(request.url);
  if (request.mode === 'navigate' && url.origin === scope.origin && [scope.pathname, index.pathname].includes(url.pathname)) {
    event.respondWith(fetch(request).then(async response => {
      if (response.ok) {
        const cache = await caches.open(cacheName);
        await cache.put(index.href, response.clone());
      }
      return response;
    }).catch(async () => (await caches.match(index.href)) ?? Response.error()));
  } else if (assets.includes(request.url)) {
    event.respondWith(fetch(request).catch(async () => (await caches.match(request)) ?? Response.error()));
  }
});
