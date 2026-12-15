//! The acts that end a person's round on `boom page`: under each batch
//! that waits, Accept, Send back with its open notes and Drop, which the
//! page signs with the key of Boom's settings, or their commands where
//! the settings name no key
//! (boom-page-signs-the-acts-that-end-a-round-with-the-key-of-booms-settings),
//! each the signed part that boom's judge writes for that act
//! (booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch).

use super::page::{served, Response, Served};
use super::support;

use serde_json::Value;
use support::{Place, NARRATIVE};

const NAME: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";
const STATUS: &str = "status-read-from-events";
const MONEY: &str = "money-has-currency";
const CAUSE: &str = "names-no-plan";
const DRIVE: &str = "Say what a drive is.";

fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// A store whose one person is chuck, with `status-read-from-events`
/// proposed and the narrative proposed including it, and chuck's notes
/// on its paragraphs 2 and 3: giving chuck's key, the claim's version
/// and the narrative's.
fn narrative_with_two_notes(place: &Place) -> (String, String, String) {
    let chuck = place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &["--includes", STATUS]));
    let target = format!("{NAME}@{story}");
    place.noted(&target, 2, "Name the claim.");
    place.noted(&target, 3, DRIVE);
    (chuck, status, story)
}

/// The part of `html` of the batch whose anchor is `anchor`.
fn batch(html: &str, anchor: &str) -> String {
    let start = html
        .find(&format!("id=\"{anchor}\""))
        .unwrap_or_else(|| panic!("no batch {anchor}: {html}"));
    let rest = &html[start..];
    rest[..rest.find("</section>").unwrap()].to_owned()
}

impl Served {
    /// The act `body` sent from the page's own form.
    fn act(&self, body: &str) -> Response {
        let origin = format!("http://{}", self.host());
        self.act_from(&origin, body)
    }

    /// The act `body` sent with the header `Origin: origin`.
    fn act_from(&self, origin: &str, body: &str) -> Response {
        self.send(
            "POST",
            &format!("/{}/waiting/act", self.token),
            &[("Host", &self.host()), ("Origin", origin)],
            body,
        )
    }
}

/// The signed part of the log's last entry, which counts, read as JSON.
fn last_signed(place: &Place) -> Value {
    let log = place.log();
    let last = log.last().unwrap();
    assert_eq!(last["counted"], true, "{last}");
    assert_eq!(last["actor"], serde_json::json!({"person": "chuck"}));
    serde_json::from_str(last["signed"].as_str().unwrap()).unwrap()
}

#[test]
fn three_acts_under_a_narrative_batch() {
    let place = Place::new();
    let (chuck, _, _) = narrative_with_two_notes(&place);
    place.settings_key(&chuck);
    let page = served(&place, &[]);
    let html = page.at("waiting").body;
    let ours = batch(&html, &format!("narrative-{NAME}"));
    assert!(
        ours.contains(&format!(
            "<form class=\"round\" method=\"post\" action=\"/{}/waiting/act\" data-at=\"narrative-{NAME}\">",
            page.token
        )),
        "{ours}"
    );
    assert!(
        ours.contains(&format!(
            "<input type=\"hidden\" name=\"batch\" value=\"narrative-{NAME}\">"
        )),
        "{ours}"
    );
    assert!(ours.contains("<textarea name=\"reason\">"), "{ours}");
    assert!(
        ours.contains("Your security key will ask for a touch."),
        "{ours}"
    );
    for button in [
        "<button name=\"act\" value=\"accept\">Accept</button>",
        "<button name=\"act\" value=\"send-back\">Send back, 2 open notes</button>",
        "<button name=\"act\" value=\"drop\">Drop</button>",
    ] {
        assert!(ours.contains(button), "{button}: {ours}");
    }
    // The page script holds the view while the key waits, with the box
    // that it shows at the form.
    assert_eq!(html.matches("<script").count(), 1, "{html}");
    assert!(
        html.contains(&format!(
            "<script src=\"/{}/page.js\"></script>",
            page.token
        )),
        "{html}"
    );
    assert!(html.contains("<template class=\"asking\">"), "{html}");
}

/// The narrative's next version, amending `base` with `extra` and the
/// answers `answers`, giving its version.
fn next_narrative(place: &Place, base: &str, extra: &str, answers: &[&str]) -> String {
    let mut args = vec!["--amends", base, "--provenance", "run-2"];
    for answer in answers {
        args.extend(["--answers", answer]);
    }
    version(&place.narrative(NAME, TITLE, &format!("{NARRATIVE}\n{extra}\n"), &args))
}

