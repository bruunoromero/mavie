// Lets the installed app open offline and move from one build to the next, and shows
// pushes, even while the app is closed.
//
// `scripts/service-worker.mjs` puts `FILES` above this code: every file of the
// build, by path, with its checksum. All of them are saved before this worker
// takes over, and pages only ever get files from that one set, so the page and
// its WebAssembly always belong to the same build.
//
// It also puts `MESSAGES` there: the first wording of each push, from the locale file. And
// `PUBLIC_PAGES`: what anyone can read without the app, which would otherwise open in its place.

const PAGE = "/";
// What the address of a declarative push ends with: `FROM_PUSH` in the rules.
const FROM_PUSH = "?tapped";
const cacheName = `mavie-${FILES[PAGE]}`;
// Outlives a restart of this worker: the page a tapped notification asked for, until the
// app takes it.
const TAPPED = "tapped";
// Long enough for the app to load. Later, it would only take the owner by surprise.
const TAP_LASTS_MS = 60_000;
// Enough for an app that has to wake up first. Without an answer the owner waits this long.
const ANSWER_TIMEOUT_MS = 1_000;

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
      .then((names) => names.filter((name) => ![cacheName, TAPPED].includes(name)))
      .then((old) => Promise.all(old.map((name) => caches.delete(name)))),
  );
});

// From the app (frontend/src/service_worker.rs).
addEventListener("message", (event) => {
  if (event.data === "take-over") {
    // Asked once the page has loaded, so it never loses files halfway.
    event.waitUntil(skipWaiting());
  } else if (event.data === "take-page") {
    // The app asks each time it opens or resumes, and after `page_waiting`.
    event.waitUntil(givePage(event.source));
  }
});

addEventListener("fetch", (event) => {
  const { request } = event;
  const url = new URL(request.url);
  // The backend, including login pages, is never cached or touched.
  if (
    request.method !== "GET" ||
    url.origin !== location.origin ||
    url.pathname.startsWith("/api/") ||
    PUBLIC_PAGES.includes(url.pathname)
  ) {
    return;
  }
  if (request.mode === "navigate" && url.search === FROM_PUSH) {
    event.respondWith(openTapped(event, url.pathname));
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

// An iPhone loads the address of a tapped declarative push over the open app, which adds a step
// to its history: a swipe would go back to it. An answer without content leaves the app as it is
// and adds none, so the app opens the page itself. Whenever that isn't certain, the page loads.
async function openTapped({ request, resultingClientId }, path) {
  // At the same time, so that a closed app opens as fast as ever.
  const [isOpen, page] = await Promise.allSettled([
    isTaken(path, resultingClientId),
    fromCache(PAGE, request),
  ]);
  if (isOpen.value) {
    return new Response(null, { status: 204 });
  }
  return page.value ?? fetch(request);
}

async function isTaken(path, loading) {
  try {
    const windows = await clients.matchAll({ type: "window", includeUncontrolled: true });
    const apps = windows.filter(({ id }) => id !== loading);
    // With several, another one than the owner looks at could take it.
    if (apps.length !== 1) {
      return false;
    }
    const { port1, port2 } = new MessageChannel();
    const answer = new Promise((resolve) => {
      port1.onmessage = () => resolve(true);
      setTimeout(resolve, ANSWER_TIMEOUT_MS, false);
    });
    // `take_loads_of_pushes` in frontend/src/pages.rs. It answers once the page is open.
    apps[0].postMessage({ tapped: path }, [port2]);
    return await answer;
  } catch {
    return false;
  }
}

// iPhones show a declarative push by themselves and tell nobody; other phones hand it over here.
// One that couldn't be made declarative is a `Push` from the rules, on every phone. iPhones
// withdraw the permission from apps that get a push and show nothing, so this must always show
// something.
addEventListener("push", (event) => {
  let push = {};
  try {
    push = event.data.json() ?? {};
  } catch {
    // Still a push, only an unreadable one.
  }
  const { title, body } = wordsOf(push);
  // Without an icon: Chrome would wait for the download, and iPhones show the app's own.
  event.waitUntil(
    registration.showNotification(title, {
      body,
      data: { opens: push.opens ?? "home" },
    }),
  );
});

// A declarative push brings its words. One that couldn't be made declarative says its first
// wording, and one that can't be read says that something is there.
function wordsOf({ notification, message }) {
  return notification ?? MESSAGES[message] ?? MESSAGES.unknown;
}

addEventListener("notificationclick", (event) => {
  event.notification.close();
  event.waitUntil(openPage(event.notification.data.opens));
});

// `page` is a `Page` from the rules, which is also its address (frontend/src/pages.rs).
async function openPage(page) {
  const kept = keepPage(page);
  const [app] = await clients.matchAll({ type: "window", includeUncontrolled: true });
  if (app) {
    // Without reloading, so nothing the app is doing gets lost. A window that is still
    // loading, or that the phone has discarded, misses the message but asks by itself.
    const told = kept.then(() => app.postMessage({ page_waiting: true }));
    await Promise.all([app.focus(), told]);
  } else {
    await Promise.all([clients.openWindow(`/${page}`), kept]);
  }
}

async function keepPage(page) {
  const tapped = await caches.open(TAPPED);
  await tapped.put("/", Response.json({ page, at: Date.now() }));
}

// Gives the page away only once, and not at all if the tap was too long ago.
async function givePage(app) {
  const tapped = await caches.open(TAPPED);
  const kept = await tapped.match("/");
  if (kept && (await tapped.delete("/"))) {
    const { page, at } = await kept.json();
    const age = Date.now() - at;
    if (age >= 0 && age <= TAP_LASTS_MS) {
      app.postMessage({ open: page });
    }
  }
}
