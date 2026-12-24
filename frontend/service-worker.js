// Lets the installed app open offline and move from one build to the next, and shows
// pushes, even while the app is closed.
//
// `scripts/service-worker.mjs` puts `FILES` above this code: every file of the
// build, by path, with its checksum. All of them are saved before this worker
// takes over, and pages only ever get files from that one set, so the page and
// its WebAssembly always belong to the same build.
//
// It also puts `MESSAGES` there: the words for each push, from the locale file.

const PAGE = "/";
const cacheName = `mavie-${FILES[PAGE]}`;

addEventListener("install", (event) => {
  // A checksum that doesn't match (a deploy happening right now) fails the
  // install. The current build stays, and the next check tries again.
  const requests = Object.entries(FILES).map(
    ([path, integrity]) => new Request(path, { integrity, cache: "reload" }),
  );
  event.waitUntil(caches.open(cacheName).then((cache) => cache.addAll(requests)));
});

addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((names) => names.filter((name) => name !== cacheName))
      .then((old) => Promise.all(old.map((name) => caches.delete(name)))),
  );
});

// The page asks for this once it has loaded, so it never loses files halfway.
addEventListener("message", (event) => {
  if (event.data === "take-over") {
    event.waitUntil(skipWaiting());
  }
});

addEventListener("fetch", (event) => {
  const { request } = event;
  const url = new URL(request.url);
  // The backend, including login pages, is never cached or touched.
  if (
    request.method !== "GET" ||
    url.origin !== location.origin ||
    url.pathname.startsWith("/api/")
  ) {
    return;
  }
  const path = request.mode === "navigate" ? PAGE : url.pathname;
  if (Object.hasOwn(FILES, path)) {
    event.respondWith(fromCache(path, request));
  }
});

async function fromCache(path, request) {
  const cache = await caches.open(cacheName);
  return (await cache.match(path)) ?? fetch(request);
}

// The data is a `Nudge` from the rules. iPhones withdraw the permission from apps that
// get a push and show nothing, so this must always show something.
addEventListener("push", (event) => {
  let nudge = {};
  try {
    nudge = event.data.json();
  } catch {
    // Still a push, only an unreadable one.
  }
  const { title, body } = MESSAGES[nudge.message] ?? MESSAGES.unknown;
  event.waitUntil(
    registration.showNotification(title, {
      body,
      icon: "/icons/icon-192.png",
      data: { opens: nudge.opens ?? "home" },
    }),
  );
});

addEventListener("notificationclick", (event) => {
  event.notification.close();
  event.waitUntil(openPage(event.notification.data.opens));
});

// `page` is a `Page` from the rules, which is also its address (frontend/src/pages.rs).
async function openPage(page) {
  const [app] = await clients.matchAll({ type: "window", includeUncontrolled: true });
  if (!app) {
    await clients.openWindow(`/${page}`);
    return;
  }
  // Without reloading, so nothing the app is doing gets lost.
  app.postMessage({ open: page });
  await app.focus();
}
