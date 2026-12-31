//! The page's acts while the person's key waits for a touch: the form's
//! answer waits for the act, while the page answers each other request
//! and asks for the touch where the act was made, naming the key as the
//! person knows it, with no refresh; at its bound the page lets the
//! signature go, ends the key's program, writes no act and offers to try
//! again; a failure of the key's program says what to do; a note, which no
//! key signs, is written meanwhile; and the page of the answer draws open
//! again each note form that the person had open
//! (the-page-asks-for-the-touch-where-the-act-was-made,
//! the-page-abandons-a-signature-that-no-touch-answers-in-two-minutes,
//! no-page-loses-what-a-person-has-typed,
//! a-wait-or-a-failure-shows-where-the-person-acted,
//! an-act-a-page-lets-go-leaves-nothing-running,
//! a-note-takes-no-touch-and-the-end-of-a-round-takes-one).

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use boom::sign::{Key, Keys, SignError, Signer, Touch};
use boom::Failure;
use serde_json::Value;

use super::page::{served_with, Response, Served};
use super::support::{Place, SoftKeys, NARRATIVE};

const NAME: &str = "boom-end-to-end";
const TITLE: &str = "Boom, end to end";
const MONEY: &str = "money-has-currency";
const OWNER: &str = "a-drive-has-one-owner";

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

    /// Waits until the test opens the gate, or, where `halt` is given,
    /// until it is set: false then.
    fn wait(&self, halt: Option<&weir_bounded::Halt>) -> bool {
        let mut open = self.open.lock().unwrap();
        while !*open {
            if halt.is_some_and(weir_bounded::Halt::halted) {
                return false;
            }
            open = self
                .opened
                .wait_timeout(open, Duration::from_millis(5))
                .unwrap()
                .0;
        }
        true
    }
}

/// How a stand-in key's program ends where the page lets its signature
/// go.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Program {
    /// It ends with the halt, as `boom sign`'s group does.
    Ends,
    /// It runs on until the test opens the gate, however late, as a
    /// program that no one ends.
    RunsOn,
}

/// A stand-in of the person's key: its first `untouched` signatures wait
/// at the gate as a key waits for a touch, and sign once the test opens
/// it; each one after signs at once, or fails with `fails` where it is
/// given. The page's own check of the key asks for a signer and signs
/// nothing, so the count is of signatures.
struct Untouched {
    keys: SoftKeys,
    untouched: AtomicUsize,
    gate: Gate,
    program: Program,
    fails: Option<&'static str>,
}

impl Untouched {
    fn new(place: &Place, untouched: usize, program: Program) -> Arc<Untouched> {
        Arc::new(Untouched {
            keys: place.keys.clone(),
            untouched: AtomicUsize::new(untouched),
            gate: Gate::default(),
            program,
            fails: None,
        })
    }

    /// A key whose program fails at once with `words` on its standard
    /// error, as `ssh-keygen` does.
    fn failing(place: &Place, words: &'static str) -> Arc<Untouched> {
        Arc::new(Untouched {
            keys: place.keys.clone(),
            untouched: AtomicUsize::new(0),
            gate: Gate::default(),
            program: Program::Ends,
            fails: Some(words),
        })
    }
}

struct Waiting<'a> {
    signer: Box<dyn Signer + 'a>,
    keys: &'a Untouched,
    touch: Option<Touch>,
}

impl Keys for Untouched {
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, Failure> {
        Ok(Box::new(Waiting {
            signer: self.keys.signer(key)?,
            keys: self,
            touch: None,
        }))
    }

    fn bounded(&self, key: &Key, touch: &Touch) -> Result<Box<dyn Signer + '_>, Failure> {
        Ok(Box::new(Waiting {
            signer: self.keys.signer(key)?,
            keys: self,
            touch: Some(touch.clone()),
        }))
    }
}

impl Signer for Waiting<'_> {
    fn public_key(&self) -> &ssh_key::PublicKey {
        self.signer.public_key()
    }

    fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError> {
        let ended = |why: &str| SignError::NotSigned {
            program: PathBuf::from("ssh-keygen"),
            why: why.to_owned(),
        };
        if let Some(words) = self.keys.fails {
            return Err(ended(&format!("ended with exit status: 255: {words}")));
        }
        let untouched = self
            .keys
            .untouched
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                left.checked_sub(1)
            })
            .is_ok();
        if untouched {
            let halt = match self.keys.program {
                Program::Ends => self.touch.as_ref().map(Touch::halt),
                Program::RunsOn => None,
            };
            if !self.keys.gate.wait(halt) {
                return Err(ended("was ended"));
            }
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
        correlation: None,
        port: super::page::PORT,
        open: false,
        idle: 60,
        touch_for: BOUND,
    };
    served_with(place, &place.location(), options, keys)
}

