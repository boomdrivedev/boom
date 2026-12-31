//! The one look for a secret's form in new words, which the machine's check
//! of a new entry (boom's `fit`) and the module's `act` and `note` both call,
//! before a person's key signs
//! (boom-keeps-written-words-whole-and-refuses-a-secret-before-a-key-signs).
//!
//! The forms are weir's, and boom has no pattern of its own
//! (a-capability-is-built-once-in-the-context-responsible-for-it). What boom
//! adds is the place: the field, and the letters in it, which it finds by
//! asking weir again of a part of the words. Nothing here gives any part of
//! what it found (no-tool-repeats-a-secret-or-a-private-name).

use std::ops::Range;

use serde_json::Value;
use weir_words::{clean, first_secret, first_secret_in_written, Known};

pub use weir_words::SecretForm;

/// Where a value holds a secret, and the secret's form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The JSON Pointer of the text that holds it. A key of an object that
    /// holds one is named by the object alone, for its own place repeats it.
    pub field: String,
    /// The line of the text on which it opens, counted from 1.
    pub line: usize,
    /// Where the words that hold it begin in the text, and where they end, in
    /// UTF-16 code units from 0, the end not among them, as a JavaScript
    /// string counts its letters.
    pub letters: Range<usize>,
    /// The form.
    pub form: SecretForm,
}

/// What a look at a value passes over.
#[derive(Debug, Clone, Copy, Default)]
pub struct Passes {
    /// The long run that a key is, wherever it stands.
    pub runs: bool,
    /// The values of the fields of this name.
    pub field: Option<&'static str>,
}

/// The first line of `words` on which a secret opens, counted from 1, and the
/// secret's form.
pub fn first(words: &str) -> Option<(usize, SecretForm)> {
    first_secret_in_written(words)
}

/// The first text of `value` that holds a secret, less what `passes` names.
pub fn first_in(value: &Value, passes: Passes) -> Option<Found> {
    in_place(value, &mut String::new(), passes)
}

fn in_place(value: &Value, place: &mut String, passes: Passes) -> Option<Found> {
    let look = |words: &str| {
        if passes.runs {
            first_secret(words, &[SecretForm::PrivateKey, SecretForm::Token])
        } else {
            first(words)
        }
    };
    let found = |place: &str, words: &str| {
        let (line, form) = look(words)?;
        let held = span(words, (line, form), look);
        let units = |to: usize| words[..to].encode_utf16().count();
        Some(Found {
            field: place.to_owned(),
            line,
            letters: units(held.start)..units(held.end),
            form,
        })
    };
    match value {
        Value::String(words) => found(place, words),
        Value::Array(values) => values.iter().enumerate().find_map(|(number, value)| {
            under(place, &number.to_string(), |place| {
                in_place(value, place, passes)
            })
        }),
        Value::Object(values) => values
            .iter()
            .filter(|(key, _)| passes.field != Some(key.as_str()))
            .find_map(|(key, value)| {
                found(place, key)
                    .or_else(|| under(place, key, |place| in_place(value, place, passes)))
            }),
        Value::Null | Value::Bool(_) | Value::Number(_) => None,
    }
}

/// What `then` gives at the place `step` under `place`, which it leaves as it
/// was.
fn under<T>(place: &mut String, step: &str, then: impl FnOnce(&mut String) -> T) -> T {
    let above = place.len();
    place.push('/');
    place.push_str(&step.replace('~', "~0").replace('/', "~1"));
    let given = then(place);
    place.truncate(above);
    given
}

