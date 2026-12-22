import { self } from '$app/service-worker';

// Keeps one page for when there is no connection. Nothing else is stored: pages carry names and account details.
// Raise the number whenever offline.html changes.
const CACHE = 'offline-1';
const OFFLINE = '/offline.html';

self.addEventListener('install', (event) => {
	event.waitUntil(caches.open(CACHE).then((cache) => cache.add(new Request(OFFLINE, { cache: 'reload' }))));
});

self.addEventListener('activate', (event) => {
	event.waitUntil(
		(async () => {
			for (const key of await caches.keys()) if (key !== CACHE) await caches.delete(key);
			// The browser asks the server while this script wakes up, so it never slows a page down.
			await self.registration.navigationPreload?.enable();
		})()
	);
});

self.addEventListener('fetch', (event) => {
	if (event.request.mode !== 'navigate' || event.request.method !== 'GET') return;
	event.respondWith(
		(async () => {
			try {
				return (await event.preloadResponse) ?? (await fetch(event.request));
			} catch {
				return (await caches.match(OFFLINE)) ?? Response.error();
			}
		})()
	);
});
