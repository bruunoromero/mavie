//! What a push says changes from one to the next, so that it doesn't become wallpaper.

use crate::common;

use common::{Mavie, pick, with_notes, write};
use mavie_rules::{
    Action::{CheckIn, DeleteFuel, Later},
    Amount::Minutes,
    Event::{AlarmFired, AppOpened},
    Exercise::{self, Plank, Treadmill, Walk},
    FuelId,
    Habit::Movement,
    Message::{self, Meals, NudgeAfter, NudgeBefore, NudgeComeback, NudgeFirst, NudgeLast},
    MovementPlace::{self, Gym, Home, Outside},
    MovementSlot::Lunch,
    Push, Routine,
};
use serde_json::Value;
use std::sync::LazyLock;

/// Home Days.
const DAYS: [&str; 7] = [
    "2026-12-25",
    "2026-12-26",
    "2026-12-27",
    "2026-12-29",
    "2027-01-01",
    "2027-01-02",
    "2027-01-03",
];

/// What goes out on these days if the owner moves only after the last nudge for lunch.
fn sent(mavie: &mut Mavie, days: &[&str]) -> Vec<Push> {
    let mut sent = Vec::new();
    for day in days {
        let picked = mavie.owner(&format!("{day} 09:00"), pick(Lunch));
        sent.extend(mavie.alarms_until(&format!("{day} 13:30"), picked.next_wake));
        let moved = mavie.owner(&format!("{day} 13:31"), CheckIn(Movement));
        sent.extend(mavie.alarms_until(&format!("{day} 23:59"), moved.next_wake));
    }
    sent.into_iter().map(|(_, push)| push).collect()
}

/// The wordings of the pushes with this message, in order.
fn wordings(sent: &[Push], message: Message) -> Vec<u8> {
    let with_message = sent.iter().filter(|push| push.message == message);
    with_message.map(|push| push.wording).collect()
}

#[test]
fn each_message_says_all_it_can_before_it_repeats_itself() {
    let sent = sent(&mut Mavie::new(), &DAYS);

    assert_eq!(wordings(&sent, NudgeFirst), [1, 2, 3, 4, 5, 1, 2]);
    assert_eq!(wordings(&sent, NudgeBefore), [1, 2, 3, 4, 5, 6, 1]);
    // The fourth names the gym, and there is no next Routine.
    assert_eq!(wordings(&sent, NudgeAfter), [1, 2, 3, 5, 6, 7, 1]);
    assert_eq!(wordings(&sent, Meals), [1, 2, 3, 4, 1, 2, 3]);
}

#[test]
fn the_words_that_messages_share_with_a_note_take_turns_of_their_own() {
    let mut mavie = with_notes(&["Subir a serra"]);

    let mut sent = sent(&mut mavie, &DAYS[..3]);

    sent.retain(|push| push.note.is_some());
    let said: Vec<_> = sent.iter().map(|it| (it.message, it.wording)).collect();
    // The two share those words.
    let expected = [
        (NudgeBefore, 1),
        (NudgeLast, 2),
        (NudgeBefore, 3),
        (NudgeLast, 4),
        (NudgeBefore, 1),
        (NudgeLast, 2),
    ];
    assert_eq!(said, expected);

    // Without a note, they start with their own first words.
    mavie.owner("2026-12-29 09:00", DeleteFuel(FuelId(1)));
    mavie.owner("2026-12-29 09:00", pick(Lunch));
    mavie.event("2026-12-29 12:45", AlarmFired);
    let push = mavie.event("2026-12-29 12:55", AlarmFired).pushes.remove(0);
    assert_eq!((push.message, push.wording), (NudgeBefore, 1));
}

#[test]
fn a_message_with_a_title_of_its_own_above_a_note_has_one_turn_with_and_without() {
    let mut mavie = with_notes(&["Subir a serra"]);
    // More of the words fit it than fit no Routine.
    let tiny = Routine {
        is_tiny: true,
        ..routine(Gym, &[Treadmill])
    };
    mavie.owner("2026-12-25 09:00", write(tiny));
    // Nobody checks in, so every day from the 29th on is in a Lapse.
    let picked = mavie.owner("2026-12-25 09:00", pick(Lunch));

    let sent = mavie.alarms_until("2027-01-03 23:59", picked.next_wake);

    let nudges: Vec<_> = sent
        .into_iter()
        .map(|(_, push)| push)
        .filter(|push| push.message == NudgeComeback)
        .collect();
    let with_note: Vec<_> = nudges.iter().map(|push| push.note.is_some()).collect();
    assert_eq!(with_note[..4], [false, true, false, true]);
    let said = wordings(&nudges, NudgeComeback);
    assert_eq!(said, [1, 3, 4, 5, 1, 3, 4, 5, 1, 3, 4, 5, 1, 3, 4, 5]);
}

