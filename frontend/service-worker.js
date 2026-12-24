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
// Outlives every build: when each push arrived, until the backend knows.
const RECEIPTS = "receipts";
// Well within the time a closed app gets to handle a push.
const REPORT_TIMEOUT_MS = 10_000;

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
      .then((names) => names.filter((name) => name !== cacheName && name !== RECEIPTS))
      .then((old) => Promise.all(old.map((name) => caches.delete(name)))),
  );
});

// The page asks for this once it has loaded, so it never loses files halfway.
addEventListener("message", (event) => {
  if (event.data === "take-over") {
    event.waitUntil(skipWaiting());
  } else if (event.data === "report") {
    // The app asks each time it opens or resumes.
    event.waitUntil(reportReceipts());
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
  const received = new Date().toISOString();
  let nudge = {};
  try {
    nudge = event.data.json() ?? {};
  } catch {
    // Still a push, only an unreadable one.
  }
  const { title, body } = MESSAGES[nudge.message] ?? MESSAGES.unknown;
  // Without an icon: Chrome would wait for the download, and iPhones show the app's own.
  event.waitUntil(
    registration.showNotification(title, {
      body,
      data: { opens: nudge.opens ?? "home" },
    }),
  );
  // Apart from the notification, which must not wait for this or fail with it.
  event.waitUntil(
    keepReceipt(nudge.test_push, received)
      .then(reportReceipts)
      .catch((error) => console.error("Receipt not reported", error)),
  );
});

// Only the pushes of a test week have a number. Each receipt is an entry of its own, so
// that pushes arriving together can't overwrite each other's. A `Receipt` of the rules.
async function keepReceipt(number, received) {
  if (!Number.isInteger(number)) {
    return;
  }
  const receipts = await caches.open(RECEIPTS);
  // A push that arrives again arrived the first time.
  if (!(await receipts.match(`/${number}`))) {
    await receipts.put(`/${number}`, Response.json({ number, received }));
  }
}

// Reports every receipt still kept. One the backend didn't accept, for example without a
// connection or while signed out, waits for the next push or the next opening of the app.
async function reportReceipts() {
  const receipts = await caches.open(RECEIPTS);
  let anyReported = false;
  for (const key of await receipts.keys()) {
    try {
      const kept = await receipts.match(key);
      // Another push or the app may have reported it meanwhile.
      if (kept && (await report(await kept.text()))) {
        await receipts.delete(key);
        anyReported = true;
      }
    } catch {
      // No connection: the others would fail too, and time is short.
      break;
    }
  }
  if (anyReported) {
    // An open app may be showing the log without them.
    const apps = await clients.matchAll({ type: "window", includeUncontrolled: true });
    apps.forEach((app) => app.postMessage({ reported: true }));
  }
}

async function report(receipt) {
  const { ok } = await fetch("/api/push/receipt", {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "Time-Zone": Intl.DateTimeFormat().resolvedOptions().timeZone,
    },
    body: receipt,
    signal: AbortSignal.timeout(REPORT_TIMEOUT_MS),
  });
  return ok;
}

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
