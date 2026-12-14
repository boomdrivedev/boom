//! The page's acts while the person's key waits for a touch: the page
//! asks for the touch where the act was made and answers on, lets the
//! signature go once the key has waited its bound, writes no act and
//! offers to try again, and takes another act after
//! (the-page-asks-for-the-touch-where-the-act-was-made,
//! the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use boom::sign::{Key, Keys, SignError, Signer};
use boom::Failure;
use serde_json::Value;

use super::page::{served_with, Response, Served};
use super::support::{Place, SoftKeys, NARRATIVE};

const NAME: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";
const MONEY: &str = "money-has-currency";

/// The bound of a test's page: short, so the test waits little for it.
const BOUND: Duration = Duration::from_millis(400);

/// Where the test lets a waiting key sign: shut until the test opens it.
#[derive(Default)]
struct Gate {
    open: Mutex<bool>,
    opened: Condvar,
}

impl Gate {
    fn open(&self) {
        *self.open.lock().unwrap() = true;
        self.opened.notify_all();
    }

    fn wait(&self) {
        let mut open = self.open.lock().unwrap();
        while !*open {
            open = self.opened.wait(open).unwrap();
        }
    }
}

/// A stand-in of the person's key: its first `untouched` signatures wait
/// at the gate as a key waits for a touch, and sign once the test opens
/// it, however late; each one after signs at once. The page's own check
/// of the key asks for a signer and signs nothing, so the count is of
/// signatures.
struct Untouched {
    keys: SoftKeys,
    untouched: AtomicUsize,
    gate: Gate,
}

impl Untouched {
    fn new(place: &Place, untouched: usize) -> Arc<Untouched> {
        Arc::new(Untouched {
            keys: place.keys.clone(),
            untouched: AtomicUsize::new(untouched),
            gate: Gate::default(),
        })
    }
}

struct Waiting<'a> {
    signer: Box<dyn Signer + 'a>,
    keys: &'a Untouched,
}

impl Keys for Untouched {
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, Failure> {
        Ok(Box::new(Waiting {
            signer: self.keys.signer(key)?,
            keys: self,
        }))
    }
}

impl Signer for Waiting<'_> {
    fn public_key(&self) -> &ssh_key::PublicKey {
        self.signer.public_key()
    }

    fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
        let untouched = self
            .keys
            .untouched
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                left.checked_sub(1)
            })
            .is_ok();
        if untouched {
            self.keys.gate.wait();
        }
        self.signer.sign(namespace, act)
    }

    fn tell(&self, words: &str) {
        self.signer.tell(words);
    }
}

/// A store whose one person is chuck, whose key Boom's settings name,
/// with a narrative proposed: giving its target, `<name>@<version>`.
fn a_narrative(place: &Place) -> String {
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    let story = place.narrative(NAME, TITLE, NARRATIVE, &[]);
    format!("{NAME}@{}", story["version"].as_str().unwrap())
}

/// The page of `target` for chuck, whose acts `keys` sign, each
/// signature bound to [`BOUND`].
fn page_of(place: &Place, target: Option<&str>, keys: Arc<Untouched>) -> Served {
    let options = boom::page::Options {
        target: target.map(str::to_owned),
        view: None,
        port: super::page::PORT,
        open: false,
        idle: 60,
        person: Some("chuck".to_owned()),
    };
    served_with(place, &place.location(), options, keys).touch_for(BOUND)
}

/// The note `body` on `target` sent from the page's own form, answered
/// as soon as it ends or its key waits.
fn note(page: &Served, target: &str, body: &str) -> Response {
    page.answer(
        "POST",
        &format!("/{}/n/{target}/note", page.token),
        &[
            ("Host", &page.host()),
            ("Origin", &format!("http://{}", page.host())),
        ],
        body,
    )
}

/// The notes of the log, each its words.
fn noted(place: &Place) -> Vec<String> {
    place
        .log()
        .iter()
        .filter(|entry| entry["act"] == "noted")
        .map(|entry| {
            let signed: Value = serde_json::from_str(entry["signed"].as_str().unwrap()).unwrap();
            signed["words"].as_str().unwrap().to_owned()
        })
        .collect()
}

/// The box that the page shows at the place of an act, where it shows
/// one.
fn asking(html: &str) -> Option<&str> {
    let start = html.find("<div class=\"box asking")?;
    let rest = &html[start..];
    Some(&rest[..rest.find("</div>").unwrap()])
}

