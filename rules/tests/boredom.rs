//! "What got boring?", which Mavie asks on a calm home after four days in a row on which the Nudges
//! for Movement got no response.

mod common;

use common::{Mavie, all_choices, answer, move_slot, pick, set_day, themes_at, write_fuel};
use jiff::Timestamp;
use mavie_rules::{
    Action::{
        self, AddBottle, AnswerBoredom, CheckIn, EndMeeting, InMeeting, Rest, SetOff, ShrinkTo,
        TakeBackSkip,
    },
    Answer::Skip,
    BoredomAnswer::{self, Anime, Close, NoteInEveryNudge, Times, WriteNote},
    DayKind::{Home, Office},
    Event::{self, AppOpened, Owner, PhoneGone, PhoneSaved},
    Habit::Movement,
    MovementPlace::{self, Outside},
    MovementSlot::AfterWork,
    Page, Proposal, Screen, Setting,
    Situation::Question,
    SubscriptionFingerprint,
    Theme::{
        self, BackAndForth, CharacterWorkout, DanceFloor, NewPlaylist, OldFavorite, SavedEpisode,
        WalkWithStory,
    },
    TinyVersion::AtHome,
};

// The 24th of December is a Thursday. The next Home Days are Friday to Sunday, the 25th to the
// 27th, and Tuesday, the 29th, with Nudges from 18:45 to 19:15. The 30th is an Office Day.

/// An owner whose alarms are all on time.
struct Life {
    mavie: Mavie,
    wake: Option<Timestamp>,
}

impl Life {
    /// With a phone that gets pushes, since the evening of the 24th.
    fn new() -> Self {
        let mut life = Self {
            mavie: Mavie::new(),
            wake: None,
        };
        life.then("2026-12-24 20:30", PhoneSaved(SubscriptionFingerprint(1)));
        life
    }

    fn then(&mut self, at: &str, event: Event) {
        self.mavie.alarms_until(at, self.wake);
        self.wake = self.mavie.event(at, event).next_wake;
    }

    fn asks(&self, at: &str) -> bool {
        let proposal = self.mavie.screen(at).proposal(&self.mavie.now(at));
        proposal == Some(Proposal::BoredomQuestion)
    }

    /// Whether Mavie asks when the owner opens the app then.
    fn asks_on_opening(&mut self, at: &str) -> bool {
        self.then(at, AppOpened);
        self.asks(at)
    }
}

#[test]
fn mavie_asks_after_four_days_without_a_response() {
    let mut life = Life::new();
    assert!(life.asks_on_opening("2026-12-30 09:00"));

    // On the 28th, there were only three.
    let mut life = Life::new();
    assert!(!life.asks_on_opening("2026-12-28 09:00"));
}

/// Whether Mavie asks on the 30th if these happened before.
fn asks_after(steps: &[(&str, Event)]) -> bool {
    let mut life = Life::new();
    for (at, event) in steps {
        life.then(at, event.clone());
    }
    life.asks_on_opening("2026-12-30 09:00")
}

#[test]
fn any_word_about_movement_after_the_first_nudge_is_a_response() {
    let responses: [&[Action]; 9] = [
        &[CheckIn(Movement)],
        &[pick(AfterWork)],
        &[answer(Skip)],
        &[answer(Skip), TakeBackSkip],
        &[SetOff],
        &[ShrinkTo(AtHome)],
        &[InMeeting, EndMeeting],
        &[Rest],
        &[set_day("2026-12-29", Office)],
    ];
    for actions in responses {
        // Long after the last Nudge, so that opening the app says nothing.
        let owner = |action: &Action| ("2026-12-29 21:00", Owner(action.clone()));
        let steps: Vec<_> = actions.iter().map(owner).collect();
        assert!(!asks_after(&steps), "{actions:?}");
    }
}

#[test]
fn moving_the_slots_is_a_response_too() {
    let moved = move_slot(AfterWork, "18:30");
    assert!(!asks_after(&[("2026-12-29 21:00", Owner(moved))]));
}

