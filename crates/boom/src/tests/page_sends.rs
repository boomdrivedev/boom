//! The bar of each page of `boom page` counts the person's notes not yet
//! sent and sends them all with Send, an act with no key
//! (the-person-sends-the-notes-written-outside-a-round-in-one-act).

use super::page::{served, Response, Served};
use super::support;

use serde_json::Value;
use support::Place;

const STATUS: &str = "status-read-from-events";
const RECORD: &str = "A record never holds its status: the log does.";
const MONEY: &str = "money-has-currency";

/// A store whose one person is chuck, with `status-read-from-events`
/// accepted and chuck's note on its statement, giving chuck's key and
/// the version.
fn one_note(place: &Place) -> (String, String) {
    let chuck = place.made_by("chuck");
    let v1 = place.proposed(STATUS, RECORD);
    place.accepted(STATUS, &v1, &chuck);
    place.noted(&format!("{STATUS}@{v1}"), 0, "Say which record.");
    (chuck, v1)
}

/// [`one_note`], and chuck's note on `money-has-currency`, accepted too.
fn two_notes(place: &Place) -> (String, String) {
    let (chuck, v1) = one_note(place);
    let v = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &v, &chuck);
    place.noted(&format!("{MONEY}@{v}"), 0, "Which currency?");
    (chuck, v1)
}

/// The bar of a page's HTML: its `<header>`.
fn bar(html: &str) -> &str {
    let start = html.find("<header class=\"bar\">").expect("a bar");
    let end = html[start..].find("</header>").expect("the bar's end");
    &html[start..start + end]
}

/// The form of the bar that sends, for the page whose path under the base
/// is `back`.
fn send_form(page: &Served, back: &str) -> String {
    format!(
        "<form class=\"send\" method=\"post\" action=\"/{}/send\"><input type=\"hidden\" name=\"back\" value=\"{back}\">",
        page.token
    )
}

/// Asserts that the bar of `response` gives `count` with Send, sent back
/// to `back`.
fn counts(page: &Served, response: &Response, count: &str, back: &str) {
    assert_eq!(response.status, 200, "{}", response.body);
    let bar = bar(&response.body);
    assert!(bar.contains(&send_form(page, back)), "{bar}");
    assert!(
        bar.contains(&format!("<span class=\"unsent\">{count}</span>")),
        "{bar}"
    );
    assert!(
        bar.contains("<button type=\"submit\">Send</button>"),
        "{bar}"
    );
    assert!(!bar.contains("<script"), "{bar}");
}

/// Asserts that the bar of `response` gives no count of notes and no
/// Send.
fn counts_none(response: &Response) {
    assert_eq!(response.status, 200, "{}", response.body);
    let bar = bar(&response.body);
    assert!(!bar.contains("not yet sent"), "{bar}");
    assert!(!bar.contains("class=\"send\""), "{bar}");
    assert!(!bar.contains(">Send</button>"), "{bar}");
}

// The bar counts the person's notes not yet sent

#[test]
fn the_book_with_two_notes_not_yet_sent() {
    let place = Place::new();
    two_notes(&place);
    let page = served(&place, &[]);
    let book = page.at("");
    counts(&page, &book, "2 notes not yet sent", "/");
    assert!(!book.body.contains("<script"), "{}", book.body);
}

#[test]
fn a_claims_page_with_a_note_not_yet_sent() {
    let place = Place::new();
    let (_, v1) = one_note(&place);
    let page = served(&place, &[]);
    let path = format!("claims/{STATUS}@{v1}");
    counts(
        &page,
        &page.at(&path),
        "1 note not yet sent",
        &format!("/{path}"),
    );
}

#[test]
fn each_view_gives_the_count() {
    let place = Place::new();
    one_note(&place);
    let page = served(&place, &[]);
    for path in ["waiting", "rules", "claims/", "search?q=record"] {
        let back = format!("/{}", path.split('?').next().unwrap());
        counts(&page, &page.at(path), "1 note not yet sent", &back);
    }
}

#[test]
fn no_note_to_send() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let v1 = place.proposed(STATUS, RECORD);
    place.accepted(STATUS, &v1, &chuck);
    place.noted(&format!("{STATUS}@{v1}"), 0, "Say which record.");
    place.json(&["send"]);
    // A note on a version that waits.
    let v = place.proposed(MONEY, "Every amount names its currency.");
    place.noted(&format!("{MONEY}@{v}"), 0, "Which currency?");
    let page = served(&place, &[]);
    counts_none(&page.at(""));
}

