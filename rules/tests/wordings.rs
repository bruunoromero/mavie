//! What a push says changes from one to the next, so that it doesn't become wallpaper.

mod common;

use common::{Mavie, pick, with_notes};
use mavie_rules::{
    Action::{CheckIn, DeleteFuel, SendTest, StartTestWeek},
    Event::AlarmFired,
    FuelId,
    Habit::Movement,
    Message::{self, Meals, NudgeAfter, NudgeBefore, NudgeComeback, NudgeFirst, NudgeLast},
    MovementSlot::Lunch,
    Push,
};
use serde_json::Value;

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
    assert_eq!(wordings(&sent, NudgeAfter), [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(wordings(&sent, Meals), [1, 2, 3, 4, 1, 2, 3]);
}

#[test]
fn the_words_that_messages_share_with_a_note_take_turns_of_their_own() {
    let mut mavie = with_notes(&["Subir a serra"], &[]);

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
    let mut mavie = with_notes(&["Subir a serra"], &[]);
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
    assert_eq!(said, [1, 2, 3, 4, 5, 1, 2, 3, 4, 5, 1, 2, 3, 4, 5, 1]);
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

#[test]
fn the_phone_is_told_a_wording_only_if_it_is_not_the_first() {
    let mut mavie = Mavie::new();
    let mut nudge_at = |day: &str| {
        mavie.owner(&format!("{day} 09:00"), pick(Lunch));
        let pushes = mavie.event(&format!("{day} 12:45"), AlarmFired).pushes;
        serde_json::to_string(&pushes).unwrap()
    };

    let first = r#"[{"message":"nudge_first","opens":"home"}]"#;
    assert_eq!(nudge_at("2026-12-25"), first);
    let second = r#"[{"message":"nudge_first","wording":2,"opens":"home"}]"#;
    assert_eq!(nudge_at("2026-12-26"), second);
}

#[test]
fn a_test_push_always_says_the_same() {
    let mut mavie = Mavie::new();
    mavie.owner("2026-12-24 09:00", SendTest);
    let mut sent = mavie.owner("2026-12-24 09:00", SendTest).pushes;
    let started = mavie.owner("2026-12-24 09:00", StartTestWeek);
    let of_week = mavie.alarms_until("2026-12-26 23:59", started.next_wake);
    sent.extend(of_week.into_iter().map(|(_, push)| push));

    sent.retain(|push| push.message == Message::Test);

    assert!(sent.len() > 10);
    for push in sent {
        let number = push.test_push;
        let number = number.map_or(String::new(), |number| format!(r#","test_push":{number}"#));
        let json = format!(r#"{{"message":"test","opens":"notifications"{number}}}"#);
        assert_eq!(serde_json::to_string(&push).unwrap(), json);
    }
}

/// The words of all pushes, by message.
fn locale() -> Value {
    let locale: Value =
        serde_json::from_str(include_str!("../../frontend/locales/pt-BR.json")).unwrap();
    locale["push"].clone()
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
