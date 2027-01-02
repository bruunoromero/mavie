# Design

How Mavie looks and talks, for whoever builds a screen. The values (colours, sizes, corners, motion) are only in [`frontend/style/theme.css`](frontend/style/theme.css); this file says how to use them. The one exception is how whole pages move, whose curve and time follow from the finger (see Motion).

## Rules

- At most one main action per screen, in the action colour. Choices of equal weight never use that colour. The way out is always quiet and always there.
- Trouble is said by Mavie, in place of what the screen says otherwise or in a card, and never as the owner's fault. The picture stays where it is.
- Mavie is never sad, hurt or disappointed. Missed days are never shown, counted or hinted at, and neither is missed water or food: a push about water is an invitation, and says nothing about how much there was.
- Big movement belongs to check-ins. Everything else is short and never makes the owner wait.
- No points, streaks, scores or charts.

## Voice

Mavie speaks for the app: short, warm, "a gente".

- No orders and no scolding. Not every line gets an exclamation mark.
- In a Comeback, the home makes one small suggestion: "Pouquinho já vale: " and the name of a tiny Ficha, or without one "10 minutos bastam. Do jeito que for mais fácil.", with no place and no question. The name is the owner's own, so nothing around it says a number or a place. An episode only goes with the treadmill, and never sounds as if it had to be seen to its end: it is longer than ten minutes. Pushes may ask ("Bora só dez minutos?"). Two of them, the first and the third wording of `nudge_comeback`, offer an episode in place of the ten minutes, or as a whole. The owner keeps those two as they are, but no new words follow them.
- Mavie has no stated gender, so their words about themselves avoid it: "Valeu", not "Obrigado". The owner's gender isn't assumed either.

## Colours

