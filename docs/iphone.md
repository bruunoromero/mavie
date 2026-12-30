# What iPhones do

What the owner's iPhone does with a web app on its Home Screen, where it surprises. What Mavie does about it is in `DESIGN.md`, `docs/building.md`, `docs/pushes.md` and the code. First researched on 25 December 2026, for iOS 27.

How sure each point is:

- **[source]** read in WebKit's source, at commit `c519ce88`, or `2b0a065b` for the strip behind the clock. Paths are below its `Source/`.
- **[tried]** seen in Playwright's WebKit on Linux: the same engine, without what iOS adds.
- **[reported]** by others, or by WebKit's bug tracker.
- **[guess]** ours.
- **[iPhone]** seen on the owner's. It beats all others, so add what they find and correct what it disproves.

Nobody outside Apple can read the app that hosts Home Screen web apps. Whatever depends on that needs the iPhone.

## Going back

- The swipe from the left edge begins only if there is a step behind, also one of another site, and the one from the right edge only if there is one ahead (`ViewGestureController.cpp`) [source]. With an empty history nothing moves at all.
- A page can't be sure to stop it: by the source `preventDefault` has no say ([bug 149015](https://bugs.webkit.org/show_bug.cgi?id=149015), refused), though it helps on `touchstart` near the edge by some reports. That costs every tap and scroll that begins there.
- Nothing removes a step. `pushState` cuts off what is ahead, and adds one behind.
- `history.length` also counts what is ahead, and pages of other sites. `navigation.canGoBack` knows only neighbours of our own address: it is false with Google's pages behind [tried]. So checks compare `history.length` with what it was before.
- A redirect adds no step, each page that is shown does [tried].

## A tapped push

- For a declarative push the host loads its `navigate` address over the open app, as a new step, and tells neither the service worker nor the Navigation API (`WKWebsiteDataStore.mm`, `FrameLoader.cpp`) [source].
- A load that is answered with a 204 leaves the page and the history as they were (`DocumentLoader.cpp`) [source, tried]. What iOS shows meanwhile is unknown.
- When a load begins, running requests are cut off, also if it ends with a 204 [tried].

## Fingers

