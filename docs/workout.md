# Workouts

What binds changes to a Workout, from "Começar" to "Terminar". What it can start from is in `docs/workout-plan.md`.

- Starting counts nothing, only finishing does. No text of the app or of a push may say that starting, or a tap, already counts.
- All of it is `rules/src/workout.rs`. At most one runs, and finished ones are stored for good. `Workout::ends_at` alone says when one that was forgotten disappears: three hours after its start or the last set that was new, or at 04:00 if that is sooner. `handle` removes it before anything else, because an alarm can be late, and a kept screen hides it at that moment. Nobody hears of it.
- The day it counts for, and when that day ends, are fixed at its start, so that travelling moves neither. `FinishWorkout` carries that day too: if the Workout is gone when the request arrives, the owner still moved, and the day still gets its check-in. For one that is finished already it does nothing.
- It carries its own copy of the names and numbers of its exercises. `StartWorkout` brings the whole Routine as the owner saw it, so that the tap counts as it was meant, also when another device changed or deleted that Routine meanwhile. Nothing in a Workout is ever written back to a Routine.
- `SaveWorkout` names all that was tracked so far and never one set, so that a repeated one is harmless and a lost one is made good by the next. The last one to arrive wins. For a Workout that is gone or finished it does nothing, and `Screen::lacks` then says that it wasn't saved.
- A set that isn't done holds nothing. What is filled in for it comes from `WorkoutExercise::next_set`, and a number that the owner changed for it (`ChangedSet` in `frontend/src/workout_sets.rs`) lives only in the open app until the set is done.
- `WorkoutExercise::last_time` is looked up once, at the start, and kept in the Workout, so that what the owner does now is never their last time, and the app needs no backend to fill a set in. It shows what they did and nothing else: no total, no record, and no word on whether now is more or less.
- A weight is in whole grams (`Weight`), and 0 is none. An empty one is an answer like any other: nothing asks for it, and it holds for the sets that follow as a number does. What stands in the field always counts, so the field takes no letter that `Weight::typed` refuses.
- With body weight, a weight is only offered. "Adicionar peso" itself is kept nowhere: that one was added follows from the sets that have one.
- Nothing may tell what is left or was skipped, also not on finishing early.
- The phone makes the id (within 53 bits), so that a repeated start is harmless. Nothing remembers discarded or undone ones: the same request arriving again after that counts anew, as that of a plain check-in does.
- Starting takes back a skip and ends a Later, as the owner moves after all. Discarding brings neither back. Undoing the check-in of a day removes its finished Workouts too.
- A running one comes before every other situation, at night, on an Office Day and in a Vacation too, and ends none of them. Mavie is awake for it. The foot stays as it is, and no Proposal comes.
- Ask `Screen::can_start_workout` before offering to start one. It is no while the day has a check-in, but the rules take a start then too, from a screen that is out of date.
- Its picture is `Screen::workout_place`: the gym if that or the treadmill is ticked, otherwise outside, otherwise home.
- "Começar" opens the half sheet `StartSheet` (`frontend/src/workout.rs`), which has no address. It leads with the next Routine, and any other choice stands below. Without one that takes turns, it begins with moving without a Routine, and never sends the owner to make one. "Já me mexi" stays last in it, and is the plain check-in. Once a screen shows the Workout that was started there, its page opens. One that another device started opens nothing.
- The page (`Page::Workout`) has an address, so a reload stays there. Without a Workout it leads home, at once if it was opened that way, and otherwise by sliding away. The celebration waits until the page is gone, because it belongs to the home.
- While the owner types a weight, the page keeps the room that the keyboard covers empty (`covered_by_keyboard`), so that the button for the set stays above it and "Terminar" in sight.
