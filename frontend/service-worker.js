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
// What the address of a declarative push ends with: `FROM_PUSH` in the rules.
const FROM_PUSH = "?tapped";
const cacheName = `mavie-${FILES[PAGE]}`;
// Outlives every build: when each push arrived, until the backend knows.
const RECEIPTS = "receipts";
// Outlives a restart of this worker: the page a tapped notification asked for, until the
// app takes it.
const TAPPED = "tapped";
// Long enough for the app to load. Later, it would only take the owner by surprise.
const TAP_LASTS_MS = 60_000;
// Well within the time a closed app gets to handle a push.
const REPORT_TIMEOUT_MS = 10_000;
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
      .then((names) => names.filter((name) => ![cacheName, RECEIPTS, TAPPED].includes(name)))
      .then((old) => Promise.all(old.map((name) => caches.delete(name)))),
  );
});

// From the app (frontend/src/service_worker.rs).
addEventListener("message", (event) => {
  if (event.data === "take-over") {
    // Asked once the page has loaded, so it never loses files halfway.
    event.waitUntil(skipWaiting());
  } else if (event.data === "report") {
    // The app asks each time it opens or resumes.
    event.waitUntil(reportReceipts());
  } else if (event.data === "take-page") {
    // Each time it opens or resumes too, and after `page_waiting`.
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
    url.pathname.startsWith("/api/")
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

// The data is a `Push` from the rules. Newer iPhones show a declarative one by themselves and
// tell nobody; other phones hand it over here. iPhones withdraw the permission from apps that
// get a push and show nothing, so this must always show something.
addEventListener("push", (event) => {
  const received = new Date().toISOString();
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
  // Apart from the notification, which must not wait for this or fail with it.
  event.waitUntil(
    keepReceipt(push.test_push, received)
      .then(reportReceipts)
      .catch((error) => console.error("Receipt not reported", error)),
  );
});

// A declarative push brings its words, which may be newer than this worker's. Without them, some
// pushes carry one of the owner's notes, as the body below a title that goes with it. The rules
// choose the wording, and leave the first one out.
function wordsOf({ notification, message, wording, note }) {
  const { title, body } = notification ?? {};
  if (typeof title === "string" && title) {
    return { title, body: typeof body === "string" ? body : "" };
  }
  const inTurn = (words) => words?.[`wording_${wording}`] ?? words?.wording_1;
  const own = inTurn(MESSAGES[message]);
  if (typeof note === "string" && note) {
    const { title, body } = inTurn(MESSAGES.with_note);
    // A function, because a note may contain "$&", which means something in a plain text.
    const quote = body.replace("{{ note }}", () => note);
    return { title: own?.title_with_note ?? title, body: quote };
  }
  return own ?? inTurn(MESSAGES.unknown);
}

// Only the pushes of a test week have a number. Each receipt is an entry of its own, so
// that pushes arriving together can't overwrite each other's.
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
      if (kept && (await report(await kept.json()))) {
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

// Sends a `Receipt` of the rules. It says how long ago the push arrived rather than when,
// because this phone's clock may be wrong.
async function report({ number, received }) {
  const { ok } = await fetch("/api/push/receipt", {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "Time-Zone": Intl.DateTimeFormat().resolvedOptions().timeZone,
    },
    body: JSON.stringify({ number, arrived_ms_ago: Date.now() - Date.parse(received) }),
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