#[test]
fn choosing_where_to_move_is_one_only_once_a_nudge_went_out() {
    let place = MovementPlace::Outside;
    let turned_on = Action::Set(Setting::MovementPlace { place, is_on: true });
    let answered = [("2026-12-29 21:00", Owner(turned_on.clone()))];
    assert!(!asks_after(&answered));
    let too_early = [("2026-12-29 09:00", Owner(turned_on))];
    assert!(asks_after(&too_early));
}

#[test]
fn a_word_about_movement_counts_at_any_time_of_any_day() {
    let words: [&[Action]; 7] = [
        &[CheckIn(Movement)],
        &[SetOff],
        &[ShrinkTo(AtHome)],
        &[InMeeting, EndMeeting],
        &[Rest, TakeBackSkip],
        &[answer(Skip), TakeBackSkip],
        &[set_day("2026-12-31", Home)],
    ];
    for actions in words {
        // Before the first Nudge of a Home Day, and on an Office Day.
        for day in ["2026-12-27", "2026-12-28"] {
            let mut life = Life::new();
            for action in actions {
                life.then(&format!("{day} 09:00"), Owner(action.clone()));
            }
            assert!(!life.asks_on_opening("2026-12-30 09:00"), "{actions:?}");
        }
    }
}

#[test]
fn a_day_with_a_word_before_its_nudges_is_no_unanswered_one() {
    let mut life = Life::new();
    for day in ["25", "26", "27", "29"] {
        life.then(&format!("2026-12-{day} 18:30"), Owner(SetOff));
    }
    assert!(!life.asks_on_opening("2026-12-30 09:00"));
}

#[test]
fn picking_a_slot_before_the_first_nudge_answers_the_question_and_no_nudge() {
    let picks = ["25", "26", "27", "29"].map(|day| format!("2026-12-{day} 09:00"));
    let picks: Vec<_> = picks
        .iter()
        .map(|at| (at.as_str(), Owner(pick(AfterWork))))
        .collect();
    assert!(asks_after(&picks));
}

#[test]
fn what_is_said_about_something_else_is_none() {
    let day = "2026-12-27".parse().unwrap();
    assert!(asks_after(&[
        ("2026-12-25 12:00", AppOpened),
        ("2026-12-26 12:00", Owner(pick(AfterWork))),
        ("2026-12-27 21:00", AppOpened),
        ("2026-12-27 21:00", Owner(AddBottle { day, makes: 1 })),
        ("2026-12-29 21:00", Owner(write_fuel(1, "Subir a serra"))),
    ]));
}

#[test]
fn opening_the_app_within_an_hour_after_a_nudge_stands_for_a_tap() {
    for (at, asks) in [("18:46", false), ("20:15", false), ("20:16", true)] {
        let opened = asks_after(&[(&format!("2026-12-29 {at}"), AppOpened)]);
        assert_eq!(opened, asks, "{at}");
    }
}

#[test]
fn a_response_covers_the_nudges_after_it() {
    // The rest of the series comes all the same.
    assert!(!asks_after(&[("2026-12-29 18:46", Owner(SetOff))]));
}

#[test]
fn a_response_begins_the_count_anew() {
    let mut life = Life::new();
    life.then("2026-12-27 19:00", AppOpened);
    // Tuesday, then Friday to Sunday.
    assert!(!life.asks_on_opening("2026-12-30 09:00"));
    assert!(life.asks_on_opening("2027-01-04 09:00"));
}

#[test]
fn days_without_nudges_neither_count_nor_break_it() {
    let sunday = set_day("2026-12-27", Office);
    let mut life = Life::new();
    life.then("2026-12-27 09:00", Owner(sunday));
    assert!(!life.asks_on_opening("2026-12-30 09:00"));
    assert!(life.asks_on_opening("2027-01-04 09:00"));
}

#[test]
fn days_whose_pushes_did_not_arrive_do_not_count() {
    let phone = SubscriptionFingerprint(1);
    let lost = [
        ("2026-12-27 18:46", PhoneGone(phone)),
        ("2026-12-28 09:00", PhoneSaved(SubscriptionFingerprint(2))),
    ];
    assert!(!asks_after(&lost));

    // Nor those of a day with no phone at all from the start.
    let mut mavie = Mavie::new();
    let wake = mavie.event("2026-12-24 20:30", AppOpened).next_wake;
    let mut life = Life { mavie, wake };
    assert!(!life.asks_on_opening("2026-12-30 09:00"));
}