#[test]
fn only_a_push_that_goes_out_uses_up_a_turn() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-25 09:00", pick(Lunch));
    mavie.event("2026-12-25 12:45", AlarmFired);
    // The alarm is so late that the others are over, and it repeats.
    mavie.event("2026-12-25 13:50", AlarmFired);
    mavie.event("2026-12-25 13:50", AlarmFired);

    let sent = sent(&mut mavie, &DAYS[1..2]);

    assert_eq!(wordings(&sent, NudgeFirst), [2]);
    assert_eq!(wordings(&sent, NudgeBefore), [1]);
    assert_eq!(wordings(&sent, NudgeLast), [1]);
}

/// The words of all pushes, by message.
fn locale() -> &'static Value {
    static PUSH: LazyLock<Value> = LazyLock::new(|| {
        let file = include_str!("../../frontend/locales/pt-BR.json");
        let mut locale: Value = serde_json::from_str(file).unwrap();
        locale["push"].take()
    });
    &PUSH
}

#[test]
fn no_text_and_no_push_names_a_meeting() {
    let file = include_str!("../../frontend/locales/pt-BR.json").to_lowercase();

    assert!(!file.contains("reuni"));
}

#[test]
fn only_the_question_asks_the_owner_to_choose() {
    for (name, words) in locale().as_object().unwrap() {
        let asks = words.to_string().to_lowercase().contains("escolh");
        assert_eq!(asks, name == "question", "{name}");
    }
}

/// How many wordings there are, counted from 1 without a gap, each with all of `parts`.
fn written(words: &Value, parts: &[&str]) -> usize {
    let words = words.as_object().unwrap();
    for number in 1..=words.len() {
        let wording = &words[&format!("wording_{number}")];
        for part in parts {
            assert_ne!(wording[part].as_str().unwrap_or_default(), "", "{words:?}");
        }
    }
    words.len()
}

#[test]
fn the_locale_file_has_as_many_wordings_as_the_rules_choose_from() {
    let locale = locale();
    let shared = written(&locale["with_note"], &["title", "body"]);
    for (name, words) in locale.as_object().unwrap() {
        if ["with_note", "unknown"].contains(&name.as_str()) {
            continue;
        }
        let message: Message = serde_json::from_value(name.as_str().into()).unwrap();
        let alone = written(words, &["title", "body"]);
        assert_eq!(usize::from(message.wordings(false)), alone, "{name}");
        let has_own = words["wording_1"].get("title_with_note").is_some();
        let with_note = if has_own {
            written(words, &["title_with_note"])
        } else {
            shared
        };
        let chosen = usize::from(message.wordings(true));
        assert_eq!(chosen, with_note, "{name} with a note");
    }
}

#[test]
fn a_title_above_a_note_fits_on_one_line_and_the_note_is_below_it() {
    let locale = locale();
    let wordings = locale.as_object().unwrap().values();
    let wordings = wordings.flat_map(|words| words.as_object().unwrap().values());
    let own = wordings.filter_map(|wording| wording.get("title_with_note"));
    let shared: Vec<_> = locale["with_note"].as_object().unwrap().values().collect();
    let titles = own.chain(shared.iter().map(|wording| &wording["title"]));
    let titles: Vec<_> = titles.map(|title| title.as_str().unwrap()).collect();
    assert!(titles.len() > shared.len());
    for title in titles {
        assert!(
            title.chars().count() <= 30,
            "too long for an iPhone: {title}"
        );
        assert!(!title.contains("{{"), "{title}");
    }
    for wording in shared {
        assert_eq!(wording["body"], "“{{ note }}”");
    }
}

#[test]
fn no_two_wordings_of_a_message_are_the_same() {
    for (name, words) in locale().as_object().unwrap() {
        let words: Vec<_> = words.as_object().unwrap().values().collect();
        for (at, one) in words.iter().enumerate() {
            assert!(!words[..at].contains(one), "{name}");
        }
    }
}

/// What names a place, or what is done there, and what a Routine must be then.
const NAMES_A_PLACE: [(&str, Fits); 12] = [
    ("academia", |it| it.place == Gym),
    ("aparelho", |it| it.place == Gym),
    ("esteira", |it| is_only(it, &Treadmill)),
    ("episódio", |it| is_only(it, &Treadmill)),
    ("em casa", |it| it.place == Home),
    ("nem precisa sair", |it| it.place == Home),
    ("aqui mesmo", |it| it.place == Home),
    ("na rua", is_walk),
    ("lá fora", is_walk),
    ("quarteirão", is_walk),
    ("sair e andar", is_walk),
    ("a porta e andar", is_walk),
];
type Fits = fn(&Routine) -> bool;

