# What iPhones do

What the owner's iPhone does with a web app on its Home Screen, where it surprises. What Mavie does about it is in `DESIGN.md`, `docs/building.md`, `docs/pushes.md` and the code. First researched on 25 December 2026, for iOS 27.

How sure each point is:

- **[source]** read in WebKit's source, at commit `c519ce88`. Paths are below its `Source/`.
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

## Fields and the keyboard

- The keyboard only comes for a focus within a tap, so before any timer or `await` (`_elementDidFocus`) [source].
- A focus scrolls to where the field is at that moment, which is wrong while it slides. `preventScroll` stops that [source]. Typing still scrolls to the cursor, so what slides needs a parent with `overflow: clip`, not `hidden`.
- **A field that is taken out of the page gets no `blur`**, unlike in Chromium (`Document::adjustFocusedNodeOnNodeRemoval`) [source, tried].
- To blur and focus again, or to move a field in the document, drops the keyboard and ends dictation.
- The cursor in something that moves was drawn in the wrong place in many versions ([bug 276618](https://bugs.webkit.org/show_bug.cgi?id=276618)) [reported].

## Selecting and copying

- Only `-webkit-user-select` counts: iOS 27 doesn't know the name without prefix [source]. It is inherited, but fields keep `text`. Set by `*` it hits the fields too, and some versions then refuse typing [reported].
- `-webkit-touch-callout: none` turns off the menu of links and pictures, though perhaps not in iOS 26.1 [reported]. Dragging them needs `-webkit-user-drag: none`, which isn't inherited [source].
- `navigator.clipboard.writeText` needs a tap just before, with nothing awaited in between (`Clipboard.cpp`) [source].

## Moving things

- `_UINavigationParallaxTransition` draws iOS's own swipe, with values that aren't public. Commonly copied: the page below moves 30% as far, and half the width or a flick is enough [reported].
- WebKit may draw an early frame again right before an animation from `element.animate()` ends [tried]. So `page_motion.rs` avoids ends that fall on a frame.
- What is transformed becomes what `position: fixed` inside it goes by, so take the transform off at rest.
- An animation in a hidden app may never finish. Don't rely on `finish` alone.