#[test]
fn a_batch_whose_notes_an_accepted_version_answers() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let v1 = version(&place.narrative(NAME, TITLE, NARRATIVE, &[]));
    let note = place.noted(&format!("{NAME}@{v1}"), 3, DRIVE)["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let answer = format!("{note}=Paragraph 6 says it now.");
    let v2 = next_narrative(
        &place,
        &v1,
        "A drive is a store with its runner.",
        &[&answer],
    );
    place.accepted(NAME, &v2, &chuck);
    let v3 = next_narrative(&place, &v2, "A runner runs a drive.", &[]);
    place.settings_key(&chuck);
    let page = served(&place, &[]);
    let ours = batch(&page.at("waiting").body, &format!("narrative-{NAME}"));
    assert!(ours.contains(&v3), "the batch of v3: {ours}");
    assert!(
        ours.contains("<button name=\"act\" value=\"send-back\">Send back, 0 open notes</button>"),
        "{ours}"
    );
}

#[test]
fn a_batch_that_the_judge_refuses() {
    let place = Place::new();
    let (chuck, status, _) = narrative_with_two_notes(&place);
    place.json(&[
        "reject",
        &format!("{STATUS}@{status}"),
        "--reason",
        "Not yet.",
        "--key",
        &chuck,
    ]);
    place.settings_key(&chuck);
    let page = served(&place, &[]);
    let ours = batch(&page.at("waiting").body, &format!("narrative-{NAME}"));
    assert!(ours.contains("value=\"send-back\""), "{ours}");
    assert!(ours.contains("value=\"drop\""), "{ours}");
    assert!(!ours.contains("value=\"accept\""), "{ours}");
}

#[test]
fn send_back_from_the_page() {
    let place = Place::new();
    let (chuck, status, story) = narrative_with_two_notes(&place);
    place.settings_key(&chuck);
    let page = served(&place, &[]);
    let response = page.act(&format!("batch=narrative-{NAME}&act=send-back&reason="));
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}/waiting#narrative-{NAME}", page.token).as_str())
    );
    let signed = last_signed(&place);
    assert_eq!(signed["act"], "rejected");
    assert_eq!(signed["round"], "send_back");
    assert_eq!(
        signed["versions"],
        serde_json::json!([
            {"name": NAME, "version": story},
            {"name": STATUS, "version": status},
        ])
    );
    assert_eq!(signed["notes"].as_array().unwrap().len(), 2, "{signed}");
    let html = page.at("waiting").body;
    assert!(
        !html.contains(&format!("id=\"narrative-{NAME}\"")),
        "{html}"
    );
}

#[test]
fn accept_from_the_page() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.settings_key(&chuck);
    let page = served(&place, &[]);
    let response = page.act(&format!("batch=ruling-{MONEY}&act=accept&reason="));
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}/waiting#ruling-{MONEY}", page.token).as_str())
    );
    let signed = last_signed(&place);
    assert_eq!(signed["act"], "accepted");
    assert_eq!(signed["name"], MONEY);
    assert_eq!(signed["version"], money.as_str());
}

/// What boom's judge writes for chuck's act `ending` on the batch headed
/// by `claim@version`, at the clock's time, read up to the log's last
/// entry, with no reason.
fn judges(
    place: &Place,
    ending: boom_judge::act::Ending,
    claim: &str,
    version: &str,
) -> boom_judge::act::Written {
    let mut store = place.opened();
    let asked = boom_judge::act::Asked {
        ending,
        claim: claim.to_owned(),
        version: version.to_owned(),
        person: "chuck".to_owned(),
        at: place.env.clock.now(),
        fixed: store.last().unwrap(),
        reason: String::new(),
    };
    store
        .read(|db| boom_judge::act::written(db, &asked))
        .unwrap()
}

/// The log's last entry, which holds `written`'s signed part as written
/// and counts.
fn holds_the_judges(place: &Place, written: &boom_judge::act::Written) {
    let log = place.log();
    let last = log.last().unwrap();
    assert_eq!(last["signed"], written.signed.as_str(), "{last}");
    assert_eq!(last["counted"], true, "{last}");
}

#[test]
fn an_accept_from_the_page_is_the_judges() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.settings_key(&chuck);
    let page = served(&place, &[]);
    let written = judges(&place, boom_judge::act::Ending::Accept, MONEY, &money);
    let response = page.act(&format!("batch=ruling-{MONEY}&act=accept&reason="));
    assert_eq!(response.status, 303, "{}", response.body);
    holds_the_judges(&place, &written);
}

#[test]
fn a_send_back_from_the_page_is_the_judges() {
    let place = Place::new();
    let (chuck, _, story) = narrative_with_two_notes(&place);
    place.settings_key(&chuck);
    let page = served(&place, &[]);
    let written = judges(&place, boom_judge::act::Ending::SendBack, NAME, &story);
    assert_eq!(written.notes.len(), 2);
    let response = page.act(&format!("batch=narrative-{NAME}&act=send-back&reason="));
    assert_eq!(response.status, 303, "{}", response.body);
    holds_the_judges(&place, &written);
}

