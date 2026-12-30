# What is stored

What binds a change to `State`, or to anything in it. Installing the app again doesn't bring back what the backend stored: the owner's notes, days, check-ins and settings. A state that can't be read is the worst that can happen: the owner has no Mavie at all.

- After every change, the state that is stored now still loads, with all of it.
- A field that nothing reads any more simply goes, because loading skips it.
- A new field needs a serde default.
- A stored name that changes, or goes from an enum, needs a step that moves what is stored: a small one, in `rules/src/stored_names.rs`, tested with a state that the version online really stored (`rules/tests/stored_before.rs`). Names are stored where you may not expect it, such as `Message`, for whose turn each wording is.
- A name inside a map or a list, such as whose turn a wording is, makes the whole state unreadable once it is gone from its enum.
- Remove that step and its test once the version with it was online for two weeks (`stored_names.rs` says why).
- `npm run simulate -- 300 origin/main` lets made-up owners live with the version online, and go on with yours. It fails if a state doesn't load, and shows which pushes differ. CI runs it for every push.
- Drafts of notes, and Workouts with sets that aren't saved, are stored on the phone, and must still load too (`docs/fuel.md`, `docs/workout.md`): a new field of `RunningWorkout` needs a default as well. What is being picked for a Routine, which one is open and its unsaved name, and what is typed to find or name an exercise, the numbers of sets that aren't done and the last screen of a running Workout, are stored there too, but what a new version can't read of those is only dropped.