/// The bytes of `words` that hold `found`, what `look` finds in them: the
/// whole words, parted by white space, so that no part of the secret stands
/// outside. weir gives a secret's line and not its end, and none of its forms
/// but a private key goes past the white space behind it, so the first words
/// up to which `look` finds it end with it.
fn span(
    words: &str,
    found: (usize, SecretForm),
    look: impl Fn(&str) -> Option<(usize, SecretForm)>,
) -> Range<usize> {
    let mut parts: Vec<Range<usize>> = Vec::new();
    for part in words.split_whitespace() {
        let from = part.as_ptr() as usize - words.as_ptr() as usize;
        parts.push(from..from + part.len());
    }
    let last = parts.partition_point(|part| look(&words[..part.end]) != Some(found));
    let Some(opened) = parts.get(last).map(|part| part.end) else {
        return 0..words.len();
    };
    let first = parts[..=last].partition_point(|part| {
        look(&words[part.start..opened]).is_some_and(|(_, form)| form == found.1)
    });
    let from = parts[first.saturating_sub(1)].start;
    if found.1 != SecretForm::PrivateKey {
        return from..opened;
    }
    // A private key's block goes on while it takes in what stands behind it.
    let goes_on = |part: &Range<usize>| {
        let more = format!("{} x", &words[from..part.end]);
        !clean(&more, &Known::default()).words.ends_with(" x")
    };
    let rest = &parts[last..];
    let closed = rest.partition_point(goes_on);
    from..rest.get(closed).map_or(words.len(), |part| part.end)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // Made up, and joined here so that no file of the tree holds a secret's
    // form.
    fn token() -> String {
        ["ghp_", "0a1B2c3D4e5F6g7H8i9J", "0k1L2m3N4o5P6q7R"].concat()
    }

    fn run_of_40() -> String {
        ["aB3dE5fG7hJ9kL2mN4pQ", "6rS8tU1vW3xY5zA7bC9d"].concat()
    }

    fn private_key() -> String {
        let line = |word: &str| format!("-----{word} PRIVATE {}-----", "KEY");
        format!("{}\nbm90IGEga2V5\nbm9uZQ==\n{}", line("BEGIN"), line("END"))
    }

    /// The letters of `words` that the look marks.
    fn marked(words: &str) -> (usize, String, SecretForm) {
        let found = first_in(&json!(words), Passes::default()).expect("a secret is found");
        let units: Vec<u16> = words.encode_utf16().collect();
        let held = String::from_utf16(&units[found.letters]).unwrap();
        (found.line, held, found.form)
    }

    #[test]
    fn each_form_is_marked_whole() {
        let cases = [
            (token(), SecretForm::Token),
            (format!("Bearer {}", "abc123/".repeat(4)), SecretForm::Token),
            (run_of_40(), SecretForm::MixedRun),
            (private_key(), SecretForm::PrivateKey),
        ];
        for (secret, form) in cases {
            for (before, after) in [
                ("", ""),
                ("Für 🛒:\n\n", " and so on.\nThe end."),
                ("a  ", "\n"),
            ] {
                let line = 1 + before.matches('\n').count();
                assert_eq!(
                    marked(&format!("{before}{secret}{after}")),
                    (line, secret.clone(), form),
                    "{before:?} {after:?}"
                );
            }
        }
    }

    #[test]
    fn a_word_that_holds_a_secret_is_marked_whole() {
        let word = format!("key={},", token());
        assert_eq!(marked(&format!("It is {word} here")).1, word);
    }

    /// Of two on one line, it marks the one whose form it names.
    #[test]
    fn of_two_secrets_the_one_named() {
        let words = format!("{} then {} then {}", run_of_40(), token(), token());
        assert_eq!(marked(&words), (1, token(), SecretForm::Token));
    }

    #[test]
    fn a_private_key_with_no_end_is_marked_to_the_end() {
        let key = private_key();
        let open = &key[..key.rfind('\n').unwrap()];
        assert_eq!(
            marked(&format!("See {open} there")).1,
            format!("{open} there")
        );
    }

    #[test]
    fn the_place_names_no_key_that_holds_one() {
        let at = |value: Value| first_in(&value, Passes::default()).map(|found| found.field);
        assert_eq!(
            at(json!({"a/b": ["", token()]})).as_deref(),
            Some("/a~1b/1")
        );
        assert_eq!(at(json!({"a": {token(): 1}})).as_deref(), Some("/a"));
        assert_eq!(at(json!({"a": "/Users/ada/work", "b": 1})), None);
    }

    #[test]
    fn what_a_look_passes_over() {
        let runs = Passes {
            runs: true,
            field: None,
        };
        assert_eq!(first_in(&json!({"key": run_of_40()}), runs), None);
        assert!(first_in(&json!({"key": token()}), runs).is_some());
        let field = Passes {
            runs: false,
            field: Some("id"),
        };
        assert_eq!(first_in(&json!([{"id": run_of_40()}]), field), None);
        assert!(first_in(&json!([{"no": run_of_40()}]), field).is_some());
    }
}