fn is_only(routine: &Routine, exercise: &Exercise) -> bool {
    routine.exercises.iter().all(|it| it.exercise == *exercise)
}

fn is_walk(routine: &Routine) -> bool {
    routine.place == Outside && is_only(routine, &Walk)
}

/// Ten minutes or some sets of each.
fn routine(place: MovementPlace, exercises: &[Exercise]) -> Routine {
    let exercises: Vec<_> = exercises
        .iter()
        .map(|it| (it.clone(), it.amount()))
        .collect();
    Routine {
        place,
        ..common::routine(1, &exercises)
    }
}

/// Whether a message has titles of its own above a note.
fn has_own(message: Message) -> bool {
    let name = serde_json::to_value(message).unwrap();
    let first = &locale()[name.as_str().unwrap()]["wording_1"];
    first.get("title_with_note").is_some()
}

/// Which wordings of a message name nothing that this Routine isn't, whether or not a note is below
/// them.
fn that_fit(message: Message, about: Option<&Routine>) -> Vec<u8> {
    let name = serde_json::to_value(message).unwrap();
    let words = &locale()[name.as_str().unwrap()];
    // Those of a Comeback that say ten minutes, or an episode in place of them.
    let is_ten =
        about.is_some_and(|it| it.exercises.len() == 1 && it.exercises[0].amount == Minutes(10));
    let fits = |number: &u8| {
        let words = words[&format!("wording_{number}")].to_string();
        let words = words.to_lowercase();
        let says_ten =
            has_own(message) && (words.contains("dez minutos") || words.contains("10 minutos"));
        let mut named = NAMES_A_PLACE.iter().filter(|(it, _)| words.contains(it));
        named.all(|(_, fits)| about.is_some_and(fits)) && (is_ten || !says_ten)
    };
    let count = u8::try_from(words.as_object().unwrap().len()).unwrap();
    (1..=count).filter(fits).collect()
}

/// What goes out by itself in weeks with this Routine, which is the next one and, as a tiny one,
/// that of each Comeback. With a note or without any, each life by itself: in time, in a Lapse,
/// with a Later each day, and until an Absence.
fn sent_about(about: Option<&Routine>, notes: &[&str]) -> [Vec<Push>; 4] {
    let mut mavie = with_notes(notes);
    let routines = about.into_iter().flat_map(|next| {
        let mut tiny = next.clone();
        tiny.id.0 += 1;
        tiny.is_tiny = true;
        [next.clone(), tiny]
    });
    let routines: Vec<_> = routines.collect();
    mavie.store("workout_plan", serde_json::to_value(routines).unwrap());
    let mut lapsed = mavie.clone();
    let mut called = mavie.clone();
    let mut absent = mavie.clone();

    let mut in_time = sent(&mut mavie, &DAYS);
    in_time.extend(sent(&mut mavie, &["2027-01-05", "2027-01-08"]));

    // Without any use of the app, it would be an Absence.
    let mut in_lapse = Vec::new();
    for (opened, until) in [("2026-12-25", "2027-01-01"), ("2027-01-02", "2027-01-12")] {
        let opened = lapsed.event(&format!("{opened} 09:00"), AppOpened);
        let of_weeks = lapsed.alarms_until(&format!("{until} 23:59"), opened.next_wake);
        in_lapse.extend(of_weeks.into_iter().map(|(_, push)| push));
    }

    let mut after_later = Vec::new();
    for day in DAYS {
        let mut wake = called.event(&format!("{day} 09:00"), AppOpened).next_wake;
        for (at, action) in [
            // After the question, which so comes too.
            ("10:45", pick(Lunch)),
            ("12:44", Later),
            ("13:50", CheckIn(Movement)),
        ] {
            let at = format!("{day} {at}");
            let before = called.alarms_until(&at, wake);
            after_later.extend(before.into_iter().map(|(_, push)| push));
            wake = called.owner(&at, action).next_wake;
        }
        let rest = called.alarms_until(&format!("{day} 23:59"), wake);
        after_later.extend(rest.into_iter().map(|(_, push)| push));
    }

    let opened = absent.event("2026-12-24 09:00", AppOpened);
    let until_absent = absent.alarms_until("2027-02-20 23:59", opened.next_wake);
    let until_absent = until_absent.into_iter().map(|(_, push)| push).collect();
    [in_time, in_lapse, after_later, until_absent]
}

