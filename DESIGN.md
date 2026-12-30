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
- Company is one line below the title on the way: something to enjoy, never an exercise. It names no title, artist or app, asks nothing, and never sounds as if Mavie had prepared something.
- On the home, something smaller is one suggestion, "10 minutos bastam." and a line that says where, with no question and at most one "ou". An episode only goes with the treadmill, and never sounds as if it had to be seen to its end: it is longer than ten minutes. Pushes may ask ("Bora só dez minutos?"). Two of them, the first and the third wording of `nudge_comeback`, offer an episode in place of the ten minutes, or as a whole. The owner keeps those two as they are, but no new words follow them.
- Mavie has no stated gender, so their words about themselves avoid it: "Valeu", not "Obrigado". The owner's gender isn't assumed either.

## Colours

- Tailwind's own theme is switched off, so a class such as `bg-red-500` or `text-lg` does nothing. If a value is missing, add it to the theme under a name that says what it is for. Never write one into a component.
- `sheet`, `ink` (the text on it), `card`, `line`, `tint`, `destructive`, `switch-on`, `switch-off`, `switch-thumb`, `row-press`, `glass`, and everything in the scene follow the sky, so any page is dark at night by itself. Never use `dark:` or `prefers-color-scheme`: the phone's light or dark setting is ignored.
- `tint` is for affirmative text commands in navigation bars, action sheets, banners, toasts and settings (such as saving, keeping a draft, retrying, undoing, restoring or enabling pushes), and `tint-soft` for its subtle badge fill. Keep `tint` in warm true orange (hue 25°–32°, matching Mavie's orange theme rather than darkened reddish-coral around hue 14° which reads as brick-red) and `destructive` in cool crimson red (hue 345°–355°), keeping at least 35° of hue separation across all four skies so affirmative commands never read as destructive. `destructive` is only for actions that delete or discard.
- Over the picture, text and icons are `on-sky`. On glass, they are `ink` or `tint`, and on the action colour `on-action`.
- Text must be easy to read in all four skies: a contrast of at least 4.5 to 1.
- What shows a control (a switch's track and thumb, a chevron, a focus outline or border, or an icon on glass over the sky, the sun or the clouds) needs at least 3 to 1 against what is behind it, in all four skies. Night is tightest for switches. So switches use `switch-on`, `switch-off` and `switch-thumb`, focused text fields use `focus:border-tint` (coral `action` falls below 3 to 1 on light sheets), and an icon is never fainter than 60% opacity.

## Bars and glass

- **A bar has no background and no line of its own**, at the top or at the bottom of a page. What is in it floats, and the content scrolls below it and fades into the page's colour, which `PageHeader` and `Dock` in the code do for every page. The fade is there for the words that stand in a bar without glass, such as a title.
- **What floats over content is `glass`** (`frontend/style/main.css`): back, close, "Cancelar" and "Salvar" at the top of a page, and the icons over the home's scene. It is one value for all of them, in the colour of the sheet, so that `ink` and `tint` are read on it as on the sheet, whatever is below. It is only for controls, never for content, for a control that stands on the sheet or in a card, or for the main action.
- With reduced transparency or increased contrast, glass is the sheet itself with an outline in `ink`. An iPhone tells a web app only of the second (`docs/iphone.md`).
- Back and close are the usual symbols, at the leading edge. Two that belong together stand as a pair: cancel leading, and what completes it trailing.
- A page that was opened from the home has a large title at the top of its content. Once that has scrolled away, a small one is in the bar, which VoiceOver never hears as a second. An inner page and the editor have the small one from the start.
- Whatever scrolls something into view must leave `--spacing-bar` free above it, as `PageBody` does for the browser.

## Shapes

What is tapped and says only a word or a few is a capsule (`rounded-full`), alone or in a row. Choices and pairs, which stand in a stack once the text is large, are rounded rectangles there (`rounded-choice`, `rounded-half`), as Apple's guidelines have it. What holds more, such as the bottle with its count, has the corners of a card (`rounded-card`), and a group of rows or a note the rounder ones of a group (`rounded-group`). Nothing to tap has an edge or a shadow of its own to look raised: colour and fill say what it is.

## Lists

Settings and notes have the roomy lists of current iPhones, and their measures come from one place: `row` and `inset` in the theme.

- A row is a `list-row` (`frontend/style/main.css`): 60px high at least, so that a control of 44px has air around it, with its text 18px from the sides. One with a second line, such as a `SettingsNav`, is a little higher.
- Headers, footers and dividers begin where the text of the rows does (`px-inset`). A divider goes on to the trailing edge.
- A header is `lead`, semibold and never in all capitals. About 28px are free above it, and as many above a group without one.
- What is typed or picked stands at the trailing edge, on a line with its name, and below it once the text is too large for that. Times, dates and numbers are capsules in the colour of the sheet, and pop-ups have no fill. What Mavie says about one stands below, in the same row.
- Nothing in a list has an outline, apart from an `ActionPair` and a weekday that is off.

## Type

One font, Fredoka: `title` for what a screen says, `fuel` for the owner's words when they are what the screen is about (on the home that is only a Comeback; anywhere else there they support the action and are `body`), `button` for the main action and the time in a `Choice`, `lead` for the line below a title, `body` for the rest, and `small` for what is secondary. Nothing is smaller, and inputs are at least 16px.

Sizes are in rem and boxes have a minimum height, never a fixed one, so that larger text fits. The one exception is the field of the note editor: it scrolls inside, and its height is fixed so that refusal text and errors stay above the keyboard.

Fredoka's "í" leans over the letter after it, and its accent runs into a tall one: "aí!" looks broken. In our own words, avoid "í" right before "!", "?", "l", "b" and the like.

## Patterns

They are components in `frontend/src/`. Use them rather than repeating their classes, and add a missing one with the first screen that needs it.

| Pattern | Component | For |
| --- | --- | --- |
| Scene | `Scene` in `scene.rs` | The picture. On the home it is drawn for the panel's lowest height and never changes its size (see Motion). The sky, with its sun and clouds, is far away and stays where it is |
| Places | `places.rs` | Where Mavie is in the scene when not on the hill: `Gym` with shoes on, for a Tiny Version there or on the treadmill; `Mat` for ten minutes at home; `Trail`, a path through flat land under the open sky, with shoes on, for a walk outside. `Beach` for a Vacation, with the sea behind, a parasol, and sunglasses on until Mavie falls asleep. No flowers stand there, and a check-in leads to the hill for the rest of its day. While the owner is on their way, it is where the way leads (`Screen::way_leads_to`), also after "Não dá agora": then Mavie sits down right there. The window has the sky of the moment. What must be seen stays between 80 and 320 of the square's width, or a tall phone cuts it off |
| Flowers | `Flowers` and `FlowersInWords` in `flowers.rs` | This week: the days the owner moved, as `Screen::flowers` says, with as many places as the target, three unless the owner changed it, but only what has bloomed during a Vacation. Its words are for VoiceOver, and like those of a check-in they are only ever about what has bloomed. None while there is no screen, because fewer than before would look like a loss |
| Mavie | `Mavie` in `mavie.rs` | The one drawing of them. Give it another `Pose` (`motion.rs`) and they move there |
| Panel | `Panel` in `panel.rs` | What there is to say and do on the home, over the lower edge of the scene. Its lowest height, `--spacing-panel` in the theme, has room for a title and a lead of one line each, a main and a quiet action, and the habit dock. Taller situations glide up and back smoothly with the picture |
| Message | `Message`, `HeaderDismiss` and `UndoPill` in `components.rs` | Title, lead and actions of the panel, or of a page that has nothing else. A Comeback has the owner's words before the lead. Detours and a Tiny Version carry a circular close button (`HeaderDismiss`) beside the title instead of a bottom "Voltar"; a checked-in home carries a discreet `UndoPill` beside the title |
| Sky note | `SkyNoteFlower` and `[data-sky-note]` in `home.rs` | The Note of the Day over the upper sky, below the icons and above Mavie, on translucent `sky-note` with `backdrop-blur-sky-note`. Tapping it opens `Suas notas`. Keeps Fuel clear of the habit dock and Meals |
| Foot | `Foot` in `foot.rs` | On the lower edge, separated by a hairline border, the same in every situation: a two-column habit dock with the bottle on the left, which never moves, and beside it the way to the Meal Question (`WayToMealsButton` in `meals.rs`) once it is time. Mavie's words about a bottle and its undo cover the right slot for ten seconds, leaving the bottle tappable and never moving anything above. Once the text is too large, the right slot stands above the bottle |
| Meals half-sheet | `MealsSheet` in `meals.rs` | A bottom modal half-sheet over a dimmed backdrop (`Page::Meals`), keeping Mavie visible above so they can react to the answer. Has a top-right `HeaderDismiss`, balanced choices (`ActionPair` after answering), a `role="status"` live region for transitions, and returns focus on close. Closes on `HeaderDismiss`, backdrop tap or Escape |
| Proposal | `ProposalCard` in `proposal.rs` | What Mavie suggests on a calm home, such as two days a week: outlined only, between what matters now and the foot, with two answers of equal weight. After one, Mavie says a few words in the same room, so that nothing moves |
| Bottle | `BottleButton` in `water.rs` | One tap for one bottle, with today's count. It always adds, and the undo is beside it, so that a second tap by accident takes nothing back. Its fill is the only answer that moves. Its outline and the water's surface are `ink`, because the water alone is too pale on the light sheets |
| Banner | `Banner` and `BannerAction` in `components.rs` | What matters whatever the owner came for, such as pushes that stopped: over the scene, or above a page's content. Its action isn't in the action colour, because the screen has its own. Over the scene it rises, on a page it is simply there |
| Small scene | `Vignette` in `scene.rs` | Mavie on a page that has little else to show |
| Page | `PageFrame` and `PageBody` in `page_frame.rs` | A place of its own, sliding up over the hill, with a subtle top grabber pill, a bar and a title (see Bars and glass). It takes the whole screen below the clock, in one colour with the strip there, and has round corners only while it is away from its place. One tap on its X closes it, and so does pulling it down (see Gestures). The line and the shadow around it set it apart from the home's panel, which has the same colour |
| Inner page | The same | A page that was opened from another page, such as the times from the settings, recently deleted notes (`Page::DeletedFuel`) from the list, or a note from the list. It slides in from the right, over that page, with a back arrow in place of the X. A "Fechar" at the trailing end of the bar leads straight home, as pulling the page down does: VoiceOver finds it, and it is only seen while the keyboard is on it. The note editor (`WriteFuel`) always has "Cancelar" and "Salvar" in its bar instead, with the title below them once the text is too large for all three, and confirms discarding unsaved edits in an in-app `ActionSheet`. The page below stays where it was left. Other inner pages are ordinary ones, with their X, when opened from the home or by a tapped push |
| Dock | `Dock` in `components.rs` | Keeps the main action of a page that scrolls in view, and the content fades below it |
| Note card | `Note` and `DeletedFuelList` in `fuel_list.rs` | One of the owner's live notes, with the corners and side room of a group of rows. The way to `Apagadas recentemente` below them is a `SettingsGroup` with one row. Deleting removes it immediately, offers an ephemeral undo toast above the dock, and keeps it restorable for two days in the `Apagadas recentemente` inner page |
| Note menu | `NoteMenu` and `NoteMenuView` in `note_menu.rs` | Holding a note or tapping its "⋯" lifts the card while the rest dims and blurs. The menu stands below the card, which gives way so that both fit, and a tap anywhere else only closes it. Each item has a trailing icon and a full-bleed row press highlight; "Apagar" is in `destructive` below a thicker group divider. What Mavie says after copying or deleting is simply there, above the dock, for a moment, and moves nothing |
| Action sheet | `ActionSheet` in `action_sheet.rs` | Bottom sheet over a dimmed, blurred backdrop for destructive or multi-choice confirmations, such as discarding an edited note: grouped choices above a separate cancel button |
| Quote | `Quote` in `components.rs` | The owner's words, where they come up by themselves. A very long note is cut off. Where the screen is about it, that is after four lines: so at the usual text size a Comeback doesn't scroll, and Mavie stays whole, on iPhones from 375 by 812 |
| Settings | `SettingsSection`, `SettingsGroup`, `SettingsFooter`, `SettingsRow`, `SettingsAction` and `SettingsNav` in `components.rs` | A subject with its heading, the group around its rows (see Lists; separated by leading-inset dividers), an optional footer below the card in secondary text, and the rows: what is set, a tap action (with a full-bleed row press highlight, and `tint` when it is a standalone command), or a link to an inner page (`SettingsNav`) with its summary value stacked as a left-aligned subtitle below the label and a vertically centred trailing disclosure chevron. A row to tap is of `medium` weight, one to read isn't |
| Setting fields | `TimeField`, `NumberField`, `PickField`, `SwitchRow` and `SwitchField` in `setting_fields.rs` | A value to change in place, always in view, with the phone's own way to pick it: a borderless compact capsule for `TimeField`, an inline "OK" button while `NumberField` is edited, a borderless pop-up button with up/down chevrons for `PickField`, and the switch of iOS 26, a filled pill of 64×28 whose wide thumb of 39×24 slides, where only the switch toggles (`SwitchRow` / `SwitchField`). Saved at once. If it can't be, Mavie says so right below it, with one tap to take what works and one to leave it. A switch that can't be stays as it is, so there is nothing to answer |
| Day back | `Vacation` in `vacation.rs` | A switch ("Em férias") that starts or ends a Vacation, with its explanation in a `SettingsFooter` below the card. While a Vacation is running, a "Dia da volta" field appears below the switch; a day that can't be stays there, with the reason right below, and nothing is saved |
| Weekdays | `HomeWeekdaysSetting` in `days.rs` | Seven switches in a row with three-letter labels ("Seg"–"Dom"), wrapping when the text is large. What is on is filled with `ink`, never the action colour |
| Main action | `MainAction` in `components.rs`, or `MainLink` where it leaves the app | The one thing a screen is for: a flat capsule |
| Choices | `Choices` and `Choice` in `components.rs` | Answers of equal weight to what a screen asks, side by side, such as the Movement Slots. Never in the action colour. What holds already, where it is among them, has an outline and a tick in `ink`, which take no room, and `aria-current` for VoiceOver. A tap on it goes back |
| Short choices | `ShortChoices` in `components.rs`, with a short `Choice` for each | Three answers of a word or two, in smaller letters so that they stand side by side from 375px on. They wrap when the text is large. A row is as high as a main action, so that what is below stays where it was |
| Quiet action | `QuietAction` in `components.rs` | A quiet step forward, such as "Hoje é diferente" or "Não dá agora", or an action inside an `ActionPair` or a note card. Backing out of a detour or a Tiny Version uses `HeaderDismiss` in the panel header instead |
| Pair | `ActionPair` in `components.rs` | Two quiet actions of equal weight, such as on an Office Day, during a Vacation, after answering Meals, or below a proposal: equal halves with a thin outline, as wide as the card or the choices above them, and one below the other once a label is too long for its half. "Deixar como está", when a time can't be, is no way out but one of two answers, and so may be a half. Not for a banner or a note card, which have rows of their own |
| Spinner | `Spinner` in `components.rs` | Circular activity indicator while content loads |
| Icon button | `IconButton` in `components.rs` | A place to go, over the scene or in a page's bar, both on glass, or the "⋯" in a card, without |

What stands at an edge lines up by what is seen, not by the room to tap: the drawing of an icon, a label without an outline or the circle of a weekday ends where the content does, and the room around it reaches further.

## Controls

They behave as the iPhone's own Settings do, so that the owner never has to learn them.

- **Which one.** Something on or off is a `SwitchField` (or `SwitchRow` when it isn't a `Setting`), never two buttons or a date picker left blank. One of a few is a `PickField` (or `POPUP_SELECT` with `PopUpChevron` when it isn't a `Setting`). A time is a `TimeField`, a number a `NumberField`, and a date an `<input type="date">` with `COMPACT_FIELD` in a `FieldRow`. A place of its own behind a row is a `SettingsNav`, with its chevron. A standalone command in a settings card is a `SettingsAction` with `is_tinted=true` (add a destructive variant in `destructive` if a settings card ever deletes). Explanations of a group go in a `SettingsFooter` below the card, never as text inside `SettingsGroup`.
- **What depends on a switch shows only while it is on.** "Dia da volta" is there while "Em férias" is on, and gone once it is off. A field that means nothing at the moment is never left on screen disabled, or left blank to mean "off".
- **Every label says what it is for, once.** A row doesn't repeat its section's heading ("Férias" / "Em férias", not "Férias" / "Férias"). A switch reads its label once in VoiceOver: the `role="switch"` button has the `aria-label`, and the visible text beside it is `aria-hidden`.
- **A navigation bar has a word or two on each side**, such as "Cancelar" and "Salvar". What needs more words, such as saving anyway, is a `MainAction` in the page, below what explains it.
- **Modal sheets (`ActionSheet`, `MealsSheet`)** use `<div role="dialog" aria-modal="true">` (never `<main role="dialog">`), keep `touch-none` on their overlay so iOS backdrop drags don't scroll the page behind them, and show a top grabber pill only when a pull-down gesture is actually wired. `ActionSheet` opens with focus on its cancel button, never on what deletes. Tab cycles only across enabled buttons (`button:not([disabled])`), Escape and the dismiss control close it (except while a save is in flight), and its backdrop is hidden from VoiceOver and only in the page while open. Closing removes `inert` before restoring focus where it was. Anything that takes the page away, such as a tapped push, closes it first.
- **Dimming.** A control that can't be used yet because of what is written, such as an empty note, dims at once. Only one that waits for the backend dims after a delay of 300 ms, so that a quick answer doesn't flicker. A `transition` with a `delay` must include `opacity` (never `transition-colors` alone), or the delay does nothing.
- **Taps are never lost.** Settings changes queue through `Changes` (`want` or `want_action`); button and switch toggles among them use `aria-disabled` (not `disabled`) so focus stays on the control while saving. A toggle backed by an action that shouldn't be re-queued mid-flight, such as "Em férias", ignores taps while `busy`. A control whose second tap would repeat an external side effect (such as asking for push permission) uses a real `disabled`, not `aria-disabled`.

## Motion

- `press` for the answer to a finger, `quick` for small changes, `slide` for what comes into place, with the `spring` curve.
- A page that opens over the home slides up, and an inner one slides in from the right while the page below moves along a little. One that a finger let go goes on as fast as the finger was, for at most 300 ms, with a curve that begins at that speed: both are in `page_motion.rs`. One that a button moves takes as long as `slide`, with that same curve, because `spring` would go past its place and show a gap. Each leaves the way it came, whether by a button, by a finger or because a note was saved. When a page takes the place of another, as after a tapped push, it is there at once. Only whole pages move: nothing around an editor may move or fade by itself, because the keyboard and dictation are at work there. So nothing in a page has an entrance of its own. Only a failed save adds its card above the text. The note menu lies over the app and isn't part of a page: its card lifts and the menu rises.
- With reduced motion, `frontend/style/main.css` switches off every CSS animation and transition. What Rust moves frame by frame must check for itself.
- The home doesn't jump. Its panel keeps its height wherever it can, and is never lower than its lowest. Where it must be higher, it glides there and back as a page does, as long as `slide` and never past its place. The picture moves along by as much, at the same moment and in the same size, and what doesn't fit goes over the upper edge. Mavie is never cut off: before that, the page scrolls. The bottle and what else stands on the lower edge stay where they are.
- In the panel the old words are gone before the new ones can be read, which takes a quarter of a second in all. Everything is in its new place for the finger at once, so nobody waits for a movement: what is new can be tapped right away, and what is old can't any more. What says the same as before doesn't fade.
- Another place fades in over the old one, while Mavie goes from one to the other.
- A celebration, Mavie's words about a bottle, a bottle's undo and a screen that is loaded again change nothing about the panel's height.
- Mavie breathes, blinks and springs from pose to pose and from place to place; with reduced motion they are there at once. In a celebration they also leap. Whatever else moves them goes into `Motion` in `motion.rs`, which draws every frame only while something really moves, ten times a second at rest, and never while the app is hidden or a page covers the home.
- Celebrations, in `celebrations.rs`, are the only big movement: about a second and a half, over in one tap, and never with reduced motion. What flies in one lies over the scene and never moves anything else.

## Gestures

They feel like the iPhone's own: what is pulled stays under the finger, and nothing is decided until it lets go. Each one has a button that does the same, for VoiceOver and the keyboard.

- **Pulling a page down** closes it, from its header, or from its content when that is scrolled to the top. The page follows the finger, and the home comes into view above it. Let go beyond about a third of its height, or with a flick, it leaves as fast as the finger was. Otherwise, or when the touch is interrupted, it springs back. It always leads to the home, also from a page that was opened from another one. What was typed is kept.
- **Swiping an inner page back** from the left edge of the screen does what its arrow does. The page follows the finger, and the one below moves along. Let go beyond half of the width, or with a flick, it leaves; otherwise it springs back. Any other page has nothing to go back to, and stays where it is.
- **What is no pull**: a touch that began as a scroll, even when the list reaches its top, one that went sideways, one with a second finger, and one in a field that has text, where a finger moves the cursor.
- With reduced motion the page still follows the finger, but then it is gone or back at once.
- An inner page opens or closes the moment a finger or a button decides it, and its slide only shows that. When all pages leave for the home, they close once they are out of sight, with nothing in them within reach meanwhile, and a tapped push still brings them back. So a push, a new day or an answer in the middle of either leaves nothing half open.

- A tap or a hold may drift: nothing moves before the finger did by 10 pixels. But the browser is kept from scrolling from the first of them on wherever a pull or a swipe can begin, because an iPhone asks only once. The page then makes the tap itself, except for a field, which needs the browser's own.

They live in `page_gestures.rs`, with the distances and speeds. `page_layers.rs` has which pages are seen and where each belongs, and `page_motion.rs` how they move. Something in a page that takes a finger for itself, such as by being held, stops the touch from reaching the page, and first asks whether the page follows it already.

## Access

- Everything to tap is a real `<button>` or link with a name, and at least 44px in each direction.
- Focus rings draw only while navigating with a keyboard (`html[data-keyboard] :focus-visible` in `frontend/style/main.css` + `frontend/src/input.rs`), so programmatic focus in menus and sheets never flashes an outline during touch use on an iPhone. When shown, a focus ring is always seen whole: a row in a card with `overflow-hidden` draws it inside (`-outline-offset-3`) and gives first/last rows matching rounded corners (`first:rounded-t-group last:rounded-b-group` in a `SettingsGroup`) so the card doesn't clip the ring.
- A button that is only seen while the keyboard is on it, such as "Fechar" in a header, must not overlap its neighbours or change the header's height when focused (in the editor with large text it may, for want of room). Keep it in the header's flow (or in a reserved grid track, as `page_frame.rs` does) and give neighbouring text buttons `min-h-11.5` to match an `IconButton`'s `size-11.5`.
- What a gesture does, a button does too: holding a note opens the same menu as its "⋯", and pulling a page down is its "Fechar".
- Only what the owner writes can be selected (`frontend/style/main.css`): holding a finger on anything else does nothing, apart from a note, which opens its menu. Browser double-tap zoom and pinch zoom are disabled (`frontend/index.html`, `touch-action: pan-x pan-y` in `frontend/style/main.css`, and `frontend/src/input.rs`) so Mavie behaves like a native iOS app; text size still scales with the owner's system font size because all sizes are in `rem`.
- An answer goes away under the finger, so VoiceOver says what the home says in its place, by itself (`Spoken` in `home.rs`). What was there when the app opened isn't said, and what went wrong is said as an alert instead.
- Drawings are hidden from VoiceOver (`aria-hidden`). The one that says something of its own, the flowers, has its name in an element over the scene.
- What touches the edges of the screen keeps clear of the iPhone's safe areas. Behind the clock is a strip in the colour of what is right below it, so that both look like one: the picture's upper edge, which is the sky or the wall of a room, or the page over the home, as dark as a menu makes it. `StatusBar` gives it that colour, and iOS makes its clock dark or white to fit (`docs/iphone.md`). So the picture's upper edge has one flat colour, however tall the panel is: what the picture moves over it fades into that (`UpperEdge` in `scene.rs`). Whatever new can be there gets its case in `status_bar.rs`.