/// An owner whom Mavie asks as soon as they open the app on a calm home, from the 30th on.
fn bored() -> Life {
    let mut life = Life::new();
    life.then("2026-12-30 04:00", Event::AlarmFired);
    life
}

#[test]
fn it_waits_for_a_calm_home_that_is_no_comeback() {
    let mut life = Life::new();
    // They only come back on a Home Day, which has a Comeback.
    assert!(!life.asks_on_opening("2027-01-01 12:00"));
    life.then("2027-01-01 12:01", Owner(CheckIn(Movement)));
    // The check-in is for celebrating.
    assert!(!life.asks("2027-01-01 12:01"));
    assert!(life.asks_on_opening("2027-01-01 14:00"));

    let mut life = bored();
    assert!(!life.asks_on_opening("2026-12-30 20:00"), "Mavie sleeps");
    assert!(life.asks_on_opening("2026-12-31 09:00"));
}

#[test]
fn it_never_covers_the_question_of_the_day() {
    let mut life = bored();
    // Ends the Lapse, but Mavie still wants to know.
    life.then("2026-12-31 21:00", Owner(CheckIn(Movement)));
    assert!(!life.asks_on_opening("2027-01-01 09:00"));
    assert_eq!(life.mavie.situation("2027-01-01 09:00"), Question);

    life.then("2027-01-01 09:01", Owner(pick(AfterWork)));
    assert!(!life.asks("2027-01-01 09:01"));
    assert!(life.asks_on_opening("2027-01-01 09:10"));

    // Nor if the day brings one while it stands.
    let mut life = bored();
    life.then("2026-12-30 09:00", Owner(CheckIn(Movement)));
    life.then("2026-12-30 09:00", Owner(Action::UndoCheckIn(Movement)));
    life.then("2026-12-30 21:00", Owner(CheckIn(Movement)));
    assert!(life.asks_on_opening("2026-12-31 09:00"));
    life.then("2026-12-31 09:01", Owner(set_day("2026-12-31", Home)));
    assert!(!life.asks_on_opening("2026-12-31 09:02"));
    assert_eq!(life.mavie.situation("2026-12-31 09:02"), Question);
}

#[test]
fn only_opening_the_app_brings_it() {
    let mut life = bored();
    let day = "2026-12-30".parse().unwrap();
    life.then("2026-12-30 09:00", Owner(AddBottle { day, makes: 1 }));
    assert!(!life.asks("2026-12-30 09:00"));
    // Nor anything else in its place.
    let proposal = life.mavie.screen("2026-12-30 09:00");
    let proposal = proposal.proposal(&life.mavie.now("2026-12-30 09:00"));
    assert_eq!(proposal, None);
    assert!(life.asks_on_opening("2026-12-30 09:01"));
}

#[test]
fn it_stands_for_its_day_and_then_rests_for_two_weeks() {
    let mut life = bored();
    assert!(life.asks_on_opening("2026-12-30 09:00"));
    assert!(life.asks_on_opening("2026-12-30 19:59"));
    assert!(!life.asks("2026-12-31 09:00"));
    assert!(!life.asks_on_opening("2026-12-31 09:00"));

    // The four Home Days from the 1st to the 5th got no response either, nor any after them.
    assert!(!life.asks_on_opening("2027-01-07 09:00"));
    assert!(!life.asks_on_opening("2027-01-12 23:00"));
    assert!(life.asks_on_opening("2027-01-13 09:00"));
}

#[test]
fn a_response_while_it_rests_begins_the_count_anew() {
    let mut life = bored();
    assert!(life.asks_on_opening("2026-12-30 09:00"));
    life.then("2027-01-10 19:00", AppOpened);
    // Only the 12th since then.
    assert!(!life.asks_on_opening("2027-01-13 09:00"));
}

