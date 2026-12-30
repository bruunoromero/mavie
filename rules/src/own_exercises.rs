//! The exercises that the owner added to the list, and how the list is searched.

use crate::Exercise;
use serde::{Deserialize, Serialize};

/// In letters. Twice as long as the longest one of the list, and two or three lines on a phone.
const MAX_LETTERS: usize = 60;

/// The names, the oldest first. Even a thousand of them are far from what can be stored.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct OwnExercises(Vec<String>);

impl OwnExercises {
    /// The app doesn't offer the name of one of the list, whose words only it knows.
    pub(crate) fn create(&mut self, name: &str) {
        let name = name.trim();
        let is_there = self.0.iter().any(|it| is_same(it, name));
        if !is_there && !is_blank(name) && !is_too_long(name) {
            self.0.push(name.to_owned());
        }
    }

    /// The newest first.
    pub(crate) fn all(&self) -> Vec<Exercise> {
        self.0.iter().rev().cloned().map(Exercise::Own).collect()
    }
}

/// What the list has for something that the owner typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExerciseSearch {
    /// In the order of the list.
    pub found: Vec<Exercise>,
    /// What isn't there under that very name.
    pub new: Option<NewExercise>,
}

/// An exercise of the owner's own that they may want to add.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NewExercise {
    /// This can be its name.
    Named(String),
    TooLong,
}

impl ExerciseSearch {
    /// `None` if there is nothing to look for. `own` are those of the owner's own, and `name` gives
    /// the words for any exercise.
    pub fn new(typed: &str, own: &[Exercise], name: impl Fn(&Exercise) -> String) -> Option<Self> {
        if is_blank(typed) {
            return None;
        }
        let wanted = plain(typed);
        let named = own.iter().chain(Exercise::ALL).map(|it| (it, name(it)));
        let named: Vec<_> = named.map(|(it, name)| (it, plain(&name))).collect();
        let found = named.iter().filter(|(_, name)| name.contains(&wanted));
        let new = match typed.trim() {
            _ if named.iter().any(|(_, name)| *name == wanted) => None,
            name if is_too_long(name) => Some(NewExercise::TooLong),
            name => Some(NewExercise::Named(name.to_owned())),
        };
        Some(Self {
            found: found.map(|(it, _)| (*it).clone()).collect(),
            new,
        })
    }

    /// Whether what was typed can only be meant as a name, which must not get lost.
    pub fn finds_nothing(&self) -> bool {
        self.found.is_empty()
    }
}

/// Whether both are the same but for accents, capitals and spaces.
pub(crate) fn is_same(one: &str, other: &str) -> bool {
    plain(one) == plain(other)
}

fn is_blank(name: &str) -> bool {
    plain(name).is_empty()
}

fn is_too_long(name: &str) -> bool {
    name.chars().count() > MAX_LETTERS
}

/// Without accents, capitals, spaces and hyphens.
fn plain(name: &str) -> String {
    let letters = name.chars().flat_map(char::to_lowercase);
    let letters = letters.filter(|it| !it.is_whitespace() && *it != '-');
    // An accent can also be a character of its own.
    let letters = letters.filter(|it| !('\u{300}'..='\u{36f}').contains(it));
    letters.map(without_accent).collect()
}

fn without_accent(letter: char) -> char {
    match letter {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        other => other,
    }
}
