# Workouts

What binds changes to a Workout, from "Começar" to "Terminar". What it can start from is in `docs/workout-plan.md`.

- Starting counts nothing, only finishing does. No text of the app or of a push may say that starting, or a tap, already counts.
- All of it is `rules/src/workout.rs`. At most one runs, and finished ones are stored for good. `Workout::ends_at` alone says when one that was forgotten disappears: three hours after its start, or at 04:00 if that is sooner. `handle` removes it before anything else, because an alarm can be late, and a kept screen hides it at that moment. Nobody hears of it.
- The day it counts for, and when that day ends, are fixed at its start, so that travelling moves neither. `FinishWorkout` carries that day too: if the Workout is gone when the request arrives, the owner still moved, and the day still gets its check-in. For one that is finished already it does nothing.
- The phone makes the id (within 53 bits), so that a repeated start is harmless. Nothing remembers discarded or undone ones: the same request arriving again after that counts anew, as that of a plain check-in does.
- Starting takes back a skip and ends a Later, as the owner moves after all. Discarding brings neither back. Undoing the check-in of a day removes its finished Workouts too.
- A running one comes before every other situation, at night, on an Office Day and in a Vacation too, and ends none of them. Mavie is awake for it. The foot stays as it is, and no Proposal comes.
- Ask `Screen::can_start_workout` before offering to start one. It is no while the day has a check-in, but the rules take a start then too, from a screen that is out of date.
- Its picture is `Screen::workout_place`: the gym if that or the treadmill is ticked, otherwise outside, otherwise home.
- "Começar" opens the half sheet `StartSheet` (`frontend/src/workout.rs`), which has no address. "Já me mexi" in it is the plain check-in. Once a screen shows the Workout that was started there, its page opens. One that another device started opens nothing.
- The page (`Page::Workout`) has an address, so a reload stays there. Without a Workout it leads home, at once if it was opened that way, and otherwise by sliding away. The celebration waits until the page is gone, because it belongs to the home.