#[test]
fn only_words_that_fit_the_routine_of_the_push_take_turns() {
    let locale = locale();
    let messages: Vec<Message> = locale
        .as_object()
        .unwrap()
        .keys()
        // Those that messages share are looked at below.
        .filter(|name| !["with_note", "unknown"].contains(&name.as_str()))
        .map(|name| serde_json::from_value(name.as_str().into()).unwrap())
        .collect();
    let mut choices = vec![None];
    for place in MovementPlace::ALL {
        for exercises in [&[Walk][..], &[Treadmill], &[Walk, Treadmill], &[Plank]] {
            choices.push(Some(routine(place, exercises)));
        }
    }
    let threads = std::thread::available_parallelism().map_or(1, |it| it.get());
    let chunk = choices.len().div_ceil(threads);
    std::thread::scope(|scope| {
        for slice in choices.chunks(chunk) {
            let messages = &messages;
            scope.spawn(move || {
                for choice in slice {
                    let choice = choice.as_ref();
                    for notes in [&[][..], &["Subir a serra"]] {
                        let lives = sent_about(choice, notes);
                        for message in messages {
                            let message = *message;
                            let fitting = that_fit(message, choice);
                            assert!(fitting.len() > 1, "{message:?} about {choice:?}");
                            let mut most = 0;
                            for sent in &lives {
                                // Above a note, the others share words that name none.
                                let own = sent
                                    .iter()
                                    .filter(|push| has_own(message) || push.note.is_none());
                                let own: Vec<_> = own.cloned().collect();
                                let said = wordings(&own, message);
                                let in_turn = fitting.iter().copied().cycle().take(said.len());
                                let in_turn: Vec<_> = in_turn.collect();
                                assert_eq!(said, in_turn, "{message:?} about {choice:?}");
                                most = most.max(said.len());
                            }
                            // A note takes the place of some.
                            let is_whole = most >= fitting.len();
                            assert!(
                                is_whole || !notes.is_empty(),
                                "{message:?} came only {most} times"
                            );
                        }
                    }
                }
            });
        }
    });
}

#[test]
fn the_words_that_messages_share_and_those_of_a_test_name_no_place() {
    for name in ["with_note", "unknown"] {
        let words = locale()[name].to_string().to_lowercase();
        let named = NAMES_A_PLACE.iter().find(|(it, _)| words.contains(it));
        assert_eq!(named, None, "{name}");
    }
}

#[test]
fn another_place_later_leaves_out_only_its_own_words() {
    let mut mavie = Mavie::new();
    let mut said_on = |day: &str, place| {
        let routines = serde_json::to_value([routine(place, &[Walk])]).unwrap();
        mavie.store("workout_plan", routines);
        wordings(&sent(&mut mavie, &[day]), NudgeAfter)
    };
    let said: Vec<_> = [
        ("2026-12-25", Gym),
        ("2026-12-26", Gym),
        ("2026-12-27", Gym),
        // The fourth names the gym.
        ("2026-12-29", Outside),
        ("2027-01-01", Gym),
        ("2027-01-02", Gym),
        // The eighth is a walk, and the ninth is about home.
        ("2027-01-03", Outside),
        ("2027-01-05", Home),
        ("2027-01-08", Home),
        ("2027-01-09", Gym),
        ("2027-01-10", Gym),
        ("2027-01-12", Gym),
    ]
    .into_iter()
    .flat_map(|(day, place)| said_on(day, place))
    .collect();
    assert_eq!(said, [1, 2, 3, 5, 6, 7, 8, 9, 1, 2, 3, 4]);
}

#[test]
fn a_nudge_goes_by_the_routine_whose_turn_it_is() {
    let mut mavie = Mavie::new();
    let mut home = routine(Home, &[Plank]);
    home.id.0 = 2;
    let gym = routine(Gym, &[Plank]);
    let plan = serde_json::to_value([&gym, &home]).unwrap();
    mavie.store("workout_plan", plan);
    let last = serde_json::json!({ "own": { "nudge_after": 3 } });
    mavie.store("wordings", last);
    let mut after = mavie.clone();
    assert_eq!(wordings(&sent(&mut mavie, &DAYS[..1]), NudgeAfter), [4]);

    after.owner("2026-12-24 09:00", common::start_with(1, &gym));
    after.owner("2026-12-24 10:00", common::finish(1, "2026-12-24"));
    after.store(
        "wordings",
        serde_json::json!({ "own": { "nudge_after": 7 } }),
    );
    assert_eq!(wordings(&sent(&mut after, &DAYS[..1]), NudgeAfter), [9]);
}
