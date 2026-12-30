# The Workout Plan

What binds changes to the Workout Plan, its Routines and the list of exercises.

- The list is `Exercise` in `rules/src/exercise.rs`, in the order in which the owner sees it, with all that is known about each. Its words are in the locale file, and `frontend/src/exercises.rs` leads from one to the other. The names of the enum are stored: one that goes or changes needs a step (`docs/stored.md`). An exercise with new facts, such as another place, changes no Routine that has it.
- What tells an exercise from all others, for good, is its name in the enum or, for `Exercise::Own`, the owner's own words. So those words are never changed once they are stored, or whatever goes by the same exercise no longer finds it.
- The treadmill is a Movement Place of its own and not part of the gym, so that Mavie never names one that the owner doesn't use.
- Picking is a `RoutineDraft` (`rules/src/routine.rs`). What the Routine had stays first, in its order and with its numbers, also when it was tapped away and back. A new exercise arrives with what `Exercise::amount` says.
- `ExerciseSearch` (`rules/src/own_exercises.rs`) decides what is found, what is the same name, and what can be a new one. The backend doesn't know the words of the list, so only the app keeps the owner from adding "Leg press" again; among those of the owner's own, `handle` does.
- `CreateExercise` is saved at once, without the Routine, so that the exercise stays in the list also if picking is given up. Only when a screen shows it is it picked and the field emptied. If it is there under another spelling, that one is picked.
- A name that is too long is refused with a reason, and never cut, also by the field.
- What is typed in the search is kept in `localStorage` as well. Saving or giving up what was picked empties it, unless it finds nothing: then it can only be a name that wasn't added yet, and waits in the field for the next time. So the cross needn't ask about it.
- `WriteRoutine` names all that the Routine has then, and the phone makes its id (within 53 bits, as for a note), so that a repeated one is harmless. It also names what the Routine was before (`RoutineChange`), and does nothing once that is no longer so. `DeleteRoutine` does the same. So no device undoes in silence what another one changed: the app says it (`Screen::is_overtaken`), and shows what is there. Never save a Routine without that.
- A Routine without exercises is never kept. The rules ignore one, instead of deleting what was there, and the sheet can't be confirmed without any.
- What is picked joins what another device changed meanwhile (`Screen::go_on_with`), as soon as a screen shows it: the owner sees both in the sheet, and nothing is taken out that they didn't tap away.
- Changes of numbers, order and name go through `Changes` (`frontend/src/setting_fields.rs`), as settings do. The pages show what the owner wants at once (`Changes::routine`), and quick taps wait together as one change. If a save fails, that wish goes and the page shows what is saved. Only a typed name stays in its field, and on the phone, until it is saved.
- The limits and steps of the numbers are in `AmountPart` (`rules/src/exercise.rs`), and the app only asks whether there is a next step.
- Which Routine and exercise are open is kept in the phone's `localStorage` (`OpenRoutine` in `frontend/src/routine_page.rs`), never in the address, which only names the page. Once one is gone, its page closes, whoever deleted it.
- The three lines that a finger drags a row by keep the touch from the page (`frontend/src/reorder.rs`), or it would be pulled down. The new order is saved when the finger lets go, before anything has slid into place.
- The app has the word in the name of a new Routine, the rules choose its letter (`Screen::new_routine`), and what is stored is the whole name.
- What is picked is kept in the phone's `localStorage` (`Picking` in `frontend/src/routine_picker.rs`) until a screen shows it saved, because a save that fails drops the screen, and signing in again leaves the page. The sheet is there exactly as long as that draft, but only over the plan or a Routine. A Routine that was just made opens. So it comes back with the page, and an app that starts at home opens it if something was picked. It hangs beside the pages and not in one, or a dropped screen would take it away.
- A Workout copies what it needs of its Routine at its start, so no change here touches one (`docs/workout.md`).
- Whose turn it is follows from the stored Workouts and is stored nowhere (`WorkoutPlan::next`): the Routine after the newest that a Workout started from and that is still there, or else the first. `in_turn` alone says which Routines take turns.
- The plan has no weekdays, and nothing may suggest any.