- Tailwind's own theme is switched off, so a class such as `bg-red-500` or `text-lg` does nothing. If a value is missing, add it to the theme under a name that says what it is for. Never write one into a component.
- `sheet`, `ink` (the text on it), `card`, `line`, `tint`, `destructive`, `switch-on`, `switch-off`, `switch-thumb`, `row-press`, `glass`, and everything in the scene follow the sky, so any page is dark at night by itself. Never use `dark:` or `prefers-color-scheme`: the phone's light or dark setting is ignored.
- `tint` is for affirmative text commands in banners, toasts, lists and settings (such as retrying, undoing, restoring or enabling pushes), and `tint-soft` for its subtle badge fill. Keep `tint` in warm true orange (hue 25°–32°, matching Mavie's orange theme rather than darkened reddish-coral around hue 14° which reads as brick-red) and `destructive` in cool crimson red (hue 345°–355°), keeping at least 35° of hue separation across all four skies so affirmative commands never read as destructive. `destructive` is only for actions that delete or discard. In a confirmation that is the only colour, and all other answers are `ink`. What completes a page or a sheet has its colour behind it, `on-action` on `action`, never in its text.
- Over the picture, text and icons are `on-sky`. On glass, they are `ink` or `tint`, and on the action colour `on-action`.
- Text must be easy to read in all four skies: a contrast of at least 4.5 to 1.
- What shows a control (a switch's track and thumb, a chevron, a focus outline or border, or an icon on glass over the sky, the sun or the clouds) needs at least 3 to 1 against what is behind it, in all four skies. Night is tightest for switches. So switches use `switch-on`, `switch-off` and `switch-thumb`, focused text fields use `focus:border-tint` (coral `action` falls below 3 to 1 on light sheets), and an icon is never fainter than 60% opacity.

## Bars and glass

- **A bar has no background and no line of its own**, at the top or at the bottom of a page. What is in it floats, and the content scrolls below it and fades into the page's colour, which `PageHeader` and `Dock` in the code do for every page. The fade is there for the words that stand in a bar without glass, such as a title.
- **What floats over content is `glass`** (`frontend/style/main.css`): back, close and "Cancelar" at the top of a page, the search field, and the icons over the home's scene. It is one value for all of them, in the colour of the sheet, so that `ink` and `tint` are read on it as on the sheet, whatever is below. It is only for controls, never for content, for a control that stands on the page or in a card, or for the main action.
- **A menu and a confirmation** are `menu-glass`: the same, but nearly solid, because they hold words and stand over others.
- With reduced transparency or increased contrast, glass is the sheet itself with an outline in `ink`. An iPhone tells a web app only of the second (`docs/iphone.md`).
- Back and close are the usual symbols, at the leading edge. Two that belong together stand as a pair: cancel leading, and what completes it trailing.
- A page that was opened from the home has a large title at the top of its content. Once that has scrolled away, a small one is in the bar, which VoiceOver never hears as a second. An inner page and the editor have the small one from the start, except the page of an exercise, whose name is often too long for that. With large text the bar's title is one size smaller, so that no word in it breaks. The name of a Routine is the owner's and may be long, so the bar cuts it off after one line; editing shows it whole.
- Whatever scrolls something into view must leave `--spacing-bar` free above it, as `PageBody` does for the browser.

## Shapes

What is tapped and says only a word or a few is a capsule (`rounded-full`), alone or in a row. Choices and pairs, which stand in a stack once the text is large, are rounded rectangles there (`rounded-choice`, `rounded-half`), as Apple's guidelines have it. What holds more, such as the bottle with its count, has the corners of a card (`rounded-card`), and a group of rows or a note the rounder ones of a group (`rounded-group`). What lies above the rest has the largest ones: a half sheet `rounded-half-sheet`, along the corners of the phone, and a menu, a confirmation or a toast `rounded-menu`, with capsules inside. Nothing to tap has an edge or a shadow of its own to look raised: colour and fill say what it is.

## Lists

Settings and notes have the roomy lists of current iPhones, and their measures come from one place: `row` and `inset` in the theme.

- A row is a `list-row` (`frontend/style/main.css`): 60px high at least, so that a control of 44px has air around it, with its text 18px from the sides. One with a second line, such as a `SettingsNav`, is a little higher.
- Headers, footers and dividers begin where the text of the rows does (`px-inset`). A divider goes on to the trailing edge.
- A header is `lead`, semibold and never in all capitals. About 28px are free above it, and as many above a group without one.
- What is typed or picked stands at the trailing edge, on a line with its name, and below it once the text is too large for that. Times, dates and numbers are capsules in the colour of the sheet, and pop-ups have no fill. What Mavie says about one stands below, in the same row.
- Nothing in a list has an outline, apart from an `ActionPair` and a weekday that is off.

## Type

One font, Fredoka: `title` for what a screen says, `fuel` for the owner's words when they are what the screen is about (on the home that is only a Comeback; anywhere else there they support the action and are `body`), `button` for the main action, `lead` for the line below a title, `body` for the rest, and `small` for what is secondary. In a Workout there are two more, `exercise` and `number`, because the phone lies on the floor or a machine then. Nothing is smaller, and inputs are at least 16px.

Sizes are in rem and boxes have a minimum height, never a fixed one, so that larger text fits. The one exception is the field of the note editor: it scrolls inside, and its height is fixed so that refusal text and errors stay above the keyboard.

Fredoka's "í" leans over the letter after it, and its accent runs into a tall one: "aí!" looks broken. In our own words, avoid "í" right before "!", "?", "l", "b" and the like.

## Patterns

Every screen is made of the same components. `docs/patterns.md` says which there are and when to use which.

## Controls

They behave as the iPhone's own Settings do, so that the owner never has to learn them.

- **Which one.** Something on or off is a `SwitchRow`, never two buttons or a date picker left blank. What narrows a list is a row of capsules, as in the Exercise list. One of two or three that is always chosen, in a word or two each, and that changes what is around it or is changed often enough to be seen whole, is a `SegmentedControl`, such as the place of a Routine. Any other one of a few is a `PickField` (or `POPUP_SELECT` with `PopUpChevron` when it isn't a `Setting`). A time is a `TimeField`, apart from the two for a Movement Time: that of a weekday or a date stands with the switch that it depends on in a `DayField`, and that of today on the home is a `TodaysTime`, which its own button saves. A number is a `NumberField`, or a Stepper where a few steps are enough (in a Workout a card, see Workout sets), and a date is an `<input type="date">` with `COMPACT_FIELD` in a `FieldRow`. A place of its own behind a row is a `SettingsNav`, with its chevron. A row that does something, such as starting a Workout, has none and is a `SettingsAction`. A standalone command in a settings card is a `SettingsAction` with `is_tinted=true`, or `is_destructive=true` for one that deletes. Explanations of a group go in a `SettingsFooter` below the card, never as text inside `SettingsGroup`.
- **What depends on a switch shows only while it is on.** "Dia da volta" is there while "Em férias" is on, and gone once it is off. A field that means nothing at the moment is never left on screen disabled, or left blank to mean "off".
- **Every label says what it is for, once.** A row doesn't repeat its section's heading ("Férias" / "Em férias", not "Férias" / "Férias"). A switch reads its label once in VoiceOver: the `role="switch"` button has the `aria-label`, and the visible text beside it is `aria-hidden`.
- **A navigation bar has a word or two on each side**, such as "Cancelar" and "Salvar". What needs more words, such as saving anyway, is a `MainAction` in the page, below what explains it.
- **Half sheets and confirmations** use `<div role="dialog" aria-modal="true">` (never `<main role="dialog">`), keep `touch-none` on their overlay so iOS backdrop drags don't scroll the page behind them, and have no grabber pill, which on an iPhone means that a sheet can be resized. Pages have none either. A confirmation opens with focus on the answer that changes nothing, never on what deletes, and a sheet on its X. Tab cycles only across fields and enabled buttons (`button:not([disabled])`). Escape, a tap elsewhere and the button for it close either, and pulling it down a sheet (a sheet not while a save is in flight), and what takes that tap is hidden from VoiceOver. Closing removes `inert` before it gives the focus back: to what had it, or after a confirmation to the field, so that the keyboard comes back with the same tap, and where there is none to the button that asked. Anything that takes the page away, such as a tapped push, closes it first.
- **Dimming.** A control that can't be used yet because of what is written, such as an empty note, dims at once. Only one that waits for the backend dims after a delay of 300 ms, so that a quick answer doesn't flicker. A `transition` with a `delay` must include `opacity` (never `transition-colors` alone), or the delay does nothing.
- **Taps are never lost.** Settings changes queue through `Changes` (`want` or `want_action`); button and switch toggles among them use `aria-disabled` (not `disabled`) so focus stays on the control while saving. A toggle backed by an action that shouldn't be re-queued mid-flight, such as "Em férias", ignores taps while `busy`. A control whose second tap would repeat an external side effect (such as asking for push permission) uses a real `disabled`, not `aria-disabled`.

## Motion

- `press` for the answer to a finger, `quick` for small changes, `slide` for what comes into place, with the `spring` curve.
- A page that opens over the home slides up, and an inner one slides in from the right while the page below moves along a little. One that a finger let go goes on as fast as the finger was, for at most 300 ms, with a curve that begins at that speed: both are in `page_motion.rs`. One that a button moves takes as long as `slide`, with that same curve, because `spring` would go past its place and show a gap. Each leaves the way it came, whether by a button, by a finger or because a note was saved. When a page takes the place of another, as after a tapped push, it is there at once. Only whole pages move: nothing around an editor may move or fade by itself, because the keyboard and dictation are at work there. So nothing in a page has an entrance of its own. Only a failed save adds its card above the text. The note menu lies over the app and isn't part of a page: its card lifts and the menu comes out of its "⋯", as a confirmation comes out of its button.
- With reduced motion, `frontend/style/main.css` switches off every CSS animation and transition. What Rust moves frame by frame must check for itself.
- The home doesn't jump. Its panel keeps its height wherever it can, and is never lower than its lowest. Where it must be higher, it glides there and back as a page does, as long as `slide` and never past its place. The picture moves along by as much, at the same moment and in the same size, and what doesn't fit goes over the upper edge. Mavie is never cut off: before that, the page scrolls. The bottle and what else stands on the lower edge stay where they are.
- In the panel the old words are gone before the new ones can be read, which takes a quarter of a second in all. Everything is in its new place for the finger at once, so nobody waits for a movement: what is new can be tapped right away, and what is old can't any more. What says the same as before doesn't fade.
- Another place fades in over the old one, while Mavie goes from one to the other.
- A celebration, Mavie's words about a bottle, a bottle's undo and a screen that is loaded again change nothing about the panel's height.
- Mavie breathes, blinks and springs from pose to pose and from place to place; with reduced motion they are there at once. In a celebration they also leap. Whatever else moves them goes into `Motion` in `motion.rs`, which draws every frame only while something really moves, ten times a second at rest, and never while the app is hidden or a page covers the home.
- Celebrations, in `celebrations.rs`, are the only big movement: about a second and a half, over in one tap, and never with reduced motion. After a Workout they wait until its page has left. What flies in one lies over the scene and never moves anything else.

## Gestures

They feel like the iPhone's own: what is pulled stays under the finger, and nothing is decided until it lets go. Each one has a button that does the same, for VoiceOver and the keyboard.

- **Pulling a page down** closes it, from its header, or from its content when that is scrolled to the top. The page follows the finger, and the home comes into view above it. Let go beyond about a third of its height, or with a flick, it leaves as fast as the finger was. Otherwise, or when the touch is interrupted, it springs back. It always leads to the home, also from a page that was opened from another one. What was typed is kept.
- **Pulling a half sheet down** feels the same, from its bar or from its content at the top, and does what its X does. Where that asks first, as with exercises picked, the sheet springs back, and then the question comes out of the X. While something is being saved it only springs back.
- **Swiping an inner page back** from the left edge of the screen does what its arrow does. The page follows the finger, and the one below moves along. Let go beyond half of the width, or with a flick, it leaves; otherwise it springs back. Any other page has nothing to go back to, and stays where it is.
- **What is no pull**: a touch that began as a scroll, even when the list reaches its top, one that went sideways, one with a second finger, and one in a field that has text, where a finger moves the cursor.
- With reduced motion the page or sheet still follows the finger, but then it is gone or back at once.
- An inner page opens or closes the moment a finger or a button decides it, and its slide only shows that. When all pages leave for the home, they close once they are out of sight, with nothing in them within reach meanwhile, and a tapped push still brings them back. So a push, a new day or an answer in the middle of either leaves nothing half open.

- A tap or a hold may drift: nothing moves before the finger did by 10 pixels. But the browser is kept from scrolling from the first of them on wherever a pull or a swipe can begin, because an iPhone asks only once. The page then makes the tap itself, except for a field, which needs the browser's own.

They live in `drags.rs`, with the distances and speeds. `page_gestures.rs` and `sheet.rs` say what they do to pages and half sheets. `page_layers.rs` has which pages are seen and where each belongs, and `page_motion.rs` how they move. Something in a page that takes a finger for itself, such as by being held, stops the touch from reaching the page, and first asks whether the page follows it already.

## Access

- Everything to tap is a real `<button>` or link with a name, and at least 44px in each direction.
- Focus rings draw only while navigating with a keyboard (`html[data-keyboard] :focus-visible` in `frontend/style/main.css` + `frontend/src/input.rs`), so programmatic focus in menus and sheets never flashes an outline during touch use on an iPhone. When shown, a focus ring is always seen whole: a row in a card with `overflow-hidden` draws it inside (`-outline-offset-3`) and gives first/last rows matching rounded corners (`first:rounded-t-group last:rounded-b-group` in a `SettingsGroup`) so the card doesn't clip the ring.
- A button that is only seen while the keyboard is on it, such as "Fechar" in a header, must not overlap its neighbours or change the header's height when focused. In the editor with large text, where the bar has no room for it, it floats right below the bar. Keep it in the header's flow (or in a reserved grid track, as `page_frame.rs` does) and give neighbouring text buttons `min-h-11.5` to match an `IconButton`'s `size-11.5`.
- What a gesture does, a button does too: holding a note opens the same menu as its "⋯", and pulling a page down is its "Fechar".
- Only what the owner writes can be selected (`frontend/style/main.css`): holding a finger on anything else does nothing, apart from a note, which opens its menu. Browser double-tap zoom and pinch zoom are disabled (`frontend/index.html`, `touch-action: pan-x pan-y` in `frontend/style/main.css`, and `frontend/src/input.rs`) so Mavie behaves like a native iOS app; text size still scales with the owner's system font size because all sizes are in `rem`.
- An answer goes away under the finger, so VoiceOver says what the home says in its place, by itself (`Spoken` in `home.rs`). What was there when the app opened isn't said, and what went wrong is said as an alert instead.
- Drawings are hidden from VoiceOver (`aria-hidden`). The one that says something of its own, the flowers, has its name in an element over the scene.
- What touches the edges of the screen keeps clear of the iPhone's safe areas. Behind the clock is a strip in the colour of what is right below it, so that both look like one: the picture's upper edge, which is the sky or the wall of a room, or the page over the home, as dark as a menu makes it. `StatusBar` gives it that colour, and iOS makes its clock dark or white to fit (`docs/iphone.md`). So the picture's upper edge has one flat colour, however tall the panel is: what the picture moves over it fades into that (`UpperEdge` in `scene.rs`). Whatever new can be there gets its case in `status_bar.rs`.
