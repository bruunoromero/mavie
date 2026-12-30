# Workouts

What binds changes to a Workout, from "Começar" to "Terminar". What it can start from is in `docs/workout-plan.md`.

- Starting counts nothing. Finishing does, and so does one that ends by itself with at least one set. No text of the app or of a push may say that starting, or a tap, already counts.
- All of it is `rules/src/workout.rs`. At most one runs, and finished ones are stored for good. `RunningWorkout::ends_at` alone says when one that was forgotten ends: three hours after its start or the last tap on a set, by when that was and not when it arrived, or at 04:00 if that is sooner. With a set it then counts, without a celebration, and without one nothing is left of it. Nobody hears of either.
- `end_forgotten` does that before anything else in `handle` and in `screen`, because an alarm can be late. A screen that the app kept moves on by `Screen::after_forgotten`, which `frontend/src/clock.rs` asks, also without a signal. Both must show the same.
- A day counts by its finished Workouts themselves, and `State::check_ins` holds only what the owner said without the app. Ask `has_moved` in `rules/`, never one of the two alone. `Screen::counted` has all that makes today count, in order. A check-in on a day that counts changes nothing, so it can only be the first.
- More than one a day is welcome, with one flower. Only what made the day count is celebrated.
- Undoing takes back the last of them (`Screen::undo`). The action names it, so that a repeated one takes back nothing more, and the day counts while another is left. The app asks first if sets go with it. While another is left, the button says "Desfazer o último", because nothing else on the home would change.
- The day it counts for, and when that day ends, are fixed at its start, so that travelling moves neither. `FinishWorkout` carries that day too: if the Workout is gone when the request arrives, the owner still moved, and it counts as a finished one without exercises. Sets that come later go into it, so that there is one thing to undo. For one that is finished already it does nothing.
- It carries its own copy of the names and numbers of its exercises. `StartWorkout` brings the whole Routine as the owner saw it, so that the tap counts as it was meant, also when another device changed or deleted that Routine meanwhile. Nothing in a Workout is ever written back to a Routine.
- `SaveWorkout` names all that was tracked so far and never one set, so that a repeated one is harmless and a lost one is made good by the next. How it comes together with what is stored is below.
- A set that isn't done holds nothing. What is filled in for it comes from `WorkoutExercise::filled_in`: how many from the Routine, so that changing the plan is felt in the next Workout and a tired last set isn't, and only the weight from last time. A number that the owner changed (`Tracking` in `frontend/src/workout_sets.rs`) is only on the phone until the set is done with it, also while they are at another exercise.
- Any exercise can be the current one, and the Workout goes on from there. Where the owner went is only on the phone until they track something there, and is stored with that (`RunningWorkout::go_to`). After the last set of one comes `RunningWorkout::next_open`: the first after it that has a set to do, and after the last one those that were left before. Nothing says that they were left, and "Terminar" is always as near.
- Sets keep their places, so any that is done can be corrected or taken back, and that changes no other. The weight of the set that was done last goes on to those still to do. `last_done` remembers which that was, because one that was taken back can be done after a later one.
- Where the owner went holds until another device brings something new, which says itself where they are (`Screen::go_on_with_workout`). So does which set they correct.
- One that was taken back may have been marked too early, so on that phone it keeps the numbers it had.
- `WorkoutExercise::last_time` is looked up once, at the start, and kept in the Workout, so that what the owner does now is never their last time, and the app needs no backend to fill a set in. It shows what they did and nothing else: no total, no record, and no word on whether now is more or less.
- A weight is in whole grams (`Weight`), and 0 is none. An empty one is an answer like any other: nothing asks for it, and it holds for the sets that follow as a number does. What stands in the field always counts, so the field takes no letter that `Weight::typed` refuses.
- With body weight, a weight is only offered. "Adicionar peso" itself is kept nowhere: that one was added follows from the sets that have one.
- Nothing may tell what is left or was skipped, also not on finishing early.
- The phone makes the id (within 53 bits), so that a repeated start is harmless. `State::deleted_workouts` remembers those that were discarded or undone, so that neither a late start nor a late set brings one back. Only a late "Terminar" still counts, as a plain check-in does.
- Starting takes back a skip and ends a Later, as the owner moves after all. Discarding brings neither back.
- A running one comes before every other situation, at night, on an Office Day and in a Vacation too, and ends none of them. Mavie is awake for it. The foot stays as it is, and no Proposal comes.
- Ask `Screen::can_start_workout` before offering to start one. It is yes on a day that counts too, where only a quiet "Começar agora" leads there.
- Its picture is `Screen::workout_place`: the gym if that or the treadmill is ticked, otherwise outside, otherwise home.
- "Começar" opens the half sheet `StartSheet` (`frontend/src/workout.rs`), which has no address. It leads with the next Routine, and any other choice stands below. Without one that takes turns, it begins with moving without a Routine, and never sends the owner to make one. "Já me mexi" stays last in it, and is the plain check-in. It isn't there on a day that counts, where it would do nothing. The sheet closes once the day begins to count, because the celebration needs the home. Once a screen shows the Workout that was started there, its page opens. One that another device started opens nothing.
- The page (`Page::Workout`) has an address, so a reload stays there. Without a Workout it leads home, at once if it was opened that way, and otherwise by sliding away. The celebration waits until the page is gone, because it belongs to the home.
- While the owner types a weight, the page keeps the room that the keyboard covers empty (`covered_by_keyboard`), so that the button for the set stays above it and "Terminar" in sight.

## Without a signal

- Marking, correcting and taking back a set, and going to another exercise, never wait for a request or for `busy`. `Backend::track` shows it, keeps it on the phone (`frontend/src/unsaved.rs`) and sends it by itself, beside any other request. A save that fails says nothing and is tried again: every five seconds, and when the app opens, comes back or is online again.
- What isn't saved is under a key of its own for each Workout, and goes only once the backend took it or the owner discarded the Workout. A new build waits for it.
- While a Workout runs, its last screen is kept on the phone too, so that the app opens with it at once, and shows it when no other can be loaded. Every new screen is brought together with what isn't saved (`Unsaved::complete`), so an older answer takes no set away. Another action that fails meanwhile says "couldn't save", also if only its answer got lost.
- Finishing needs the backend. What was tracked goes first, and only then the end. Without a signal the Workout stays open and Mavie says why.
- The second of two quick taps on the button for a set is dropped (`SAME_TAP_MS`), because nothing else keeps it from marking the next set.

## Late, and on two devices

- Each set has the moment of the last tap on it (`WorkoutExercise::changed`), also if that took it back. One without a moment was never touched. So a set that was taken back is told from one that the other device never had, and `RunningWorkout::take_later` brings both together in any order: for each set, the later tap counts. The app and the backend both use only that.
- That goes by the clocks of the phones. A tap is always later than all that its phone knew of, so a wrong clock can't undo what the owner sees themselves change.
- What arrives late for one that ended by itself goes in all the same. If its sets say that it hadn't ended, it runs on, also if the backend had removed it for having none. Otherwise it counts for its day, without a celebration, and stands where it began in the order of all, which the turn goes by. If another one runs by then, that goes on.
- What arrives for one that was finished is added to it. For one that was discarded or undone, only a set that was tapped after that brings it back: the owner went on with it on another device.
