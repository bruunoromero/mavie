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
- Mavie has no stated gender, so their words about themselves avoid it: "Valeu", not "Obrigado". The owner's gender isn't assumed either.

## Colours

- Tailwind's own theme is switched off, so a class such as `bg-red-500` or `text-lg` does nothing. If a value is missing, add it to the theme under a name that says what it is for. Never write one into a component.
- `sheet`, `ink` (the text on it), `card`, `line`, and everything in the scene follow the sky, so any page is dark at night by itself. Never use `dark:` or `prefers-color-scheme`: the phone's light or dark setting is ignored.
- A strong note wears the action colour too: it is the owner's own fire. That, and its flower, is all that sets it apart, because marking a note must move nothing under the finger.
- Over the picture, text and icons are `on-sky`. On the action colour, they are `on-action`.
- Text must be easy to read in all four skies: a contrast of at least 4.5 to 1.

## Type

One font, Fredoka: `title` for what a screen says, `fuel` for the owner's words when they are what the screen is about (on the home that is only a Comeback; anywhere else there they support the action and are `body`), `button` for the main action and the time in a `Choice`, `lead` for the line below a title, `body` for the rest, and `small` for what is secondary. Nothing is smaller, and inputs are at least 16px.

Sizes are in rem and boxes have a minimum height, never a fixed one, so that larger text fits. The one exception is the field of the note editor: it scrolls inside, and its height is fixed so that the buttons stay above the keyboard.

Fredoka's "í" leans over the letter after it, and its accent runs into a tall one: "aí!" looks broken. In our own words, avoid "í" right before "!", "?", "l", "b" and the like.

## Patterns

They are components in `frontend/src/`. Use them rather than repeating their classes, and add a missing one with the first screen that needs it.

| Pattern | Component | For |
| --- | --- | --- |
| Scene | `Scene` in `scene.rs` | The picture, filling what the sheet leaves free |
| Places | `places.rs` | Where Mavie is in the scene when not on the hill: `Room` while the owner can't go and picks what to do instead, `Gym` with shoes on, for a Tiny Version there or on the treadmill; `Mat` for ten minutes at home; `Trail`, a path through flat land under the open sky, with shoes on, for a walk outside. While the owner is on their way, and already while they choose something smaller, it is where the way leads (`Screen::way_leads_to`). The window has the sky of the moment. What must be seen stays between 80 and 320 of the square's width, or a tall phone cuts it off |
| Flowers | `Flowers` and `FlowersInWords` in `flowers.rs` | This week: the days the owner moved, as `Screen::flowers` says, with as many places as the target, three unless the owner changed it. Its words are for VoiceOver, and like those of a check-in they are only ever about what has bloomed. None while there is no screen, because fewer than before would look like a loss |
| Mavie | `Mavie` in `mavie.rs` | The one drawing of them. Give it another `Pose` (`motion.rs`) and they move there |
| Sheet | `Sheet` in `components.rs` | What there is to say and do, over the lower edge of the scene. What comes into it rises |
| Message | `Message` in `components.rs` | Title, lead and actions of a sheet, or of a page that has nothing else. A Comeback has the owner's words before the lead |
| Foot | `Foot` in `foot.rs` | Below what matters now, the same in every situation: the bottle on the left, and beside it a place for something quiet, which is the note of the day where there is one, and, once it is time, the way to the question about meals (`meals.rs`), with the note back above it once that has an answer. What else needs a way in on every home goes into that place. Mavie's words about a bottle cover it for ten seconds, and it always has room for them, so that nothing above moves |
| Proposal | `ProposalCard` in `proposal.rs` | What Mavie suggests on a calm home, such as two days a week: outlined only, between what matters now and the foot, with two answers of equal weight. After one, Mavie says a few words in the same room, so that nothing moves |
| Bottle | `BottleButton` in `water.rs` | One tap for one bottle, with today's count. It always adds, and the undo is beside it, so that a second tap by accident takes nothing back. Its fill is the only answer that moves. Its outline and the water's surface are `ink`, because the water alone is too pale on the light sheets |
| Banner | `Banner` and `BannerAction` in `components.rs` | What matters whatever the owner came for, such as pushes that stopped: over the scene, or above a page's content. Its action isn't in the action colour, because the screen has its own. Over the scene it rises, on a page it is simply there |
| Small scene | `Vignette` in `scene.rs` | Mavie on a page that has little else to show |
| Page | `PageFrame` and `PageBody` in `page_frame.rs` | A place of its own, sliding up over the hill, with a title. It takes the whole screen below the clock, in one colour with the strip there, and has round corners only while it is away from its place. One tap on its X closes it, and so does pulling it down (see Gestures). The line and the shadow around it set it apart from the home's sheet, which has the same colour |
| Inner page | The same | A page that was opened from another page, such as the times from the settings, or a note from the list. It slides in from the right, over that page, and has a back arrow on the left in place of the X. A "Fechar" after the arrow leads straight home, as pulling the page down does: VoiceOver finds it, and it is only seen while the keyboard is on it. The page below stays where it was left. The same page is an ordinary one, with its X, when it was opened from the home or by a tapped push |
| Dock | `Dock` in `components.rs` | Keeps the main action of a page that scrolls in view |
| Note card | `Note` in `fuel_list.rs` | One of the owner's notes |
| Note menu | `NoteMenu` and `NoteMenuView` in `note_menu.rs` | What can be done with a note, apart from marking it: held, or tapped on its "⋯", the card lifts and the rest dims. The menu stands below the card, which gives way so that both fit, and a tap anywhere else only closes it. What Mavie says after copying is simply there, above the dock, for a moment, and moves nothing |
| Quote | `Quote` in `components.rs` | The owner's words, where they come up by themselves. A very long note is cut off, and shows more of itself where the screen is about it |
| Settings | `SettingsSection`, `SettingsGroup`, `SettingsRow`, `SettingsText` and `SettingsAction` in `components.rs` | A subject with its heading, the card around its rows, and the rows: what is set, a word about it, and what a tap does, with the value it changes if there is one. A row to tap is of `medium` weight, one to read isn't |
| Setting fields | `TimeField`, `NumberField`, `PickField` and `SwitchField` in `setting_fields.rs` | A value to change in place, always in view, with the phone's own way to pick it. Saved at once. If it can't be, Mavie says so right below it, with one tap to take what works and one to leave it. A switch that can't be stays as it is, so there is nothing to answer. What is on is filled with `ink`, as for the weekdays |
| Weekdays | `HomeWeekdaysSetting` in `days.rs` | Seven switches in a row, wrapping when the text is large. What is on is filled with `ink`, never the action colour |
| Main action | `MainAction` in `components.rs`, or `MainLink` where it leaves the app | The one thing a screen is for |
| Choices | `Choices` and `Choice` in `components.rs` | Answers of equal weight to what a screen asks, side by side, such as the Movement Slots. Never in the action colour |
| Short choices | `ShortChoices` in `components.rs`, with a short `Choice` for each | Three answers of a word or two, in smaller letters so that they stand side by side from 375px on. They wrap when the text is large |
| Choice list | `ChoiceList` in `components.rs`, with a `Choice` for each | The same, one below the other: for answers that need a line each, with a second one for what follows if there is something to say, and for three that are too long to stand side by side |
| Quiet action | `QuietAction` in `components.rs` | The way out, or back; also what can be done with one of many things. In a sheet it is plain and centred below the rest, and so is "Hoje é diferente" above the way out, because it only leads on |
| Pair | `ActionPair` in `components.rs` | Two quiet actions of equal weight, such as on an Office Day or below a proposal: equal halves with a thin outline, as wide as the card or the choices above them, and one below the other once a label is too long for its half. A way out is never half of a pair: it stays plain and centred below. "Deixar como está", when a time can't be, is no way out but one of two answers, and so may be a half. Not for a banner, the row below the note editor or a note card, which have rows of their own |
| Icon button | `IconButton` in `components.rs` | A place to go, over the scene or in a page's header |