#[test]
fn no_key_in_the_settings() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let v1 = place.proposed(STATUS, RECORD);
    place.accepted(STATUS, &v1, &chuck);
    place.json(&[
        "note",
        &format!("{STATUS}@{v1}"),
        "--paragraph",
        "0",
        "Say which record.",
        "--key",
        &chuck,
    ]);
    let page = served(&place, &[]);
    counts(&page, &page.at(""), "1 note not yet sent", "/");
}

#[test]
fn two_persons_and_no_person() {
    let place = Place::new();
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    let v1 = place.proposed(STATUS, RECORD);
    place.accepted(STATUS, &v1, &ada);
    for (person, key) in [("ada", &ada), ("bo", &bo)] {
        let answer: Value = place.json(&[
            "note",
            &format!("{STATUS}@{v1}"),
            "--paragraph",
            "0",
            &format!("Say which record, {person}."),
            "--person",
            person,
            "--key",
            key,
        ]);
        assert_eq!(answer["person"], person);
    }
    let page = served(&place, &[]);
    counts_none(&page.at(""));
    let bos = served(&place, &["--person", "bo"]);
    counts(&bos, &bos.at(""), "1 note not yet sent", "/");
    // The key of Boom's settings says whose page it is.
    place.settings_key(&bo);
    let bos = served(&place, &[]);
    counts(&bos, &bos.at(""), "1 note not yet sent", "/");
}

// A send from the page

impl Served {
    /// The bar's Send, its `back` given, from the page's own form.
    fn sent(&self, back: &str) -> Response {
        let origin = format!("http://{}", self.host());
        self.sent_from(&origin, back)
    }

    /// The bar's Send, its `back` given, with the header `Origin: origin`.
    fn sent_from(&self, origin: &str, back: &str) -> Response {
        let body = format!("back={}", back.replace('/', "%2F"));
        self.send(
            "POST",
            &format!("/{}/send", self.token),
            &[("Host", &self.host()), ("Origin", origin)],
            &body,
        )
    }
}

#[test]
fn a_send_from_the_book() {
    let place = Place::new();
    two_notes(&place);
    let notes: Vec<String> = place.show(STATUS)["notes"]
        .as_array()
        .unwrap()
        .iter()
        .chain(place.show(MONEY)["notes"].as_array().unwrap())
        .map(|note| note["note"].as_str().unwrap().to_owned())
        .collect();
    let entries = place.log().len();
    let page = served(&place, &[]);
    let response = page.sent("/");
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}/", page.token).as_str())
    );
    let log = place.log();
    assert_eq!(log.len(), entries + 1);
    let last = log.last().unwrap();
    assert_eq!(last["act"], "sent");
    assert_eq!(last["actor"], serde_json::json!({"person": "chuck"}));
    assert_eq!(last["signature"], Value::Null);
    assert_eq!(last["counted"], true, "{last}");
    let signed: Value = serde_json::from_str(last["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["notes"], serde_json::json!(notes));
    counts_none(&page.at(""));
}

#[test]
fn a_send_from_a_claims_page() {
    let place = Place::new();
    let (_, v1) = one_note(&place);
    let page = served(&place, &[]);
    let back = format!("/claims/{STATUS}@{v1}");
    let response = page.sent(&back);
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}{back}", page.token).as_str())
    );
}

#[test]
fn a_send_with_nothing_to_send() {
    let place = Place::new();
    one_note(&place);
    place.json(&["send"]);
    let before = place.log();
    let page = served(&place, &[]);
    let response = page.sent("/rules");
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}/rules", page.token).as_str())
    );
    assert_eq!(place.log(), before);
}

#[test]
fn a_back_that_leaves_the_page() {
    let place = Place::new();
    one_note(&place);
    let page = served(&place, &[]);
    let response = page.sent("//example.com/");
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}/", page.token).as_str())
    );
}

#[test]
fn a_send_where_the_page_knows_no_person() {
    let place = Place::new();
    let ada = place.made();
    place.registered(&ada, "bo", 2);
    let before = place.log();
    let page = served(&place, &[]);
    let response = page.sent("/");
    assert_eq!(response.status, 400, "{}", response.body);
    assert!(
        response.body.contains("boom page --person &lt;name&gt;"),
        "{}",
        response.body
    );
    assert_eq!(place.log(), before);
}

#[test]
fn a_send_from_another_site() {
    let place = Place::new();
    one_note(&place);
    let before = place.log();
    let page = served(&place, &[]);
    let response = page.sent_from("https://example.com", "/");
    assert_eq!(response.status, 403, "{}", response.body);
    assert_eq!(place.log(), before);
}