/// A store whose one person is chuck, whose key Boom's settings name, with
/// two rulings that wait, [`MONEY`] and [`OWNER`].
fn two_rulings(place: &Place) {
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    place.proposed(MONEY, "Every amount names its currency.");
    place.proposed(OWNER, "A drive has one owner.");
}

/// The form `body` sent from the page's own form to `path` under the token,
/// answered once its act has ended.
fn sent(page: &Served, path: &str, body: &str) -> Response {
    page.answer(
        "POST",
        &format!("/{}/{path}", page.token),
        &[
            ("Host", &page.host()),
            ("Origin", &format!("http://{}", page.host())),
        ],
        body,
    )
}

/// The note `body` on `target` sent from the page's own form.
fn note(page: &Served, target: &str, body: &str) -> Response {
    sent(page, &format!("n/{target}/note"), body)
}

/// The act `act` on the ruling `name`, with the form's `reason`, sent from
/// the view "Waiting on you", answered once the act has ended.
fn act(page: &Served, name: &str, act: &str, reason: &str) -> Response {
    sent(
        page,
        "waiting/act",
        &format!("batch=ruling-{name}&act={act}&reason={reason}&back=%2Fwaiting"),
    )
}

/// The part of `html` of the ruling `name`.
fn ruling(html: &str, name: &str) -> String {
    let start = html
        .find(&format!("id=\"ruling-{name}\""))
        .unwrap_or_else(|| panic!("no ruling {name}: {html}"));
    let rest = &html[start..];
    rest[..rest.find("</section>").unwrap()].to_owned()
}

/// Where the view "Waiting on you" gives the ruling `name`.
fn at_ruling(page: &Served, name: &str) -> String {
    format!("/{}/waiting#ruling-{name}", page.token)
}