What stands at an edge lines up by what is seen, not by the room to tap: the drawing of an icon, a label without an outline or the circle of a weekday ends where the content does, and the room around it reaches further.

## Motion

- `press` for the answer to a finger, `quick` for small changes, `slide` for what comes into place, with the `spring` curve.
- A page that opens over the home slides up, and an inner one slides in from the right while the page below moves along a little. One that a finger let go goes on as fast as the finger was, for at most 300 ms, with a curve that begins at that speed: both are in `page_motion.rs`. One that a button moves takes as long as `slide`, with that same curve, because `spring` would go past its place and show a gap. Each leaves the way it came, whether by a button, by a finger or because a note was saved. When a page takes the place of another, as after a tapped push, it is there at once. Only whole pages move: nothing around an editor may move or fade by itself, because the keyboard and dictation are at work there. So nothing in a page has an entrance of its own. Only a failed save adds its card above the text. The note menu lies over the app and isn't part of a page: its card lifts and the menu rises.
- With reduced motion, `frontend/style/main.css` switches off every CSS animation and transition. What Rust moves frame by frame must check for itself.
- Mavie breathes, blinks and springs from pose to pose; with reduced motion they only change pose. In a celebration they also leap. Whatever else moves them goes into `Motion` in `motion.rs`, which draws every frame only while something really moves, ten times a second at rest, and never while the app is hidden or a page covers the home.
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
- What a gesture does, a button does too: holding a note opens the same menu as its "⋯", and pulling a page down is its "Fechar".
- Only what the owner writes can be selected (`frontend/style/main.css`): holding a finger on anything else does nothing, apart from a note, which opens its menu.
- An answer goes away under the finger, so VoiceOver says what the home says in its place, by itself (`Spoken` in `home.rs`). What was there when the app opened isn't said, and what went wrong is said as an alert instead.
- Drawings are hidden from VoiceOver (`aria-hidden`). The one that says something of its own, the flowers, has its name in an element over the scene.
- What touches the edges of the screen keeps clear of the iPhone's safe areas. Behind the clock is a strip in the colour of what is right below it, so that both look like one: the picture's upper edge, which is the sky or the wall of a room, or the page over the home, as dark as a menu makes it. `StatusBar` gives it that colour, and iOS makes its clock dark or white to fit (`docs/iphone.md`). So the picture's upper edge has one flat colour, however tall the sheet is, and whatever new can be there gets its case in `status_bar.rs`.
