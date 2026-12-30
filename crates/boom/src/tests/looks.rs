//! An act that can never be written is refused before the person touches
//! their key: before any key signs, boom looks whether the store, and the
//! cloud where the drive has one, takes the event that the act writes, and
//! whether the rules allow it as the store stands. Each key here is made in
//! software and counts its signatures, a touch each: none for an act that
//! can't be written, and one for one that can.

use std::path::Path;
use std::sync::Arc;

use boom::host::{self, Host, Looked};
use weir_resident::check::Spoken;

use super::page::{served_with, Served, PORT};
use super::support::{self, Place};

/// A store that takes an agent's proposals alone, so no act of a person can
/// be written to it.
const NO_ACTS: boom::store::Speaks = boom::store::Speaks(Spoken {
    names: &["v1.Proposed", "v6.IntentProposed"],
    checker: boom::events::checker,
    makers: &[],
});

const MONEY: &str = "money-has-currency";
const CHECKOUT: &str = "checkout-in-under-a-minute";

/// What each refusal of a look says after the words of the commit's.
const TO_DO: &str = "No key was asked to sign: update boom on this machine, and then act again";

/// A place of ada, an owner whose key the settings name, and bo, with a
/// claim to accept, one to reject, and an intent, each proposed by an agent;
/// and each act that a person's key signs on them, with the event that it
/// writes.
fn acts(place: &Place) -> Vec<(Vec<String>, &'static str)> {
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    let (cy, passkey) = (place.key("cy", 5), place.passkey("bo-passkey", 4));
    // bo holds two keys, so that one can go.
    let second = place.key("bo-second", 6);
    place.json(&["key", "add", "bo", &format!("{second}.pub"), "--key", &ada]);
    let accepted = place.proposed(MONEY, "Every amount names its currency.");
    let rejected = place.proposed("orders-are-paid-once", "An order is paid once.");
    let intent = place.json(&[
        "intent",
        "propose",
        CHECKOUT,
        "A buyer checks out in under a minute.",
        "--provenance",
        "run-1",
    ])["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let act = |args: &[&str]| {
        let mut args: Vec<String> = args.iter().map(ToString::to_string).collect();
        args.extend(["--key".to_owned(), ada.clone()]);
        args
    };
    vec![
        (
            act(&["key", "add", "bo", &format!("{passkey}.pub")]),
            "v2.KeyAdded",
        ),
        (
            act(&["key", "remove", "bo", &format!("{bo}.pub")]),
            "v2.KeyRemoved",
        ),
        (
            act(&["register", "cy", &format!("{cy}.pub")]),
            "v1.Registered",
        ),
        (
            act(&["accept", &format!("{MONEY}@{accepted}")]),
            "v1.Accepted",
        ),
        (
            act(&[
                "reject",
                &format!("orders-are-paid-once@{rejected}"),
                "--reason",
                "Not yet.",
            ]),
            "v1.Rejected",
        ),
        (
            act(&["intent", "accept", &format!("{CHECKOUT}@{intent}")]),
            "v7.IntentAnswered",
        ),
    ]
}

/// Runs `args`, giving its outcome and how many times it touched a key.
fn touches(place: &Place, args: &[String]) -> (boom::cli::Outcome, usize) {
    let before = place.keys.signatures();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let outcome = place.run(&args);
    (outcome, place.keys.signatures() - before)
}

/// Runs each of `acts`, each refused with its event's name and what to do,
/// with no touch, no word of the act told, and nothing appended.
fn each_refused_untouched(place: &Place, acts: &[(Vec<String>, &str)]) {
    let (log, told) = (place.log(), place.keys.told());
    for (args, event) in acts {
        let (outcome, touched) = touches(place, args);
        assert_eq!(outcome.code, 2, "{args:?}: {outcome:?}");
        assert!(
            outcome.stderr.contains(&format!(
                "the store `boom_local` refused the commit, as its event `1`, `{event}`,"
            )),
            "{args:?}: {outcome:?}"
        );
        assert!(outcome.stderr.contains(TO_DO), "{args:?}: {outcome:?}");
        assert_eq!(touched, 0, "{args:?} touched a key");
    }
    assert_eq!(place.log(), log);
    assert_eq!(place.keys.told(), told);
}

/// Runs each of `acts`, each written with one touch.
fn each_written_with_one_touch(place: &Place, acts: &[(Vec<String>, &str)]) {
    for (args, event) in acts {
        let (outcome, touched) = touches(place, args);
        assert_eq!(outcome.code, 0, "{args:?}: {outcome:?}");
        assert_eq!(touched, 1, "{args:?}");
        assert_eq!(
            place.event_names().last().map(String::as_str),
            Some(*event),
            "{args:?}"
        );
    }
}

