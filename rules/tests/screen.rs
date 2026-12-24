use mavie_rules::{Habit, screen};

#[test]
fn mavie_opens_on_movement() {
    assert_eq!(screen().habit, Habit::Movement);
}