- **The first `touchmove` decides.** If it isn't prevented and something can scroll, iOS scrolls, and later moves can't be prevented any more: `cancelable` is false [source]. Preventing it costs the tap, so no `click` follows [source].
- Listeners for `touchmove` on `window`, `document` and `body` are passive unless they say otherwise (`Quirks.cpp`) [source].
- Pointer events end with `pointercancel` as soon as iOS scrolls, and preventing them stops no scrolling. Use touch events for a gesture.
- `touch-action: none` works and leaves taps alone. `pan-up` and `pan-down` don't exist (`CSSProperties.json`) [source].
- A bouncing list has a `scrollTop` below 0.
- With the keyboard up, a finger on what can't scroll may move the whole page ([bug 332417](https://bugs.webkit.org/show_bug.cgi?id=332417)) [reported].
- Near the edge the first `touchmove` may come late and several pixels in, because iOS looks for its own swipe first [guess].
- No `contextmenu` comes from a finger that is held ([bug 213953](https://bugs.webkit.org/show_bug.cgi?id=213953)): only a timer can tell.
- Nothing can make it vibrate: `navigator.vibrate` is missing [tried], and the trick with a hidden switch ended with iOS 26.5 [reported].
- **Double-tap and pinch zoom.** Double-tapping a padded note `<p>` zoomed in slightly to fit the card width [iPhone]. `touch-action: manipulation` permits pinch-zoom and had iOS WebKit double-tap regressions (bug 319664) [reported]. `maximum-scale=1, user-scalable=no` disables WebKit's `_doubleTapGestureRecognizer` (bug 149968) [source], while Safari ignores it for pinch-zoom since iOS 10 [reported]. To block both like a native iOS app, Mavie layers the viewport meta tag (`frontend/index.html`), `touch-action: pan-x pan-y` on `html` and `body` (`frontend/style/main.css`, with no `touch-action: manipulation` on buttons), non-passive `gesturestart`/`gesturechange` and multi-touch `touchstart`/`touchmove` `preventDefault()` for pinch-zoom, and double-tap `touchend` `preventDefault()` on non-interactive, non-editable elements (`frontend/src/input.rs`) so fast button taps and text word-selection stay intact.

## Fields and the keyboard

- The keyboard only comes for a focus within a tap, so before any timer or `await` (`_elementDidFocus`) [source].
- A focus scrolls to where the field is at that moment, which is wrong while it slides. `preventScroll` stops that [source]. Typing still scrolls to the cursor, so what slides needs a parent with `overflow: clip`, not `hidden`.
- **A field that is taken out of the page gets no `blur`**, unlike in Chromium (`Document::adjustFocusedNodeOnNodeRemoval`) [source, tried].
- To blur and focus again, or to move a field in the document, drops the keyboard and ends dictation.
- The cursor in something that moves was drawn in the wrong place in many versions ([bug 276618](https://bugs.webkit.org/show_bug.cgi?id=276618)) [reported].
- The keyboard lies over the page and makes nothing smaller, neither `dvh` nor what is `fixed`. Only `window.visualViewport` tells how much is still seen [reported]. `covered_by_keyboard` in `frontend/src/keyboard.rs` goes by it, and `Sheet` and the page of a Workout stay above it. The event may come only once the keyboard is up, so a field at the lower edge is behind it until then [guess].
- For a field that will be behind the keyboard, iOS pushes the whole page up as soon as it gets the focus. So a tap on the search field focuses it itself, with `preventScroll` [guess that this is enough]. If the page moves anyway, `offsetTop` says how far, and the sheet follows.
- After the keyboard went away, `visualViewport` kept a wrong size in some versions of iOS 26 [reported]. So it only counts while a field has the focus.
- What gives back the room of the keyboard waits until the tap that closed it is over, or the finger hits something else (`TAP_LASTS`) [guess, from what a tap on a button does, below].
- The number pad of `inputmode="numeric"` has no return key [reported]. So a field for a number needs a button of its own to finish, "OK" in `NumberField`. That of `inputmode="decimal"` has none either [guess], and a comma or a point by the phone's region [reported]. The weight in a Workout has the button for the set, right above the keyboard.
- By the HTML standard, a `<label>` may hold at most one labelable control (`input`, `select`, `button`). Putting "OK" inside it breaks that rule and lets its tap re-activate the `<input>`, fighting the blur. So "OK" stands outside `<label>` (`FieldRow`'s `trailing`).
- A tap on a button blurs the field first. If the blur takes the button away, the tap is lost [tried]. So "OK" prevents `mousedown`, and the field keeps its focus until the tap is done.

## Controls

Researched on 28 December 2026.

- A `<select>` ignores `text-align` for the value it shows; `text-align-last` moves it [reported]. So `POPUP_SELECT` (used by `PickField` and `Days`) has `text-right`, and `.popup-select` in `frontend/style/main.css` adds `text-align-last`.
- A tap on a `<select>` opens the iPhone's own wheel or menu, which no style reaches [reported]. Only the closed button is ours.
- `overflow: hidden` cuts off an `outline` that lies outside the box, including a focus ring (standard CSS) [tried].
- A layer with `backdrop-filter` that covers the screen costs drawing at every frame, also at opacity 0 [guess]. So the backdrop of the note menu is only in the page while it is open.
- **WebKit doesn't say whether the owner reduces transparency**: `prefers-reduced-transparency` isn't there, for privacy ([bug 175497](https://bugs.webkit.org/show_bug.cgi?id=175497)) [reported, December 2026]. `prefers-contrast: more` is, for "Increase Contrast" [reported]. `glass` in `frontend/style/main.css` listens to both, so on an iPhone only the second makes it solid until WebKit has the first.
- `inert` takes what is below a sheet, a confirmation or a menu away from Tab and VoiceOver by the HTML standard, but nothing hands the focus to it or back. Modal sheets focus an enabled control on open, cycle Tab only across fields and `button:not([disabled])`, and restore focus after `inert` is removed (as `FuelEditor`, `NoteMenu::close_to_note`, and `Sheet` do).
- **Programmatic `.focus()` can trigger `:focus-visible` on touch** [iPhone]. Opening `NoteMenu` via its 500 ms long-press timer (no active pointer gesture) or opening a modal after focusing a `<textarea>` showed a focus outline around "Copiar" during pure touch use. `frontend/style/main.css` suppresses `:focus`/`:focus-visible` outlines unless `html[data-keyboard]` is set by `frontend/src/input.rs` (only for keyboard navigation, never virtual-keyboard typing inside text fields). Components must not use bare `focus-visible:outline-*` utilities that bypass `html[data-keyboard]`.
- `visibility: hidden` (`invisible`) removes an ARIA live region (`role="status"` / `role="alert"`) from the accessibility tree so VoiceOver misses updates when text appears [tried]. Keep live regions rendered without `invisible` and keep interactive buttons outside `role="status"` / `role="alert"`.
- A modal backdrop without `touch-none` lets iOS Safari/PWA drag and rubber-band the page behind it [reported]. Put `touch-none` on the modal overlay (and `touch-pan-y` on a scrollable sheet card if needed).

## Selecting and copying

- Only `-webkit-user-select` counts: iOS 27 doesn't know the name without prefix [source]. It is inherited, but fields keep `text`. Set by `*` it hits the fields too, and some versions then refuse typing [reported].
- `-webkit-touch-callout: none` turns off the menu of links and pictures, though perhaps not in iOS 26.1 [reported]. Dragging them needs `-webkit-user-drag: none`, which isn't inherited [source].
- `navigator.clipboard.writeText` needs a tap just before, with nothing awaited in between (`Clipboard.cpp`) [source].

## Moving things

- `_UINavigationParallaxTransition` draws iOS's own swipe, with values that aren't public. Commonly copied: the page below moves 30% as far, and half the width or a flick is enough [reported].
- WebKit may draw an early frame again right before an animation from `element.animate()` ends [tried]. So `page_motion.rs` avoids ends that fall on a frame.
- Transitions that were each set in a frame callback of their own parted by 12 pixels in a browser check [tried]. So what must move as one is set in one callback (`slide_as_one`).
- What is transformed becomes what `position: fixed` inside it goes by, so take the transform off at rest.
- An animation in a hidden app may never finish. Don't rely on `finish` alone.

## Behind the clock

Researched on 26 December 2026. Nobody has seen Mavie's own strip on an iPhone yet.

- Since iOS 26 the top of a Home Screen app is blurred, down to about 105 pixels, unless WebKit has a colour for the strip behind the clock (`_shouldHideTopScrollPocket` in `WKWebViewIOS.mm`) [source, reported].
- With `apple-mobile-web-app-status-bar-style` set to `black-translucent` the app is drawn behind the clock, there is no such strip, and the blur stays whatever the page does [reported]. Apple calls that style deprecated and asks to remove it ([bug 317153](https://bugs.webkit.org/show_bug.cgi?id=317153)). WebKit's source doesn't have the name: the host reads it.
- The host reads it when the app is added to the Home Screen, and never again [reported by many]. Everything else here follows the page, so the strip's colour can change with any update.
- Without the style, the app begins below the clock: on a screen of 402 by 874 the page has 402 by 812 and `env(safe-area-inset-top)` is 0. With it, that is 62 [reported, on devices and in the Simulator].
- Leaving the style out isn't enough: without a fixed element that qualifies, the blur stays [source, one report from an iPhone]. Some report that it was enough, and may have had such an element.
- **WebKit takes the colour from one element**: the one above everything else in the middle, 4 pixels from the top, also if it takes no taps. It, or what it is in, must be `fixed` or `sticky`, at least 90% as wide as the screen, not hidden and not nearly transparent. If it is more than 10 pixels high and wide, its `background-color` counts, without looking at what is drawn (`LocalFrameView::fixedContainerEdges`) [source]. So one with `background-clip: text` gives its colour and draws nothing, which worked on two iPhones, with iOS 26 and 27 [reported].
- What fills the screen above it, such as the dark layer behind a menu, keeps the colour from before (`preferExistingColor`) [source]. So the strip is above that too, and gets the darker colour itself.
- **It looks again when a fixed element comes or goes**, or one with a layer of its own is drawn anew (`didAddOrRemoveViewportConstrainedObjects`, `setNeedsFixedContainerEdgesUpdateIfNeeded`) [source]. One that only changed its colour kept the old one on an iPhone with iOS 27.2 ([open-webui 36024](https://github.com/open-webui/open-webui/pull/36024)) [reported]. So `StatusBar` puts a new element there for each colour. An iPad looks only until the first tap [source].
- iOS fades from one colour to the next within 0.1 seconds (`WKColorExtensionView.mm`) [source], and makes the clock dark or white to fit [reported, in the Simulator].
- `theme-color` has no part in this in the source. Some report that the strip follows it [reported], so it always gets the same colour.
- The best collection of all this, with pictures: [ios-pwa-top-blur](https://github.com/rexdotsh/ios-pwa-top-blur).

If the haze is still there after Mavie was added again, or the strip has the wrong colour, try in this order, each with an ordinary update: let the element draw its colour (without `bg-clip-text`), make it higher, take it away for two frames at each change.