/// A key that never answers within the bound: the page asks for the touch
/// at the paragraph, then says that the signature timed out, writes no
/// note, and offers the note again; it takes another note while that key
/// still waits, and the late signature writes nothing.
#[test]
fn a_key_that_never_answers_asks_for_the_touch_then_times_out() {
    let place = Place::new();
    let target = a_narrative(&place);
    let keys = Untouched::new(&place, 1);
    let signed = keys.keys.signatures();
    let page = page_of(&place, Some(&target), Arc::clone(&keys));

    let response = note(&page, &target, "paragraph=3&words=Say+what+a+drive+is.");
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}/n/{target}#p3", page.token).as_str())
    );

    // The page answers while the key waits, and asks for the touch at
    // paragraph 3, naming the key of Boom's settings.
    let html = page.page(&target).body;
    let box_ = asking(&html).unwrap_or_else(|| panic!("no box: {html}"));
    assert!(
        box_.contains("Touch your security key to sign the note."),
        "{box_}"
    );
    assert!(box_.contains("keys/chuck"), "{box_}");
    assert!(box_.contains("400ms"), "{box_}");
    let at = html.find("id=\"p3\"").unwrap();
    let shown = html.find("Touch your security key").unwrap();
    assert!(
        shown > at && html[at..shown].find("id=\"p4\"").is_none(),
        "the box is not at paragraph 3: {html}"
    );
    assert!(
        html.contains(&format!(
            "<meta http-equiv=\"refresh\" content=\"2; url=/{}/n/{target}#p3\">",
            page.token
        )),
        "{html}"
    );
    assert_eq!(noted(&place), Vec::<String>::new());

    // Once the key has waited its bound, the page says the signature
    // timed out, wrote nothing, and gives the note again to try.
    std::thread::sleep(BOUND + Duration::from_millis(100));
    let html = page.page(&target).body;
    let box_ = asking(&html).unwrap_or_else(|| panic!("no box: {html}"));
    assert!(box_.contains("The signature timed out."), "{box_}");
    assert!(
        box_.contains(
            "No touch came within 400ms, so the signature was abandoned, and no note was written."
        ),
        "{box_}"
    );
    assert!(box_.contains("Try again"), "{box_}");
    assert!(
        box_.contains(&format!("action=\"/{}/n/{target}/note\"", page.token)),
        "{box_}"
    );
    assert!(
        box_.contains("<textarea name=\"words\" required>Say what a drive is.</textarea>"),
        "{box_}"
    );
    assert!(!html.contains("http-equiv=\"refresh\""), "{html}");
    assert_eq!(noted(&place), Vec::<String>::new());
    // It says so once.
    assert_eq!(asking(&page.page(&target).body), None);

    // The page takes another note while the first key still waits.
    let response = note(&page, &target, "paragraph=2&words=Name+the+claim.");
    assert_eq!(response.status, 303, "{}", response.body);
    page.settled_but(1);
    assert_eq!(noted(&place), ["Name the claim."]);

    // The touch that comes after the bound signs, and writes nothing.
    keys.gate.open();
    page.settled();
    assert_eq!(noted(&place), ["Name the claim."]);
    assert_eq!(keys.keys.signatures(), signed + 2);
}

/// A key that answers while the page asks for the touch: the note is
/// written once, and the page shows it with no box.
#[test]
fn a_key_that_answers_records_the_note_once() {
    let place = Place::new();
    let target = a_narrative(&place);
    let keys = Untouched::new(&place, 1);
    let signed = keys.keys.signatures();
    let page = page_of(&place, Some(&target), Arc::clone(&keys)).touch_for(Duration::from_secs(60));

    let response = note(&page, &target, "paragraph=3&words=Say+what+a+drive+is.");
    assert_eq!(response.status, 303, "{}", response.body);
    let html = page.page(&target).body;
    assert!(
        asking(&html).is_some_and(|box_| box_.contains("Touch your security key")),
        "{html}"
    );

    // Another act while the key waits is refused, and writes nothing.
    let busy = note(&page, &target, "paragraph=2&words=Name+the+claim.");
    assert_eq!(busy.status, 409, "{}", busy.body);
    assert!(
        busy.body.contains("waits for a touch to sign another act"),
        "{}",
        busy.body
    );

    keys.gate.open();
    page.settled();
    assert_eq!(noted(&place), ["Say what a drive is."]);
    assert_eq!(keys.keys.signatures(), signed + 1);
    let html = page.page(&target).body;
    assert_eq!(asking(&html), None, "{html}");
    assert!(!html.contains("http-equiv=\"refresh\""), "{html}");
    assert_eq!(
        html.matches("Say what a drive is.</p>").count(),
        1,
        "{html}"
    );
}

/// An accept on the view "Waiting on you" whose key never answers within
/// the bound: the page asks for the touch at the batch, then says the
/// signature timed out at the batch, accepts nothing, and gives Try
/// again with the act's form.
#[test]
fn an_accept_whose_key_never_answers_times_out_at_its_batch() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    place.proposed(MONEY, "Every amount names its currency.");
    let keys = Untouched::new(&place, 1);
    let page = page_of(&place, None, Arc::clone(&keys));
    let before = place.log().len();

    let response = page.answer(
        "POST",
        &format!("/{}/waiting/act", page.token),
        &[
            ("Host", &page.host()),
            ("Origin", &format!("http://{}", page.host())),
        ],
        &format!("batch=ruling-{MONEY}&act=accept&reason=&back=%2Fwaiting"),
    );
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(format!("/{}/waiting#ruling-{MONEY}", page.token).as_str())
    );
    let html = page.at("waiting").body;
    let batch = &html[html.find(&format!("id=\"ruling-{MONEY}\"")).unwrap()..];
    assert!(
        asking(batch)
            .is_some_and(|box_| box_.contains("Touch your security key to sign the accept.")),
        "{html}"
    );

    std::thread::sleep(BOUND + Duration::from_millis(100));
    let html = page.at("waiting").body;
    let batch = &html[html.find(&format!("id=\"ruling-{MONEY}\"")).unwrap()..];
    let box_ = asking(batch).unwrap_or_else(|| panic!("no box: {html}"));
    assert!(
        box_.contains("no accept was written") && box_.contains("Try again"),
        "{box_}"
    );
    for field in [
        format!("name=\"batch\" value=\"ruling-{MONEY}\""),
        "name=\"act\" value=\"accept\"".to_owned(),
        "name=\"back\" value=\"/waiting\"".to_owned(),
    ] {
        assert!(box_.contains(&field), "{field}: {box_}");
    }

    keys.gate.open();
    page.settled();
    assert_eq!(place.log().len(), before);
}