#[test]
fn it_leaves_the_home_alone_once_the_owner_does_something_there() {
    let mut life = bored();
    let to_home = set_day("2026-12-31", Home);
    // Such as on another phone, whose app doesn't know the question.
    life.then("2026-12-31 09:00", Owner(to_home.clone()));
    life.then("2026-12-31 09:00", Owner(CheckIn(Movement)));
    assert!(life.asks_on_opening("2026-12-31 09:10"));
    life.then("2026-12-31 09:11", Owner(Action::UndoCheckIn(Movement)));
    life.then("2026-12-31 09:12", Owner(CheckIn(Movement)));
    assert!(!life.asks("2026-12-31 09:12"));
    assert!(life.asks_on_opening("2026-12-31 09:30"));
}

#[test]
fn a_theme_waits_for_another_day() {
    let mut life = bored();
    assert!(life.asks_on_opening("2026-12-30 09:00"));
    let screen = life.mavie.screen("2026-12-31 09:00");
    assert_eq!(screen.proposal(&life.mavie.now("2026-12-31 09:00")), None);
    life.then("2026-12-31 09:00", AppOpened);
    let screen = life.mavie.screen("2026-12-31 09:00");
    let proposal = screen.proposal(&life.mavie.now("2026-12-31 09:00"));
    assert_eq!(proposal, Some(Proposal::Theme(NewPlaylist)));
}

const AT: &str = "2026-12-30 09:01";

/// One whom Mavie asks at [`AT`], after these on the evening before.
fn asked_after(actions: &[Action]) -> Life {
    let mut life = Life::new();
    for action in actions {
        life.then("2026-12-29 21:00", Owner(action.clone()));
    }
    assert!(life.asks_on_opening("2026-12-30 09:00"));
    life
}

fn say(answer: BoredomAnswer) -> Event {
    Owner(AnswerBoredom(answer))
}

#[test]
fn any_answer_or_closing_it_ends_it_for_two_weeks() {
    for answer in [Close, Times, WriteNote, Anime, NoteInEveryNudge(true)] {
        let mut life = asked_after(&[]);
        life.then(AT, say(answer));
        assert!(!life.asks(AT), "{answer:?}");
        assert!(!life.asks_on_opening("2026-12-30 09:02"), "{answer:?}");
        assert!(!life.asks_on_opening("2027-01-11 09:00"), "{answer:?}");
        assert!(life.asks_on_opening("2027-01-13 09:00"), "{answer:?}");
    }
}

#[test]
fn some_answers_lead_straight_to_where_it_is_changed() {
    assert_eq!(Times.leads_to(), Some(Page::Times));
    assert_eq!(WriteNote.leads_to(), Some(Page::WriteFuel));
    for answer in [
        Close,
        NoteInEveryNudge(true),
        // What only an older app still offers.
        Anime,
        BoredomAnswer::Theme(NewPlaylist),
    ] {
        assert_eq!(answer.leads_to(), None);
    }
}

#[test]
fn boring_messages_bring_the_notes_into_every_nudge_that_can_carry_one() {
    let about_messages = |life: &Life| life.mavie.screen(AT).answer_about_messages();
    // Without a note, there is one to write first.
    assert_eq!(about_messages(&asked_after(&[])), WriteNote);

    let mut life = asked_after(&[write_fuel(1, "Subir a serra")]);
    let in_every = |life: &Life| life.mavie.screen(AT).settings.note_in_every_nudge;
    assert!(!in_every(&life));
    assert_eq!(about_messages(&life), NoteInEveryNudge(true));
    life.then(AT, say(NoteInEveryNudge(true)));
    assert!(in_every(&life));

    // The next time, they come as they did before.
    assert_eq!(about_messages(&life), NoteInEveryNudge(false));
    assert!(life.asks_on_opening("2027-01-13 09:00"));
    life.then("2027-01-13 09:01", say(NoteInEveryNudge(false)));
    assert!(!in_every(&life));
}

fn themes_to_choose(life: &Life) -> Vec<Theme> {
    life.mavie.screen(AT).themes_to_choose
}