/// Waits until the page at `path` asks for a touch, and gives its HTML.
fn waits(page: &Served, path: &str) -> String {
    let until = std::time::Instant::now() + Duration::from_secs(30);
    loop {
        let html = page.at(path).body;
        if asking(&html).is_some() {
            return html;
        }
        assert!(
            std::time::Instant::now() < until,
            "the key never waited: {html}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// How many entries of the act `act` the log holds that count.
fn counted(place: &Place, act: &str) -> usize {
    place
        .log()
        .iter()
        .filter(|entry| entry["act"] == act && entry["counted"] == true)
        .count()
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
/// one, to its end; not the one of the `<template>` that the page script
/// shows at a form that it sends.
fn asking(html: &str) -> Option<String> {
    let shown = match html.find("<template class=\"asking\">") {
        Some(start) => {
            let end = start + html[start..].find("</template>").unwrap();
            format!("{}{}", &html[..start], &html[end..])
        }
        None => html.to_owned(),
    };
    let start = shown.find("<div class=\"box asking")?;
    let rest = &shown[start..];
    let end = rest.find("</div>\n").unwrap();
    Some(rest[..end].to_owned())
}

/// The part of `html` from paragraph `n` to the next.
fn paragraph(html: &str, n: u64) -> &str {
    let start = html
        .find(&format!("id=\"p{n}\""))
        .unwrap_or_else(|| panic!("no paragraph {n}: {html}"));
    let rest = &html[start..];
    let end = rest
        .find(&format!("id=\"p{}\"", n + 1))
        .unwrap_or(rest.len());
    &rest[..end]
}

/// A key that waits: the answer of a narrative batch's send back waits,
/// while the page asked for meanwhile says at the acts' form to touch the
/// key, names it as the person knows it, and holds no refresh; at the bound
/// the form is answered 303 to its place, which says once that the signature
/// timed out, with the reason in a form that sends it again; and Try again
/// signs.
#[test]
fn a_key_that_never_answers_asks_for_the_touch_then_times_out() {
    let place = Place::new();
    let target = a_narrative(&place);
    let keys = Untouched::new(&place, 1, Program::Ends);
    let page = page_of(&place, Some(&target), Arc::clone(&keys));
    let shown = format!("n/{target}");
    let send_back = format!(
        "batch=narrative-{NAME}&act=send-back&reason=Say+what+a+drive+is.&back=%2Fn%2F{target}"
    );
    let its_place = format!("/{}/n/{target}#narrative-{NAME}", page.token);

    std::thread::scope(|scope| {
        let answered = scope.spawn(|| sent(&page, "waiting/act", &send_back));

        // The page answers while the key waits, and asks for the touch at
        // the acts' form, naming the key of Boom's settings.
        let html = waits(&page, &shown);
        assert!(
            !answered.is_finished(),
            "the form was answered while its key waits"
        );
        let box_ = asking(&html).unwrap();
        for words in [
            "Touch your security key to sign the <span class=\"act\">send back</span>.",
            "Touch your security key when it blinks: <code>ED25519-SK SHA256:",
            "keys/chuck",
            "A prompt from another program, such as 1Password, is not Boom's.",
            "400ms",
        ] {
            assert!(box_.contains(words), "{words}: {box_}");
        }
        assert!(!html.contains("http-equiv=\"refresh\""), "{html}");
        assert_eq!(counted(&place, "rejected"), 0);

        // At the bound the form is answered 303 to its place.
        let response = answered.join().unwrap();
        assert_eq!(response.status, 303, "{}", response.body);
        assert_eq!(response.header("Location"), Some(its_place.as_str()));
    });
    // The key's program ended with the halt, so no thread signs.
    page.settled();

    let html = page.page(&target).body;
    let box_ = asking(&html).unwrap_or_else(|| panic!("no box: {html}"));
    for words in [
        "The signature timed out.",
        "No touch came within 400ms, so the signature was abandoned, and no send back was written.",
        "<textarea name=\"reason\">Say what a drive is.</textarea>",
        "name=\"act\" value=\"send-back\"",
        "<button type=\"submit\">Try again</button>",
    ] {
        assert!(box_.contains(words), "{words}: {box_}");
    }
    assert!(!html.contains("http-equiv=\"refresh\""), "{html}");
    assert_eq!(counted(&place, "rejected"), 0);
    // It says so once.
    let html = page.page(&target).body;
    assert!(asking(&html).is_none(), "{html}");

    // Try again sends the same fields, and the key signs.
    let response = sent(&page, "waiting/act", &send_back);
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(counted(&place, "rejected"), 1);
}

/// Try again after a timeout sends the field of each note that the form
/// gave, so the send back that it asks for names them.
#[test]
fn try_again_sends_the_notes_of_the_form() {
    let place = Place::new();
    let target = a_narrative(&place);
    let name = place.noted(&target, 2, "Name the claim.")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    let keys = Untouched::new(&place, 1, Program::Ends);
    let page = page_of(&place, Some(&target), keys);
    let response = sent(
        &page,
        "waiting/act",
        &format!("batch=narrative-{NAME}&act=send-back&reason=&back=%2Fn%2F{target}&note={name}"),
    );
    assert_eq!(response.status, 303, "{}", response.body);
    page.settled();
    let html = page.page(&target).body;
    let box_ = asking(&html).unwrap_or_else(|| panic!("no box: {html}"));
    assert!(box_.contains("The signature timed out."), "{box_}");
    assert!(
        box_.contains(&format!("name=\"note\" value=\"{name}\"")),
        "{box_}"
    );
}

/// The page takes a note and another accept after an accept timed out.
#[test]
fn another_note_after_the_timeout() {
    let place = Place::new();
    two_rulings(&place);
    let money = place.show(MONEY)["newest"]["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let keys = Untouched::new(&place, 1, Program::Ends);
    let page = page_of(&place, None, keys);
    assert_eq!(act(&page, MONEY, "accept", "").status, 303);
    page.settled();
    assert_eq!(counted(&place, "accepted"), 0);

    let response = sent(
        &page,
        &format!("claims/{MONEY}@{money}/note"),
        "paragraph=0&words=Name+the+code.",
    );
    assert_eq!(response.status, 303, "{}", response.body);
    let response = act(&page, OWNER, "accept", "");
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(noted(&place), ["Name the code."]);
    assert_eq!(counted(&place, "accepted"), 1);
}

/// A touch after the bound, of a key's program that runs on, writes
/// nothing, and the page takes another act meanwhile.
#[test]
fn a_touch_after_the_bound_writes_nothing() {
    let place = Place::new();
    two_rulings(&place);
    let keys = Untouched::new(&place, 1, Program::RunsOn);
    let signed = keys.keys.signatures();
    let page = page_of(&place, None, Arc::clone(&keys));

    let response = act(&page, MONEY, "accept", "");
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(counted(&place, "accepted"), 0);

    let response = act(&page, OWNER, "accept", "");
    assert_eq!(response.status, 303, "{}", response.body);
    page.settled_but(1);
    assert_eq!(counted(&place, "accepted"), 1);

    keys.gate.open();
    page.settled();
    assert_eq!(counted(&place, "accepted"), 1);
    assert_eq!(keys.keys.signatures(), signed + 2);
    let html = page.at("waiting").body;
    assert!(html.contains(&format!("id=\"ruling-{MONEY}\"")), "{html}");
}

/// A key that answers while the form waits: the form is answered once the
/// key signs, and the accept is written once, by one signature, with no box.
#[test]
fn a_key_that_answers_records_the_accept_once() {
    let place = Place::new();
    two_rulings(&place);
    let keys = Untouched::new(&place, 1, Program::Ends);
    let signed = keys.keys.signatures();
    let page = page_of(&place, None, Arc::clone(&keys)).touch_for(Duration::from_secs(60));

    std::thread::scope(|scope| {
        let answered = scope.spawn(|| act(&page, MONEY, "accept", ""));
        waits(&page, "waiting");
        assert!(
            !answered.is_finished(),
            "the form was answered while its key waits"
        );
        keys.gate.open();
        let response = answered.join().unwrap();
        assert_eq!(response.status, 303, "{}", response.body);
        assert_eq!(
            response.header("Location"),
            Some(at_ruling(&page, MONEY).as_str())
        );
    });
    assert_eq!(counted(&place, "accepted"), 1);
    assert_eq!(keys.keys.signatures(), signed + 1);
    let html = page.at("waiting").body;
    assert!(asking(&html).is_none(), "{html}");
    assert!(!html.contains("http-equiv=\"refresh\""), "{html}");
    assert!(!html.contains(&format!("id=\"ruling-{MONEY}\"")), "{html}");
}

/// Another act that a key signs, while the key waits, is answered 409, and
/// writes nothing.
#[test]
fn another_act_while_the_key_waits() {
    let place = Place::new();
    two_rulings(&place);
    let keys = Untouched::new(&place, 1, Program::Ends);
    let page = page_of(&place, None, Arc::clone(&keys)).touch_for(Duration::from_secs(60));

    std::thread::scope(|scope| {
        let answered = scope.spawn(|| act(&page, MONEY, "accept", ""));
        waits(&page, "waiting");
        let before = place.log();
        let busy = act(&page, OWNER, "drop", "Not+now.");
        assert_eq!(busy.status, 409, "{}", busy.body);
        assert!(
            busy.body.contains("waits for a touch to sign another act"),
            "{}",
            busy.body
        );
        assert_eq!(place.log(), before);
        assert!(
            !answered.is_finished(),
            "the form was answered while its key waits"
        );
        keys.gate.open();
        assert_eq!(answered.join().unwrap().status, 303);
    });
    assert_eq!(counted(&place, "accepted"), 1);
    assert_eq!(counted(&place, "rejected"), 0);
}

/// A note sent while the key of an accept waits is written on the request,
/// with no signature, and the accept waits on, and counts once its key
/// signs.
#[test]
fn a_note_while_the_key_of_an_act_waits() {
    let place = Place::new();
    let target = a_narrative(&place);
    place.proposed(MONEY, "Every amount names its currency.");
    let keys = Untouched::new(&place, 1, Program::Ends);
    let signed = keys.keys.signatures();
    let page = page_of(&place, None, Arc::clone(&keys)).touch_for(Duration::from_secs(60));

    std::thread::scope(|scope| {
        let answered = scope.spawn(|| act(&page, MONEY, "accept", ""));
        waits(&page, "waiting");
        let response = note(&page, &target, "paragraph=2&words=Name+the+claim.");
        assert_eq!(response.status, 303, "{}", response.body);
        assert_eq!(
            response.header("Location"),
            Some(format!("/{}/n/{target}#p2", page.token).as_str())
        );
        let last = place.log().pop().unwrap();
        assert_eq!(last["act"], "noted", "{last}");
        assert_eq!(last["signature"], Value::Null, "{last}");
        assert_eq!(last["counted"], true, "{last}");
        let html = page.page(&target).body;
        assert!(paragraph(&html, 2).contains("Name the claim."), "{html}");
        assert!(asking(&html).is_none(), "{html}");

        // The accept waits on.
        assert!(
            !answered.is_finished(),
            "the note answered the accept's form"
        );
        assert!(asking(&page.at("waiting").body).is_some());
        assert_eq!(counted(&place, "accepted"), 0);
        keys.gate.open();
        assert_eq!(answered.join().unwrap().status, 303);
    });
    assert_eq!(counted(&place, "accepted"), 1);
    assert_eq!(keys.keys.signatures(), signed + 1);
}

/// An accept on the view "Waiting on you" whose key never answers within
/// the bound: the page asks for the touch at the ruling, then the form is
/// answered 303 to the ruling, which says the signature timed out, accepts
/// nothing, and gives Try again with the act's form.
#[test]
fn an_accept_whose_key_never_answers_times_out_at_its_batch() {
    let place = Place::new();
    two_rulings(&place);
    let keys = Untouched::new(&place, 1, Program::Ends);
    let page = page_of(&place, None, Arc::clone(&keys));
    let before = place.log().len();

    std::thread::scope(|scope| {
        let answered = scope.spawn(|| act(&page, MONEY, "accept", ""));
        let html = waits(&page, "waiting");
        assert!(
            asking(&ruling(&html, MONEY)).is_some_and(|box_| box_.contains(
                "Touch your security key to sign the <span class=\"act\">accept</span>."
            )),
            "{html}"
        );
        assert!(asking(&ruling(&html, OWNER)).is_none(), "{html}");
        let response = answered.join().unwrap();
        assert_eq!(response.status, 303, "{}", response.body);
        assert_eq!(
            response.header("Location"),
            Some(at_ruling(&page, MONEY).as_str())
        );
    });

    let html = page.at("waiting").body;
    let box_ = asking(&ruling(&html, MONEY)).unwrap_or_else(|| panic!("no box: {html}"));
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
    // Try again is a form of the batch's place and act, which the page
    // script holds the page for as it does for the batch's own form.
    assert!(
        box_.contains(&format!(
            "<form class=\"round\" method=\"post\" action=\"/{}/waiting/act\" data-at=\"ruling-{MONEY}\" data-act=\"accept\">",
            page.token
        )),
        "{box_}"
    );
    page.settled();
    assert_eq!(place.log().len(), before);
}

/// The reason that the person wrote on another batch's form goes with
/// an act's form, and the view of the answer gives it in that form once
/// (no-page-loses-what-a-person-has-typed).
#[test]
fn a_batchs_reason_kept_by_the_page_of_the_answer() {
    let place = Place::new();
    two_rulings(&place);
    let keys = Untouched::new(&place, 0, Program::Ends);
    let page = page_of(&place, None, keys);
    let reason_of = |html: &str| {
        let at = html.find(&format!("id=\"ruling-{OWNER}\"")).unwrap();
        let rest = &html[at..];
        let start = rest.find("<textarea name=\"reason\">").unwrap();
        let rest = &rest[start + "<textarea name=\"reason\">".len()..];
        rest[..rest.find("</textarea>").unwrap()].to_owned()
    };

    let response = page.answer(
        "POST",
        &format!("/{}/waiting/act", page.token),
        &[
            ("Host", &page.host()),
            ("Origin", &format!("http://{}", page.host())),
        ],
        &format!(
            "batch=ruling-{MONEY}&act=accept&reason=&back=%2Fwaiting&keep=ruling-{OWNER}&keep-words=Not+yet%3A+name+the+owner."
        ),
    );
    assert_eq!(response.status, 303, "{}", response.body);
    let html = page.at("waiting").body;
    assert!(!html.contains(&format!("id=\"ruling-{MONEY}\"")), "{html}");
    assert_eq!(reason_of(&html), "Not yet: name the owner.");

    // The view after it gives the reason empty.
    assert_eq!(reason_of(&page.at("waiting").body), "");
}

/// A key that is not plugged in: the form of a drop is answered 303 to its
/// ruling, which says, in the person's words, what to do, gives the
/// program's own words under them, and the reason in a form with Try again.
#[test]
fn a_key_that_is_not_plugged_in_says_what_to_do() {
    let place = Place::new();
    two_rulings(&place);
    let keys = Untouched::failing(&place, "Couldn't sign message: device not found");
    let page = page_of(&place, None, keys);

    let response = act(&page, MONEY, "drop", "Not+this+month.");
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(
        response.header("Location"),
        Some(at_ruling(&page, MONEY).as_str())
    );
    let html = page.at("waiting").body;
    let box_ = asking(&ruling(&html, MONEY)).unwrap_or_else(|| panic!("no box: {html}"));
    for words in [
        "Boom couldn't reach your security key. Check that it's plugged in, then try again.",
        "No drop was written.",
        "Couldn&#39;t sign message: device not found",
        "<textarea name=\"reason\">Not this month.</textarea>",
        "Try again",
    ] {
        assert!(box_.contains(words), "{words}: {box_}");
    }
    assert_eq!(counted(&place, "rejected"), 0);
}

/// Another failure of the key's program says that the key did not sign.
#[test]
fn another_failure_of_the_keys_program() {
    let place = Place::new();
    two_rulings(&place);
    let keys = Untouched::failing(&place, "Couldn't sign message: invalid format");
    let page = page_of(&place, None, keys);

    let response = act(&page, MONEY, "accept", "");
    assert_eq!(response.status, 303, "{}", response.body);
    let html = page.at("waiting").body;
    let box_ = asking(&ruling(&html, MONEY)).unwrap_or_else(|| panic!("no box: {html}"));
    for words in [
        "Your security key did not sign the accept.",
        "invalid format",
        "Try again",
    ] {
        assert!(box_.contains(words), "{words}: {box_}");
    }
    assert_eq!(counted(&place, "accepted"), 0);
}

/// The page of the answer draws open each note form that the form kept,
/// with its words, once.
#[test]
fn a_form_kept_by_the_page_of_the_answer() {
    let place = Place::new();
    let target = a_narrative(&place);
    let keys = Untouched::new(&place, 0, Program::Ends);
    let page = page_of(&place, Some(&target), keys);

    let response = note(
        &page,
        &target,
        "paragraph=3&words=Say+what+a+drive+is.&keep=p2&keep-words=Name+it.",
    );
    assert_eq!(response.status, 303, "{}", response.body);
    assert_eq!(noted(&place), ["Say what a drive is."]);
    let html = page.page(&target).body;
    let at = paragraph(&html, 2);
    assert!(at.contains("<details class=\"write\" open>"), "{at}");
    assert!(
        at.contains("name=\"words\" required>Name it.</textarea>"),
        "{at}"
    );
    assert!(
        at.contains("<button type=\"submit\">Send note</button>"),
        "{at}"
    );
    assert!(asking(&html).is_none(), "{html}");

    // The page after it draws the form closed and empty.
    let html = page.page(&target).body;
    let at = paragraph(&html, 2);
    assert!(at.contains("<details class=\"write\"><summary"), "{at}");
    assert!(!at.contains("Name it.</textarea>"), "{at}");
}

/// The passphrase program of Boom's settings is named while the key
/// waits, with the words that only the touch signs.
#[test]
fn the_passphrase_program_named_while_the_key_waits() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let askpass = place.env.home.as_ref().unwrap().join("bin").join("askpass");
    let folder = place.env.xdg_config_home.as_ref().unwrap().join("boom");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("config.toml"),
        format!(
            "[key]\npath = \"{chuck}\"\naskpass = \"{}\"\n",
            askpass.display()
        ),
    )
    .unwrap();
    place.proposed(MONEY, "Every amount names its currency.");
    let keys = Untouched::new(&place, 1, Program::Ends);
    let page = page_of(&place, None, Arc::clone(&keys));

    std::thread::scope(|scope| {
        let answered = scope.spawn(|| act(&page, MONEY, "accept", ""));
        let html = waits(&page, "waiting");
        let box_ = asking(&ruling(&html, MONEY)).unwrap();
        assert!(
            box_.contains(
                "Its passphrase program, <code>~/bin/askpass</code>, may ask first. Only the touch of the key signs the <span class=\"act\">accept</span>."
            ),
            "{box_}"
        );
        assert!(!box_.contains("1Password"), "{box_}");
        keys.gate.open();
        assert_eq!(answered.join().unwrap().status, 303);
    });
}