/// Each act that a person's key signs, on a store that does not take its
/// event, is refused with no touch; on a store that takes it, it is written
/// with one.
#[test]
fn an_act_touches_the_key_only_where_the_store_takes_its_event() {
    let mut place = Place::new();
    let acts = acts(&place);
    place.env.store_speaks = NO_ACTS;
    each_refused_untouched(&place, &acts);
    place.env.store_speaks = boom::store::Speaks::default();
    each_written_with_one_touch(&place, &acts);
}

/// A note takes no key and no look: on a store that does not take its
/// event, its commit refuses it, naming the event, and nothing is appended.
#[test]
fn a_note_whose_event_the_store_does_not_take() {
    let mut place = Place::new();
    place.made();
    let version = place.proposed(MONEY, "Every amount names its currency.");
    let log = place.log();
    place.env.store_speaks = NO_ACTS;
    let args = [
        "note",
        &format!("{MONEY}@{version}"),
        "--paragraph",
        "0",
        "Name the code.",
    ]
    .map(str::to_owned);
    let (outcome, touched) = touches(&place, &args);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(
        outcome
            .stderr
            .contains("the store `boom_local` refused the commit, as its event `1`, `v1.Noted`,"),
        "{outcome:?}"
    );
    assert_eq!(touched, 0, "a note touched a key");
    assert_eq!(place.log(), log);
}

/// A `boom host` of the folder `folder` whose stores offer the events of
/// `speaks`, on a thread of the test, until a command ends it.
fn serving(folder: &Path, speaks: boom::store::Speaks) -> std::thread::JoinHandle<()> {
    let at = folder.to_path_buf();
    let thread = std::thread::spawn(move || {
        let lock = host::lock(&at).unwrap();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let tasks = tokio_util::task::TaskTracker::new();
            let stop = tokio_util::sync::CancellationToken::new();
            let listener = host::bind(&at).unwrap();
            let mut host = Host::new(&at, None, &tasks, &stop);
            host.set_speaks(speaks);
            let run = support::run_in(&at);
            host::serve(host, run, listener, host::IDLE, stop.clone())
                .await
                .unwrap();
            stop.cancel();
            tasks.close();
            tasks.wait().await;
        });
        std::fs::remove_file(host::socket(&at)).unwrap();
        // An unlock, as `boom host` ends with: a closed file alone keeps
        // the lock while a program that another test starts holds a copy.
        lock.unlock().unwrap();
    });
    host::answers(folder).unwrap();
    thread
}

/// The order of 27 December: the command's boom speaks the event and the
/// store that `boom host` leads does not. The command asks `boom host`
/// before the touch, and each act is refused with none. Where `boom host`
/// takes the event, the act is written with one.
#[test]
fn an_act_asks_boom_host_before_the_touch() {
    let place = Place::new();
    let acts = acts(&place);
    let older = serving(&place.store, NO_ACTS);
    each_refused_untouched(&place, &acts);
    support::end_host(&place.store);
    older.join().unwrap();
    let host = serving(&place.store, boom::store::Speaks::default());
    for (args, _) in &acts {
        let (outcome, touched) = touches(&place, args);
        assert_eq!(outcome.code, 0, "{args:?}: {outcome:?}");
        assert_eq!(touched, 1, "{args:?}");
    }
    support::end_host(&place.store);
    host.join().unwrap();
}

/// A `boom host` of a boom before the look refuses the ask as one that it
/// does not know, and the command goes on as it did before.
#[test]
fn a_boom_host_that_knows_no_look() {
    use std::io::{BufRead, BufReader, Write};
    let place = Place::new();
    place.made();
    let socket = host::socket(&place.store);
    let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    let older = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut writer = stream.try_clone().unwrap();
        for line in BufReader::new(stream).lines() {
            let Ok(line) = line else { return };
            let ask: serde_json::Value = serde_json::from_str(&line).unwrap();
            let answer = if ask["ask"] == "hello" {
                host::Identity::own().hello(serde_json::json!({"answer": "hello"}))
            } else {
                serde_json::json!({
                    "answer": "refused",
                    "reason": "boom host answers hello, read, commit and end",
                })
            };
            if writer.write_all(format!("{answer}\n").as_bytes()).is_err() {
                return;
            }
        }
    });
    let mut client = host::Client::connect(&socket, &host::Identity::own()).unwrap();
    let events = [("v2.KeyAdded".to_owned(), serde_json::json!({}))];
    assert_eq!(client.look("local", &events).unwrap(), Looked::Unasked);
    drop(client);
    older.join().unwrap();
}