#[test]
fn a_boring_activity_brings_a_theme_of_the_owners_choice() {
    let mut life = asked_after(&[]);
    assert_eq!(
        themes_to_choose(&life),
        [NewPlaylist, SavedEpisode, OldFavorite]
    );

    life.then(AT, say(BoredomAnswer::Theme(OldFavorite)));

    // The fortnight began on the 24th.
    let theme = |at: &str| life.mavie.screen(at).theme;
    assert_eq!(theme(AT), Some(OldFavorite));
    assert_eq!(theme("2027-01-06 23:00"), Some(OldFavorite));
    assert_eq!(theme("2027-01-07 09:00"), None);
    // The fortnight gets no other, and the next one the first that had no turn yet.
    assert_eq!(offered(&mut life, "2026-12-31 09:00"), None);
    assert_eq!(offered(&mut life, "2027-01-07 09:00"), Some(NewPlaylist));
}

fn offered(life: &mut Life, at: &str) -> Option<Theme> {
    life.then(at, AppOpened);
    match life.mavie.screen(at).proposal(&life.mavie.now(at)) {
        Some(Proposal::Theme(theme)) => Some(theme),
        _ => None,
    }
}

#[test]
fn neither_a_declined_theme_nor_the_current_one_can_be_chosen() {
    for answer in [Action::DeclineTheme, Action::AcceptTheme] {
        let mut life = Life::new();
        assert_eq!(offered(&mut life, "2026-12-25 09:00"), Some(NewPlaylist));
        life.then("2026-12-25 09:01", Owner(answer(NewPlaylist)));
        assert!(life.asks_on_opening("2026-12-30 09:00"));
        assert_eq!(
            themes_to_choose(&life),
            [SavedEpisode, OldFavorite, BackAndForth]
        );
        // Such as from an old screen.
        life.then(AT, say(BoredomAnswer::Theme(NewPlaylist)));
        assert_eq!(themes_to_choose(&life), []);
    }
}

#[test]
fn a_theme_is_only_to_choose_while_mavie_offers_it() {
    // All but the last ones had their turn.
    let had = r#"["new_playlist", "saved_episode", "old_favorite", "back_and_forth",
        "surprise_machine", "walk_with_story"]"#;
    let mavie = Mavie::stored(&format!(
        r#"{{
            "remembers_since": "2026-12-01",
            "themes": {{ "count_from": "2026-12-24", "had": {had} }},
            "boredom": {{ "unanswered": ["2026-12-25", "2026-12-26", "2026-12-27", "2026-12-29"] }}
        }}"#
    ));
    let mut life = Life { mavie, wake: None };
    life.then("2026-12-30 09:00", AppOpened);
    assert_eq!(
        themes_to_choose(&life),
        [DanceFloor, NewPlaylist, SavedEpisode]
    );

    // The app can still show those that an older version had to choose from.
    life.then(AT, say(BoredomAnswer::Theme(CharacterWorkout)));
    assert_eq!(life.mavie.screen(AT).theme, Some(CharacterWorkout));
}

#[test]
fn the_themes_to_choose_need_no_place_that_is_not_ticked() {
    for choice in all_choices() {
        let mut life = Life::new();
        let chosen = life.mavie.choose_places("2026-12-24 20:30", &choice);
        life.wake = chosen.next_wake;
        assert!(life.asks_on_opening("2026-12-30 09:00"));
        let fitting = themes_at(&choice);
        assert_eq!(themes_to_choose(&life), fitting[..3], "{choice:?}");
    }

    // While the question stands.
    let mut life = asked_after(&[]);
    life.mavie.choose_places(AT, &[Outside]);
    life.then(AT, AppOpened);
    assert_eq!(
        themes_to_choose(&life),
        [NewPlaylist, BackAndForth, WalkWithStory]
    );
    life.then(AT, say(BoredomAnswer::Theme(WalkWithStory)));
    assert_eq!(life.mavie.screen(AT).theme, Some(WalkWithStory));
}