#[test]
fn drop_from_the_page() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.accepted(MONEY, &money, &chuck);
    let cause = place.proposed(CAUSE, "A claim names no plan.");
    let next = version(&place.json(&[
        "propose",
        "invariant",
        MONEY,
        "Each amount names its currency.",
        "--amends",
        &money,
        "--cause",
        CAUSE,
        "--provenance",
        "run-2",
    ]));
    place.settings_key(&chuck);
    let page = served(&place, &[]);
    let response = page.act(&format!("batch=revision-{CAUSE}&act=drop&reason=Not+now."));
    assert_eq!(response.status, 303, "{}", response.body);
    let signed = last_signed(&place);
    assert_eq!(signed["act"], "rejected");
    assert_eq!(signed["round"], "drop");
    assert_eq!(signed["reason"], "Not now.");
    assert_eq!(signed.get("notes"), None);
    let mut versions: Vec<String> = signed["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|named| {
            format!(
                "{}@{}",
                named["name"].as_str().unwrap(),
                named["version"].as_str().unwrap()
            )
        })
        .collect();
    versions.sort();
    let mut expected = vec![format!("{CAUSE}@{cause}"), format!("{MONEY}@{next}")];
    expected.sort();
    assert_eq!(versions, expected);
}

#[test]
fn a_batch_that_waits_no_more() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    place.settings_key(&chuck);
    let page = served(&place, &[]);
    place.accepted(MONEY, &money, &chuck);
    let before = place.log();
    let response = page.act(&format!("batch=ruling-{MONEY}&act=accept&reason="));
    assert_eq!(response.status, 400, "{}", response.body);
    assert!(
        response
            .body
            .contains(&format!("the batch ruling-{MONEY} waits no more")),
        "{}",
        response.body
    );
    assert_eq!(place.log(), before);
}

#[test]
fn an_act_from_another_site() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    place.proposed(MONEY, "Every amount names its currency.");
    place.settings_key(&chuck);
    let page = served(&place, &[]);
    let before = place.log();
    let response = page.act_from(
        "https://example.com",
        &format!("batch=ruling-{MONEY}&act=accept&reason="),
    );
    assert_eq!(response.status, 403, "{}", response.body);
    assert!(
        response
            .body
            .contains("An act is sent from this page alone."),
        "{}",
        response.body
    );
    assert_eq!(place.log(), before);
}

#[test]
fn no_key_in_the_settings() {
    let place = Place::new();
    place.made_by("chuck");
    let money = place.proposed(MONEY, "Every amount names its currency.");
    let page = served(&place, &[]);
    let ours = batch(&page.at("waiting").body, &format!("ruling-{MONEY}"));
    assert!(!ours.contains("<form class=\"round\""), "{ours}");
    for act in ["--send-back", "--drop"] {
        assert!(
            ours.contains(&format!(
                "<pre class=\"command\">boom reject {MONEY}@{money} {act} --key &lt;key&gt;</pre>"
            )),
            "{act}: {ours}"
        );
    }
}

/// The part of `html` under "To accept".
fn to_accept(html: &str) -> String {
    let start = html
        .find("<h2>To accept</h2>")
        .unwrap_or_else(|| panic!("no To accept: {html}"));
    html[start..].to_owned()
}

#[test]
fn the_acts_on_a_narratives_page() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let story = version(&place.narrative(NAME, TITLE, NARRATIVE, &[]));
    place.noted(&format!("{NAME}@{story}"), 3, DRIVE);
    place.settings_key(&chuck);
    let page = served(&place, &[]);
    let html = to_accept(&page.page(&format!("{NAME}@{story}")).body);
    assert!(
        html.contains(&format!(
            "<form class=\"round\" method=\"post\" action=\"/{}/waiting/act\" data-at=\"narrative-{NAME}\">",
            page.token
        )),
        "{html}"
    );
    assert!(
        html.contains(&format!(
            "<input type=\"hidden\" name=\"batch\" value=\"narrative-{NAME}\">"
        )),
        "{html}"
    );
    for button in [
        "<button name=\"act\" value=\"accept\">Accept</button>",
        "<button name=\"act\" value=\"send-back\">Send back, 1 open note</button>",
        "<button name=\"act\" value=\"drop\">Drop</button>",
    ] {
        assert!(html.contains(button), "{button}: {html}");
    }
}

#[test]
fn the_accept_of_a_proposed_version_with_the_key_in_the_settings() {
    let place = Place::new();
    let (chuck, _, story) = narrative_with_two_notes(&place);
    place.settings_key(&chuck);
    let page = served(&place, &[]);
    let html = to_accept(&page.page(&format!("{NAME}@{story}")).body);
    assert!(
        html.contains(&format!("<pre>boom accept {NAME}@{story}</pre>")),
        "{html}"
    );
    assert!(html.contains("<form class=\"round\""), "{html}");
    assert!(
        html.contains("<button name=\"act\" value=\"accept\">Accept</button>"),
        "{html}"
    );
}
