//! A person's act that holds a secret's form is refused before their key is
//! asked to sign it, at a command and on the page, which gives the form back
//! (boom-keeps-written-words-whole-and-refuses-a-secret-before-a-key-signs).

use super::fit::{refused_naming, repeats_none, run_of_40, token, MONEY};
use super::page::served;
use super::support::{Place, NARRATIVE};
use boom_judge::host::{act, Refusal};
use serde_json::json;

#[test]
fn a_persons_reason_that_holds_a_token() {
    for secret in [token(), run_of_40()] {
        let place = Place::new();
        let ada = place.made();
        let version = place.proposed(MONEY, "Every amount names its currency.");
        let rows = place.rows();
        let signatures = place.keys.signatures();
        let outcome = place.run(&[
            "reject",
            &format!("{MONEY}@{version}"),
            "--reason",
            &format!("It names {secret}."),
            "--key",
            &ada,
        ]);
        refused_naming(&outcome, &["v1.Rejected", "`/reason`"], &secret);
        assert_eq!(place.keys.signatures(), signatures, "a key signed");
        assert_eq!(place.rows(), rows);
    }
}

/// The page's module and the terminal take and refuse the same words of a new
/// intent, in its subject and in its body, by the one look.
#[test]
fn a_new_intent_from_the_module_and_at_the_terminal() {
    let place = Place::new();
    let ada = place.made();
    let label = format!("SHA256:{}abc", run_of_40());
    let cut = format!("such as {}…", &token()[..8]);
    let cases = [
        (token(), true),
        (run_of_40(), true),
        (format!("bearer {}", "abc123/".repeat(4)), true),
        (format!("{} PRIVATE {}-----", "-----BEGIN", "KEY"), true),
        ("/Users/ada/work/till.rs".to_owned(), false),
        (
            "fix/2026-12-29--Boom-reads-each-page-anew".to_owned(),
            false,
        ),
        ("0a1b2c3d".repeat(8), false),
        (label, false),
        (cut, false),
    ];
    for (number, (words, secret)) in cases.iter().enumerate() {
        for (part, subject, body) in [
            (
                "/subject",
                format!("{number}: {words}"),
                "A body.".to_owned(),
            ),
            (
                "/body",
                format!("{number}: a body"),
                format!("One.\n{words}"),
            ),
        ] {
            let name = format!("intent-{number}{}", part.replace('/', "-"));
            let asked = json!({
                "act": "propose", "intent": name, "subject": subject, "body": body,
                "person": "ada", "at": 1_763_424_000, "fixed": place.log().len(),
            });
            let given = place.opened().read(|db| Ok(act(&asked.to_string(), db)));
            match given.unwrap() {
                Err(Refusal::Secret { found, .. }) => {
                    assert!(*secret, "the module refuses case {number}, {part}");
                    assert_eq!(found.field, part);
                }
                given => assert!(given.is_ok() && !secret, "case {number}, {part}"),
            }
            let file = place.file("body.md", &body);
            let args = [
                "intent", "propose", &name, &subject, "--body", &file, "--key", &ada,
            ];
            let outcome = place.run(&args);
            assert_eq!(outcome.code == 2, *secret, "case {number}, {part}");
            assert_eq!(
                outcome.stderr.contains("holds a secret"),
                *secret,
                "{number}"
            );
        }
    }
}

/// The page's note that holds a token: the page says at the paragraph why it
/// was not written, naming the field, and gives the form open with the
/// person's words, once.
#[test]
fn a_note_from_the_page() {
    let place = Place::new();
    let ada = place.made_by("ada");
    place.settings_key(&ada);
    let name = "how-the-shop-counts";
    let version = place.narrative(name, "How the shop counts", NARRATIVE, &[])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let target = format!("{name}@{version}");
    let rows = place.rows();
    let signatures = place.keys.signatures();
    let page = served(&place, &[name]);
    let (host, words) = (page.host(), format!("It names {}.", token()));
    let answer = page.send(
        "POST",
        &format!("/{}/n/{target}/note", page.token),
        &[("Host", &host), ("Origin", &format!("http://{host}"))],
        &format!("paragraph=1&words={}", words.replace(' ', "+")),
    );
    assert_eq!(answer.status, 303);
    repeats_none(&answer.body, &token());

    let html = page.page(&target).body;
    // The person's own words stand in the form's box, and nowhere else.
    let boxed = format!(">{words}</textarea>");
    assert_eq!(html.matches(&boxed).count(), 1, "the form lacks the words");
    let around = html.replace(&boxed, "></textarea>");
    repeats_none(&around, &token());
    assert!(
        around.contains("The note was not written.")
            && around.contains("v1.Noted")
            && around.contains("`/words`"),
        "{around}"
    );
    assert_eq!(place.keys.signatures(), signatures, "a key signed");
    assert_eq!(place.rows(), rows);
}

/// The page's note of spaces alone: the page says at the paragraph why it was
/// not written, once, with the form open and the person's words in it.
#[test]
fn a_note_of_spaces_from_the_page() {
    let place = Place::new();
    place.made_by("ada");
    let name = "how-the-shop-counts";
    let version = place.narrative(name, "How the shop counts", NARRATIVE, &[])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let target = format!("{name}@{version}");
    let rows = place.rows();
    let page = served(&place, &[name]);
    let host = page.host();
    let answer = page.send(
        "POST",
        &format!("/{}/n/{target}/note", page.token),
        &[("Host", &host), ("Origin", &format!("http://{host}"))],
        "paragraph=3&words=+++",
    );
    assert_eq!(answer.status, 303, "{}", answer.body);
    assert_eq!(
        answer.header("Location"),
        Some(format!("/{}/n/{target}#p3", page.token).as_str())
    );
    let html = page.page(&target).body;
    let third = &html[html.find("id=\"p3\"").unwrap()..];
    let third = &third[..third.find("id=\"p4\"").unwrap()];
    for words in [
        "The note was not written.",
        "a note holds words: this one is empty",
        "<details class=\"write\" open>",
        "name=\"words\" required>   </textarea>",
    ] {
        assert!(third.contains(words), "{words}: {third}");
    }
    let html = page.page(&target).body;
    assert!(!html.contains("The note was not written."), "{html}");
    assert_eq!(place.rows(), rows);
}