#[test]
fn two_are_to_choose_if_the_fortnight_had_one_of_only_three() {
    for choice in all_choices() {
        let mut life = Life::new();
        life.mavie.choose_places("2026-12-24 20:30", &choice);
        assert_eq!(offered(&mut life, "2026-12-25 09:00"), Some(NewPlaylist));
        assert!(life.asks_on_opening("2026-12-30 09:00"));
        let mut left = themes_at(&choice);
        left.retain(|theme| *theme != NewPlaylist);
        left.truncate(3);
        assert_eq!(themes_to_choose(&life), left, "{choice:?}");
        let is_small = [&[MovementPlace::Home][..], &[Outside]].contains(&&choice[..]);
        assert_eq!(left.len(), if is_small { 2 } else { 3 }, "{choice:?}");
    }
}

#[test]
fn a_tapped_theme_counts_also_if_the_places_changed_meanwhile() {
    // An app that is still open on another device shows what there was to choose before.
    for had in [false, true] {
        for before in all_choices() {
            let mut asked = Life::new();
            asked.mavie.choose_places("2026-12-24 20:30", &before);
            if had {
                assert_eq!(offered(&mut asked, "2026-12-25 09:00"), Some(NewPlaylist));
            }
            assert!(asked.asks_on_opening("2026-12-30 09:00"));
            for theme in themes_to_choose(&asked) {
                for after in all_choices() {
                    let mut mavie = asked.mavie.clone();
                    mavie.choose_places(AT, &after);
                    mavie.event(AT, say(BoredomAnswer::Theme(theme)));
                    let screen = mavie.screen(AT);
                    let words = format!("{theme:?} from {before:?} at {after:?}");
                    assert_eq!(screen.theme, Some(theme), "{words}");
                    assert_eq!(screen.proposal(&mavie.now(AT)), None);
                }
            }
        }
    }
}

#[test]
fn a_late_or_repeated_answer_changes_nothing() {
    let mut life = asked_after(&[write_fuel(1, "Subir a serra")]);
    life.then(AT, say(Close));
    life.then(AT, say(NoteInEveryNudge(true)));
    life.then(AT, say(BoredomAnswer::Theme(OldFavorite)));
    let screen = life.mavie.screen(AT);
    assert!(!screen.settings.note_in_every_nudge);
    assert_eq!(screen.theme, None);

    let mut life = asked_after(&[]);
    life.then("2026-12-31 09:00", say(BoredomAnswer::Theme(OldFavorite)));
    assert_eq!(life.mavie.screen("2026-12-31 09:00").theme, None);
}

#[test]
fn a_fresh_screen_tells_whether_an_answer_was_saved() {
    let mut life = asked_after(&[]);
    let lacks = |life: &Life, at: &str| {
        let action = AnswerBoredom(Close);
        life.mavie.screen(at).lacks(&action, &life.mavie.now(AT))
    };
    assert!(lacks(&life, AT));
    // The next day's proves nothing.
    assert!(!lacks(&life, "2026-12-31 09:00"));
    life.then(AT, say(Close));
    assert!(!lacks(&life, AT));
}

#[test]
fn an_older_backend_never_asks() {
    let life = asked_after(&[]);
    let mut older = serde_json::to_value(life.mavie.screen(AT)).unwrap();
    for field in ["asks_what_got_boring", "themes_to_choose"] {
        older.as_object_mut().unwrap().remove(field).unwrap();
    }
    let older: Screen = serde_json::from_value(older).unwrap();
    assert_eq!(older.proposal(&life.mavie.now(AT)), None);
}

#[test]
fn it_comes_before_the_target_review() {
    let mut life = Life::new();
    let mut proposed_on = |day: &str| {
        let at = format!("{day} 09:00");
        life.then(&at, AppOpened);
        life.mavie.screen(&at).proposal(&life.mavie.now(&at))
    };
    // Mondays, on which nothing else matters.
    assert_eq!(proposed_on("2027-01-04"), Some(Proposal::BoredomQuestion));
    proposed_on("2027-01-11");
    assert_eq!(proposed_on("2027-01-18"), Some(Proposal::BoredomQuestion));
    // Four full weeks are over, and the question rests.
    assert_eq!(proposed_on("2027-01-25"), Some(Proposal::TwoDays));
    assert_eq!(proposed_on("2027-02-01"), Some(Proposal::BoredomQuestion));
    assert_eq!(proposed_on("2027-02-03"), Some(Proposal::TwoDays));
}