/// An act that the rules refuse as the store stands touches no key: an add
/// of a key by a person who is no owner, and an accept of a version that a
/// person rejected.
#[test]
fn an_act_that_the_rules_refuse_touches_no_key() {
    let place = Place::new();
    let ada = place.made();
    let bo = place.registered(&ada, "bo", 2);
    let passkey = place.passkey("bo-passkey", 4);
    let version = place.proposed(MONEY, "Every amount names its currency.");
    let target = format!("{MONEY}@{version}");
    place.json(&["reject", &target, "--reason", "Not yet.", "--key", &ada]);
    let log = place.log();
    let public = format!("{passkey}.pub");
    for args in [
        ["key", "add", "bo", &public, "--key", &bo].as_slice(),
        ["accept", &target, "--key", &ada].as_slice(),
    ] {
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        let (outcome, touched) = touches(&place, &args);
        assert_eq!(outcome.code, 2, "{args:?}: {outcome:?}");
        assert_eq!(touched, 0, "{args:?} touched a key");
    }
    assert_eq!(place.log(), log);
}

/// `boom init` of a store that does not take its first entry touches no key
/// and makes no store.
#[test]
fn a_first_owner_that_the_store_does_not_take() {
    let mut place = Place::new();
    place.env.store_speaks = NO_ACTS;
    let ada = place.key("ada", 1);
    let args = ["init", "--person", "ada", "--key", &ada].map(str::to_owned);
    let (outcome, touched) = touches(&place, &args);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert!(outcome.stderr.contains("`v1.Registered`"), "{outcome:?}");
    assert!(outcome.stderr.contains(TO_DO), "{outcome:?}");
    assert_eq!(touched, 0);
    assert!(!place.store_folder().exists());
}

/// The page of the place for chuck, whose acts `keys` sign.
fn page(place: &Place, keys: &Arc<support::SoftKeys>) -> Served {
    let options = boom::page::Options {
        target: None,
        view: None,
        correlation: None,
        port: PORT,
        open: false,
        idle: 60,
        touch_for: boom::sign::TOUCH_FOR,
    };
    served_with(place, &place.location(), options, keys.clone())
}

/// An accept and a note from the page, on a store that does not take their
/// events, are each refused with no touch, saying the event, the accept with
/// what to do and the note at its paragraph with its form and the person's
/// words again; on a store that takes them, the accept is written with one
/// touch and the note with none.
#[test]
fn an_act_of_the_page_touches_the_key_only_where_the_store_takes_its_event() {
    let mut place = Place::new();
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    let version = place.proposed(MONEY, "Every amount names its currency.");
    let log = place.log();
    let sends = [
        (
            "waiting/act".to_owned(),
            format!("batch=ruling-{MONEY}&act=accept&reason=&back=%2Fwaiting"),
            "v1.Accepted",
        ),
        (
            format!("claims/{MONEY}@{version}/note"),
            "paragraph=0&words=Name+the+code.".to_owned(),
            "v1.Noted",
        ),
    ];
    let send = |page: &Served, path: &str, body: &str| {
        page.answer(
            "POST",
            &format!("/{}/{path}", page.token),
            &[
                ("Host", &page.host()),
                ("Origin", &format!("http://{}", page.host())),
            ],
            body,
        )
    };

    place.env.store_speaks = NO_ACTS;
    let keys = Arc::new(place.keys.clone());
    let before = keys.signatures();
    let refusing = page(&place, &keys);
    for (path, body, event) in &sends {
        let response = send(&refusing, path, body);
        let said = if let Some(claim) = path.strip_suffix("/note") {
            assert_eq!(response.status, 303, "{}", response.body);
            let html = refusing.at(claim).body;
            assert!(html.contains(">Name the code.</textarea>"), "{html}");
            html
        } else {
            assert_eq!(response.status, 400, "{}", response.body);
            assert!(response.body.contains(TO_DO), "{}", response.body);
            response.body
        };
        assert!(said.contains(event), "{said}");
    }
    assert_eq!(keys.signatures(), before, "the page touched the key");
    drop(refusing);
    assert_eq!(place.log(), log);

    place.env.store_speaks = boom::store::Speaks::default();
    let taking = page(&place, &keys);
    for (path, body, _) in &sends {
        let response = send(&taking, path, body);
        assert_eq!(response.status, 303, "{}", response.body);
        // The accept's touch, and none for the note after it.
        assert_eq!(keys.signatures(), before + 1);
    }
    drop(taking);
    assert_eq!(place.log().len(), log.len() + 2);
}
