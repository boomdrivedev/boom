//! A person answers the versions of an elaboration that wait together or
//! one at a time: an act on one version, on some and on all of a batch, by
//! the judge, by the function that the WebAssembly module exports and by
//! the commands
//! (the-book-and-the-drawer-take-notes-and-send-them).

use super::correlations::{
    accept_of, act_sent, acts, last, named_by, refused, section, split, telling, under, values,
    waited, waiting, written, CENTS, CENTS_WORDS, MONEY, MONEY_WORDS, REFUND, REFUND_WORDS, RUN_A,
    RUN_B, STORY,
};
use super::page::served;
use super::support::{self, Place};

use boom_judge::act::{Asked, Ending, Head};
use serde_json::{json, Value};

/// Five versions of the elaboration [`RUN_A`] that wait as one batch.
struct Five {
    place: Place,
    ada: String,
    money: String,
    /// Rests on `money`, its source.
    cents: String,
    refund: String,
    names: String,
    /// A narrative that includes `refund` and `names`.
    story: String,
}

fn five() -> Five {
    let place = Place::new();
    let ada = place.made();
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let cents = under(&place, RUN_A, CENTS, CENTS_WORDS, &["--source", &money]);
    let refund = under(&place, RUN_A, REFUND, REFUND_WORDS, &[]);
    let names = under(&place, RUN_A, "names-are-short", "A name is short.", &[]);
    let story = telling(&place, RUN_A, STORY, &[&refund, &names], &[]);
    Five {
        place,
        ada,
        money,
        cents,
        refund,
        names,
        story,
    }
}

impl Five {
    /// The versions that the one batch of the elaboration takes.
    fn left(&self) -> Vec<String> {
        let mut batches = waiting(&self.place);
        assert_eq!(batches.len(), 1, "{batches:?}");
        batches.remove(0).2
    }

    /// The versions of the act that the judge writes for `ending` on each of
    /// `targets` alone, or its refusal.
    fn alone(&self, ending: Ending, targets: &[&str]) -> Result<Vec<String>, String> {
        written(&self.place, &self.asked(ending, targets))
    }

    fn asked(&self, ending: Ending, targets: &[&str]) -> Asked {
        let heads = targets
            .iter()
            .map(|target| {
                let (claim, version) = split(target);
                Head::alone(claim, version)
            })
            .collect();
        let reason = match ending {
            Ending::Accept => String::new(),
            Ending::SendBack | Ending::Drop => "Not now.".to_owned(),
        };
        Asked {
            ending,
            reason,
            ..accept_of(heads, self.place.log().len() as u64)
        }
    }

    /// What the module's `act` gives for `act` with `named`: the versions of
    /// its signed part, or its refusal.
    fn by_the_module(&self, act: &str, named: &Value) -> Result<Vec<String>, String> {
        let given = self.given_by_the_module(act, named)?;
        let signed = given["signed"].as_str().unwrap();
        let versions = named_by(&serde_json::from_str(signed).unwrap());
        assert_eq!(targets(&given["takes"]), versions, "{given}");
        Ok(versions)
    }

    /// The whole answer of the module's `act` for `act` with `named`.
    fn given_by_the_module(&self, act: &str, named: &Value) -> Result<Value, String> {
        let mut asked = json!({
            "act": act,
            "person": "ada",
            "at": 1_763_424_000,
            "fixed": self.place.log().len(),
        });
        let fields = asked.as_object_mut().unwrap();
        fields.extend(named.as_object().unwrap().clone());
        if act != "accept" {
            fields.insert("reason".to_owned(), json!("Not now."));
        }
        let answer = self
            .place
            .opened()
            .read(|db| boom_judge::host::act(&asked.to_string(), db).map_err(boom::Failure::from));
        match answer {
            Ok(given) => Ok(serde_json::from_str(&given).unwrap()),
            Err(boom::Failure::Refused(why) | boom::Failure::NotRun(why)) => Err(why),
        }
    }
}

/// `target` alone, as the module's `act` takes it.
fn one(target: &str) -> Value {
    let (claim, version) = split(target);
    json!({ "claim": claim, "version": version, "alone": true })
}

fn list(targets: &[&String]) -> Vec<String> {
    targets.iter().map(|target| (*target).clone()).collect()
}

/// The `<claim>@<version>` of each of `list`.
fn targets(list: &Value) -> Vec<String> {
    let of = |one: &Value| {
        format!(
            "{}@{}",
            one["claim"].as_str().unwrap(),
            one["version"].as_str().unwrap()
        )
    };
    list.as_array().unwrap().iter().map(of).collect()
}

/// Each of `list` as its target and its `why`.
fn whys(list: &Value) -> Vec<(String, Option<String>)> {
    let why = |one: &Value| one["why"].as_str().map(str::to_owned);
    targets(list)
        .into_iter()
        .zip(list.as_array().unwrap().iter().map(why))
        .collect()
}

// The judge's act on one version, on some and on all

#[test]
fn judge_takes_one_some_or_all() {
    let five = five();
    let (money, cents, refund) = (&five.money, &five.cents, &five.refund);
    for ending in [Ending::Accept, Ending::SendBack, Ending::Drop] {
        assert_eq!(five.alone(ending, &[money]), Ok(list(&[money])));
        assert_eq!(
            five.alone(ending, &[money, cents]),
            Ok(list(&[money, cents]))
        );
    }
    // The batch's head is one of the five, and names the whole batch as
    // before, as its id does.
    let (claim, version) = split(&five.story);
    let fixed = five.place.log().len() as u64;
    let whole = written(
        &five.place,
        &accept_of(vec![Head::of(claim, version)], fixed),
    )
    .unwrap();
    assert_eq!(whole.len(), 5);
    let by_id = accept_of(vec![Head::Correlation(RUN_A.to_owned())], fixed);
    assert_eq!(written(&five.place, &by_id), Ok(whole));
    assert_eq!(
        five.alone(Ending::Accept, &[refund, &five.names]),
        Ok(list(&[refund, &five.names]))
    );
}

#[test]
fn judge_takes_a_narrative_with_its_rules_that_wait() {
    let five = five();
    let (refund, names, story) = (&five.refund, &five.names, &five.story);
    assert_eq!(
        five.alone(Ending::Accept, &[story]),
        Ok(list(&[story, refund, names]))
    );
    // A send back or a drop of the narrative is of it alone.
    for ending in [Ending::SendBack, Ending::Drop] {
        assert_eq!(five.alone(ending, &[story]), Ok(list(&[story])));
    }
    five.place.json(&["accept", refund, "--key", &five.ada]);
    assert_eq!(
        five.alone(Ending::Accept, &[story]),
        Ok(list(&[story, names]))
    );
}

#[test]
fn judge_sends_a_narrative_back_with_its_rule() {
    let five = five();
    assert_eq!(
        five.alone(Ending::SendBack, &[&five.refund]),
        Ok(list(&[&five.refund, &five.story]))
    );
    assert_eq!(
        five.alone(Ending::Drop, &[&five.refund]),
        Ok(list(&[&five.refund]))
    );
}

#[test]
fn judge_names_what_a_version_rests_on() {
    let five = five();
    let (money, cents) = (&five.money, &five.cents);
    assert_eq!(
        five.alone(Ending::Accept, &[cents]),
        Err(format!(
            "Boom refuses this accept: {cents} rests on {money}, which still waits: accept {money} with it"
        ))
    );
    // Of several, the refusal starts with the one that lacks it.
    let why = five
        .alone(Ending::Accept, &[&five.refund, cents])
        .unwrap_err();
    assert!(why.starts_with(&format!("the batch of {cents}: ")), "{why}");
    five.place.json(&["accept", money, "--key", &five.ada]);
    assert_eq!(five.alone(Ending::Accept, &[cents]), Ok(list(&[cents])));
}

/// A chain of versions, one of them a cause, is named whole, so the accept
/// that takes each version named is not refused again.
#[test]
fn judge_names_a_chain_in_one_refusal() {
    let five = five();
    let (money, cents) = (&five.money, &five.cents);
    let tens = under(
        &five.place,
        RUN_A,
        "carts-hold-ten",
        "A cart holds ten.",
        &["--cause", cents],
    );
    let why = five.alone(Ending::Accept, &[&tens]).unwrap_err();
    assert!(
        why.ends_with(&format!("accept {cents} and {money} with it")),
        "{why}"
    );
    assert_eq!(
        five.alone(Ending::Accept, &[&tens, cents, money]),
        Ok(list(&[&tens, cents, money]))
    );
}

#[test]
fn judge_refuses_a_version_that_waits_no_more_or_is_named_twice() {
    let five = five();
    let money = &five.money;
    let why = five.alone(Ending::Drop, &[money, money]).unwrap_err();
    assert!(why.contains("named twice"), "{why}");
    five.place.json(&["accept", money, "--key", &five.ada]);
    assert_eq!(
        five.alone(Ending::Drop, &[money]),
        Err(format!(
            "the batch of {money} waits no more: it is accepted"
        ))
    );
}

/// After a rule is dropped its narrative waits, and Boom refuses its accept.
#[test]
fn judge_leaves_a_narrative_waiting_after_a_drop_of_its_rule() {
    let five = five();
    five.place
        .json(&["reject", &five.names, "--drop", "--key", &five.ada]);
    assert_eq!(five.left().len(), 4);
    let why = five.alone(Ending::Accept, &[&five.story]).unwrap_err();
    assert!(
        why.contains(&format!("{} is rejected", five.names)),
        "{why}"
    );
    assert_eq!(
        five.alone(Ending::SendBack, &[&five.story]),
        Ok(list(&[&five.story]))
    );
}

// The module's act on one version, on some and on all

#[test]
fn module_takes_one_some_or_all() {
    let five = five();
    let (money, cents, refund, story) = (&five.money, &five.cents, &five.refund, &five.story);
    for act in ["accept", "send_back", "drop"] {
        assert_eq!(five.by_the_module(act, &one(money)), Ok(list(&[money])));
        let some = json!({ "batches": [one(money), one(cents)] });
        assert_eq!(five.by_the_module(act, &some), Ok(list(&[money, cents])));
        let whole = five
            .by_the_module(act, &json!({ "correlation": RUN_A }))
            .unwrap();
        assert_eq!(whole.len(), 5);
        let (claim, version) = split(story);
        for alone in [json!({}), json!({ "alone": false })] {
            let mut head = json!({ "claim": claim, "version": version });
            head.as_object_mut()
                .unwrap()
                .extend(alone.as_object().unwrap().clone());
            assert_eq!(five.by_the_module(act, &head), Ok(whole.clone()));
        }
    }
    assert_eq!(
        five.by_the_module("accept", &one(story)),
        Ok(list(&[story, refund, &five.names]))
    );
    assert_eq!(
        five.by_the_module("send_back", &one(refund)),
        Ok(list(&[refund, story]))
    );
    let why = five.by_the_module("accept", &one(cents)).unwrap_err();
    assert!(why.contains(&format!("accept {money} with it")), "{why}");
}

#[test]
fn module_refuses_alone_beside_a_shape_or_an_id() {
    let five = five();
    let mut shaped = one(&five.story);
    shaped["shape"] = json!("elaboration");
    for named in [
        json!({ "batches": [shaped] }),
        json!({ "batches": [{ "correlation": RUN_A, "alone": true }] }),
        json!({ "correlation": RUN_A, "alone": true }),
    ] {
        let why = five.by_the_module("accept", &named).unwrap_err();
        assert!(why.contains("a version alone is named by"), "{why}");
    }
}

// The commands on one version, on some and on all

/// Four of the five accepted and one sent back: the four count at once, the
/// batch counts down, and the round ends as sent back once none waits, with
/// the one note alone.
#[test]
fn round_of_four_accepted_and_one_sent_back() {
    let five = five();
    let (place, ada) = (&five.place, &five.ada);
    let (money, cents, refund, names, story) = (
        &five.money,
        &five.cents,
        &five.refund,
        &five.names,
        &five.story,
    );
    let note = place.noted(cents, 0, "Say whose cents.")["note"].clone();
    place.json(&["accept", money, "--key", ada]);
    assert_eq!(five.left(), list(&[cents, refund, names, story]));
    let (code, _) = waited(place, &["--correlation", RUN_A]);
    assert_eq!(code, 5, "the round goes on while one waits");
    place.json(&["accept", story, "--key", ada]);
    assert_eq!(named_by(&last(place)), list(&[story, refund, names]));
    assert_eq!(five.left(), list(&[cents]));
    for accepted in [money, refund, names, story] {
        assert_eq!(place.show(accepted)["status"], "accepted");
    }
    let answer = place.json(&["reject", cents, "--send-back", "--key", ada]);
    assert_eq!(answer["notes"].as_array().unwrap().len(), 1, "{answer}");
    assert!(waiting(place).is_empty());

    let (code, answer) = waited(place, &["--correlation", RUN_A]);
    assert_eq!(code, 3, "{answer}");
    let ended = answer["acts"].as_array().unwrap();
    let words: Vec<&Value> = ended.iter().map(|act| &act["act"]).collect();
    assert_eq!(words, ["accepted", "accepted", "sent_back"]);
    let notes: Vec<&Value> = ended
        .iter()
        .flat_map(|act| act["notes"].as_array().unwrap())
        .map(|given| &given["note"])
        .collect();
    assert_eq!(notes, [&note]);
    assert_eq!(acts(place, RUN_A)["waits"], json!([]));
}

#[test]
fn accept_command_names_what_a_version_rests_on() {
    let five = five();
    let (place, ada) = (&five.place, &five.ada);
    let (money, cents) = (&five.money, &five.cents);
    let signatures = place.keys.signatures();
    place.refused(
        &["accept", cents, "--key", ada],
        &format!("{cents} rests on {money}, which still waits: accept {money} with it"),
    );
    assert_eq!(place.keys.signatures(), signatures);
    place.json(&["accept", cents, money, "--key", ada]);
    assert_eq!(named_by(&last(place)), list(&[cents, money]));
    assert_eq!(five.left(), list(&[&five.refund, &five.names, &five.story]));
}

/// A whole batch is accepted as before, whatever it rests on elsewhere.
#[test]
fn accept_command_takes_a_whole_batch_as_before() {
    let five = five();
    let (place, ada) = (&five.place, &five.ada);
    let tens = under(
        place,
        RUN_B,
        "carts-hold-ten",
        "A cart holds ten.",
        &["--source", &five.money],
    );
    let carts = under(place, RUN_B, "carts-expire", "A cart expires.", &[]);
    let ruling = place.json(&[
        "propose",
        "invariant",
        "prices-are-final",
        "A price is final.",
        "--source",
        &five.money,
        "--provenance",
        "run-1",
    ]);
    let ruling = format!("prices-are-final@{}", ruling["version"].as_str().unwrap());
    place.json(&["accept", &ruling, "--key", ada]);
    refused(&place.run(&["accept", &tens, "--key", ada]), &[&five.money]);
    place.json(&["accept", &tens, &carts, "--key", ada]);
    place.json(&["accept", "--correlation", RUN_A, "--key", ada]);
    assert_eq!(named_by(&last(place)).len(), 5);
}

#[test]
fn send_back_command_takes_the_narrative_of_its_rule() {
    let five = five();
    let (place, ada) = (&five.place, &five.ada);
    let (refund, story) = (&five.refund, &five.story);
    place.noted(refund, 0, "Say whose payment.");
    let signatures = place.keys.signatures();
    let answer = place.json(&["reject", refund, "--send-back", "--key", ada]);
    assert_eq!(place.keys.signatures(), signatures + 1);
    assert_eq!(named_by(&last(place)), list(&[refund, story]));
    assert_eq!(answer["rejected"].as_array().unwrap().len(), 2, "{answer}");
    let told = place.keys.told();
    assert!(
        told.contains(&format!(
            "narrative {story}, which includes a version sent back"
        )),
        "{told}"
    );
    assert_eq!(five.left(), list(&[&five.money, &five.cents, &five.names]));
}

#[test]
fn drop_command_takes_the_version_alone() {
    let five = five();
    let (place, ada) = (&five.place, &five.ada);
    place.json(&["reject", &five.refund, "--drop", "--key", ada]);
    assert_eq!(named_by(&last(place)), list(&[&five.refund]));
    assert_eq!(
        five.left(),
        list(&[&five.money, &five.cents, &five.names, &five.story])
    );
}

/// The rows of the batches are the judge's after each act on a part.
#[test]
fn rows_count_the_batch_down() {
    let five = five();
    let (place, ada) = (&five.place, &five.ada);
    place.json(&["accept", &five.money, "--key", ada]);
    place.json(&["reject", &five.names, "--drop", "--key", ada]);
    let fold = super::fold::Fold::new();
    for event in &super::fold::log(place) {
        fold.fold(std::slice::from_ref(event));
        support::held_to_the_judges_batches(&fold.tables, &format!("entry {}", event.number));
    }
    let (rows, _) = support::batches_by_sql(&fold.tables);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0]["versions"].as_array().unwrap().len(), 3);
}

// What an act says that it takes, and what goes on waiting

#[test]
fn module_says_why_each_version_goes() {
    let five = five();
    let (refund, names, story) = (&five.refund, &five.names, &five.story);
    let given = five.given_by_the_module("accept", &one(story)).unwrap();
    let includes = Some(format!("{story} includes it"));
    assert_eq!(
        whys(&given["takes"]),
        [
            (story.clone(), None),
            (refund.clone(), includes.clone()),
            (names.clone(), includes),
        ]
    );
    let given = five.given_by_the_module("send_back", &one(refund)).unwrap();
    assert_eq!(
        whys(&given["takes"]),
        [
            (refund.clone(), None),
            (
                story.clone(),
                Some(format!("it includes {refund}, which is sent back"))
            ),
        ]
    );
    assert_eq!(given["remains"], json!([]));
    let given = five.given_by_the_module("drop", &one(refund)).unwrap();
    assert_eq!(
        whys(&given["remains"]),
        [(story.clone(), Some(format!("it includes {refund}")))]
    );
    // Each version of a batch named by its id is named by its person.
    let given = five
        .given_by_the_module("accept", &json!({ "correlation": RUN_A }))
        .unwrap();
    assert!(whys(&given["takes"]).iter().all(|(_, why)| why.is_none()));
}

/// Two waiting narratives share a rule: its send back takes both, and an
/// accept of both takes the rule one time.
#[test]
fn two_narratives_share_a_rule() {
    let five = five();
    let (refund, names, story) = (&five.refund, &five.names, &five.story);
    let shop = telling(&five.place, RUN_B, "the-shop", &[refund], &[]);
    assert_eq!(
        five.alone(Ending::SendBack, &[refund]),
        Ok(list(&[refund, story, &shop]))
    );
    assert_eq!(
        five.alone(Ending::Accept, &[story, &shop]),
        Ok(list(&[story, refund, names, &shop]))
    );
    five.place.json(&[
        "reject",
        refund,
        "--send-back",
        "--reason",
        "Say more.",
        "--key",
        &five.ada,
    ]);
    assert_eq!(named_by(&last(&five.place)), list(&[refund, story, &shop]));
}

/// A version given alone and by its batch, or beside another whole batch, is
/// named one time.
#[test]
fn judge_takes_a_version_alone_beside_a_whole_batch() {
    let five = five();
    let (money, cents) = (&five.money, &five.cents);
    let tens = under(
        &five.place,
        RUN_B,
        "carts-hold-ten",
        "A cart holds ten.",
        &[],
    );
    let carts = under(&five.place, RUN_B, "carts-expire", "A cart expires.", &[]);
    let whole = |id: &str| Head::Correlation(id.to_owned());
    for ending in [Ending::Accept, Ending::SendBack, Ending::Drop] {
        let mut asked = five.asked(ending, &[cents]);
        asked.batches.push(whole(RUN_A));
        assert_eq!(
            written(&five.place, &asked),
            Ok(list(&[
                cents,
                money,
                &five.refund,
                &five.names,
                &five.story
            ]))
        );
        let mut asked = five.asked(ending, &[money]);
        asked.batches.push(whole(RUN_B));
        assert_eq!(
            written(&five.place, &asked),
            Ok(list(&[money, &tens, &carts]))
        );
    }
}

/// A send back takes no narrative that its person had not read.
#[test]
fn judge_refuses_a_narrative_newer_than_its_reader() {
    let five = five();
    let read = five.asked(Ending::SendBack, &[&five.refund]);
    let shop = telling(&five.place, RUN_B, "the-shop", &[&five.refund], &[]);
    let why = written(&five.place, &read).unwrap_err();
    assert!(
        why.contains(&format!("{shop} was proposed after the last entry")),
        "{why}"
    );
}

/// The id of an elaboration names the one version of it that is left.
#[test]
fn an_id_names_the_one_version_left() {
    let five = five();
    let (place, ada) = (&five.place, &five.ada);
    let (money, story) = (&five.money, &five.story);
    let by_id = json!({ "correlation": RUN_A });
    place.json(&["accept", money, &five.cents, "--key", ada]);
    place.json(&["accept", &five.refund, &five.names, "--key", ada]);
    for act in ["accept", "send_back", "drop"] {
        assert_eq!(five.by_the_module(act, &by_id), Ok(list(&[story])));
    }
    place.json(&["accept", story, "--key", ada]);
    let why = five.by_the_module("accept", &by_id).unwrap_err();
    assert!(why.contains("no proposed version carries"), "{why}");
}

// The accept of all that still waits, after a rule was dropped

/// [`five`] with the rule `names-are-short` dropped, and why the narrative
/// that includes it waits.
fn one_dropped() -> (Five, String) {
    let five = five();
    five.place
        .json(&["reject", &five.names, "--drop", "--key", &five.ada]);
    let why = format!("{} is rejected", five.names);
    (five, why)
}

#[test]
fn whole_accept_after_a_drop_leaves_the_narrative() {
    let (five, why) = one_dropped();
    let (place, ada, story) = (&five.place, &five.ada, &five.story);
    let going = list(&[&five.money, &five.cents, &five.refund]);
    let by_id = json!({ "correlation": RUN_A });
    let given = five.given_by_the_module("accept", &by_id).unwrap();
    assert_eq!(targets(&given["takes"]), going);
    let left = [(story.clone(), Some(why.clone()))];
    assert_eq!(whys(&given["remains"]), left);
    // A send back and a drop of the whole take the narrative too.
    for act in ["send_back", "drop"] {
        let taken = five.by_the_module(act, &by_id).unwrap();
        assert!(taken.contains(story) && taken.len() == 4, "{taken:?}");
    }
    // Beside the narrative alone, Boom refuses it.
    let mut both = five.asked(Ending::Accept, &[story]);
    both.batches.push(Head::Correlation(RUN_A.to_owned()));
    assert!(written(place, &both).unwrap_err().contains(&why));

    let answer = place.json(&["accept", "--waiting"]);
    let batch = &answer["batches"][0];
    assert_eq!(batch["refused"], Value::Null);
    assert_eq!(
        batch["command"],
        "boom accept --correlation run-a --key <key>"
    );
    assert_eq!(whys(&batch["remains"]), left);

    let answer = place.json(&["accept", "--correlation", RUN_A, "--key", ada]);
    assert_eq!(named_by(&last(place)), going);
    assert_eq!(whys(&answer["remains"]), left);
    let told = place.keys.told();
    assert!(
        told.contains(&format!("narrative {story} goes on waiting: {why}")),
        "{told}"
    );
    // The narrative alone is left, and its accept is refused.
    assert_eq!(five.left(), list(&[story]));
    place.refused(&["accept", "--correlation", RUN_A, "--key", ada], &why);
}

/// A rule of another elaboration that only the narrative left waiting brought
/// into the batch goes on waiting with it, and one that a narrative of the
/// accept includes too goes.
#[test]
fn whole_accept_leaves_what_only_the_narrative_left_brought() {
    let place = Place::new();
    let ada = place.made();
    let money = under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let names = under(&place, RUN_A, "names-are-short", "A name is short.", &[]);
    let lone = under(&place, RUN_B, REFUND, REFUND_WORDS, &[]);
    let shared = under(&place, RUN_B, CENTS, CENTS_WORDS, &[]);
    let story = telling(&place, RUN_A, STORY, &[&names, &lone, &shared], &[]);
    let cart = telling(&place, RUN_A, "the-cart", &[&shared], &[]);
    place.json(&["reject", &names, "--drop", "--key", &ada]);
    let five = Five {
        place,
        ada,
        money,
        cents: shared,
        refund: lone,
        names,
        story,
    };
    let (place, lone, shared) = (&five.place, &five.refund, &five.cents);
    let left = [
        (
            five.story.clone(),
            Some(format!("{} is rejected", five.names)),
        ),
        (
            lone.clone(),
            Some(format!("{} includes it, and goes on waiting", five.story)),
        ),
    ];
    let mut going = list(&[&five.money, shared, &cart]);
    going.sort();
    let sorted = |mut versions: Vec<String>| {
        versions.sort();
        versions
    };
    let by_id = json!({ "correlation": RUN_A });
    let given = five.given_by_the_module("accept", &by_id).unwrap();
    assert_eq!(sorted(targets(&given["takes"])), going);
    assert_eq!(whys(&given["remains"]), left);
    // A send back and a drop of the whole take each version that waits in it.
    for act in ["send_back", "drop"] {
        let taken = five.by_the_module(act, &by_id).unwrap();
        assert!(taken.contains(lone) && taken.len() == 5, "{taken:?}");
    }
    // Beside its own elaboration, the rule goes and only the narrative waits.
    let mut both = five.asked(Ending::Accept, &[]);
    both.batches = [RUN_A, RUN_B]
        .map(|id| Head::Correlation(id.to_owned()))
        .to_vec();
    let act = place
        .opened()
        .read(|db| boom_judge::act::written(db, &both))
        .unwrap();
    assert!(act.takes.iter().any(|taken| taken.target() == *lone));
    let waits: Vec<String> = act.remains.iter().map(|left| left.named.target()).collect();
    assert_eq!(waits, list(&[&five.story]));
    // The rows say the same.
    let fold = super::fold::Fold::new();
    for event in &super::fold::log(place) {
        fold.fold(std::slice::from_ref(event));
        support::held_to_the_judges_batches(&fold.tables, &format!("entry {}", event.number));
    }

    let answer = place.json(&["accept", "--correlation", RUN_A, "--key", &five.ada]);
    assert_eq!(sorted(named_by(&last(place))), going);
    assert_eq!(whys(&answer["remains"]), left);
    let told = place.keys.told();
    assert!(
        told.contains(&format!("invariant {lone} goes on waiting: ")),
        "{told}"
    );
}

#[test]
fn accept_of_all_that_waits_after_a_drop_names_the_narrative() {
    let (five, why) = one_dropped();
    let (place, ada) = (&five.place, &five.ada);
    let answer = place.json(&["accept", "--waiting", "--key", ada]);
    assert_eq!(
        named_by(&last(place)),
        list(&[&five.money, &five.cents, &five.refund])
    );
    assert_eq!(whys(&answer["remains"]), [(five.story.clone(), Some(why))]);
}

#[test]
fn page_accepts_the_rest_after_a_drop() {
    let (five, why) = one_dropped();
    let (place, story) = (&five.place, &five.story);
    place.settings_key(&five.ada);
    let page = served(place, &[STORY]);
    let html = page.at("waiting").body;
    let batch = section(&html, "elaboration-run-a");
    assert_eq!(values(batch, "act"), ["accept", "send-back", "drop"]);
    assert_eq!(values(batch, "remains"), [story.as_str()]);
    assert!(batch.contains(&format!("waiting, as {why}")), "{batch}");
    let mut fields = vec![
        ("batch", "elaboration-run-a"),
        ("back", "/waiting"),
        ("act", "accept"),
        ("reason", ""),
    ];
    fields.extend(
        values(batch, "version")
            .into_iter()
            .map(|target| ("version", target)),
    );
    // A form that did not say that the narrative goes on waiting signs
    // nothing.
    let before = place.log();
    assert_eq!(act_sent(&page, &fields).status, 303);
    assert_eq!(place.log(), before);
    fields.push(("remains", story.as_str()));
    assert_eq!(act_sent(&page, &fields).status, 303);
    assert_eq!(
        named_by(&last(place)),
        list(&[&five.money, &five.cents, &five.refund])
    );
}

/// A drop says before the key signs that the narrative goes on waiting.
#[test]
fn drop_command_names_the_narrative_that_waits() {
    let (five, _) = one_dropped();
    let told = five.place.keys.told();
    assert!(
        told.contains(&format!(
            "narrative {} goes on waiting: it includes {}",
            five.story, five.names
        )),
        "{told}"
    );
}

// A source that Boom refuses too, or that is closed

/// A source that is the person's own proposal, or on an old base, is not
/// offered: the refusal says why and what the accept waits for.
#[test]
fn accept_names_a_source_that_boom_refuses_too() {
    let place = Place::new();
    let ada = place.made();
    let own = place.json_under(
        RUN_A,
        &["propose", "invariant", MONEY, MONEY_WORDS, "--key", &ada],
    );
    let own = format!("{MONEY}@{}", own["version"].as_str().unwrap());
    let cents = under(&place, RUN_A, CENTS, CENTS_WORDS, &["--source", &own]);
    let refund = under(&place, RUN_A, REFUND, REFUND_WORDS, &[]);
    place.accepted(REFUND, split(&refund).1, &ada);
    let amending = |words: &str| {
        let amends = split(&refund).1;
        under(&place, RUN_A, REFUND, words, &["--amends", amends])
    };
    let old = amending("A refund is at most the payment.");
    let new = amending("A refund is never more than the payment.");
    place.accepted(REFUND, split(&new).1, &ada);
    let tens = under(
        &place,
        RUN_A,
        "carts-hold-ten",
        "A cart holds ten.",
        &["--source", &old],
    );
    let signatures = place.keys.signatures();
    for (rester, source, why) in [
        (&cents, &own, "no one accepts their own proposal"),
        (&tens, &old, "propose its words again"),
    ] {
        let (claim, version) = split(rester);
        let fixed = place.log().len() as u64;
        let asked = accept_of(vec![Head::alone(claim, version)], fixed);
        let judged = written(&place, &asked).unwrap_err();
        let said = place
            .refused(&["accept", rester, "--key", &ada], why)
            .stderr;
        for words in [&judged, &said] {
            assert!(words.contains(why), "{words}");
            assert!(
                words.contains(&format!("Boom refuses to accept {source} with it")),
                "{words}"
            );
            assert!(
                words.contains(&format!(
                    "goes through once {source} is accepted, sent back or dropped"
                )),
                "{words}"
            );
        }
    }
    assert_eq!(place.keys.signatures(), signatures);
    // Once the old draft is dropped, the accept goes through.
    place.json(&["reject", &old, "--drop", "--key", &ada]);
    place.json(&["accept", &tens, "--key", &ada]);
    assert_eq!(named_by(&last(&place)), [tens]);
}

/// A source that was sent back while a newer version waits, and a draft that
/// a newer one replaced, are said before the key signs.
#[test]
fn accept_says_that_its_source_is_closed() {
    for (sent_back, status) in [(true, "rejected"), (false, "superseded")] {
        let five = five();
        let (place, ada) = (&five.place, &five.ada);
        let (money, cents) = (&five.money, &five.cents);
        if sent_back {
            place.json(&[
                "reject",
                money,
                "--send-back",
                "--reason",
                "Say which.",
                "--key",
                ada,
            ]);
        }
        let newer = under(
            place,
            RUN_A,
            MONEY,
            "Each amount names one currency.",
            &["--amends", split(money).1],
        );
        let words = format!("{cents} rests on {money}, which is {status}; {newer} waits");
        let given = five.given_by_the_module("accept", &one(cents)).unwrap();
        let said = &given["rests_on_closed"][0];
        assert_eq!(said["words"], words.as_str());
        assert_eq!(said["on"]["status"], status);
        assert_eq!(said["now"]["version"], split(&newer).1);
        place.json(&["accept", cents, "--key", ada]);
        let told = place.keys.told();
        assert!(told.contains(&words), "{told}");
    }
}

/// An accepted source that a later accepted version took the place of is
/// said of no accept.
#[test]
fn accept_says_nothing_of_a_source_that_was_accepted() {
    let five = five();
    let (place, ada, money) = (&five.place, &five.ada, &five.money);
    place.json(&["accept", money, "--key", ada]);
    let newer = under(
        place,
        RUN_A,
        MONEY,
        "Each amount names one currency.",
        &["--amends", split(money).1],
    );
    place.json(&["accept", &newer, "--key", ada]);
    let given = five
        .given_by_the_module("accept", &one(&five.cents))
        .unwrap();
    assert_eq!(given["rests_on_closed"], json!([]));
}

// The send back of a rule of a narrative's own batch

/// The command and the module take the same versions, and the command names
/// the narrative before the key signs.
#[test]
fn send_back_of_a_rule_of_a_narrative_batch() {
    let place = Place::new();
    let ada = place.made();
    let refund = format!("{REFUND}@{}", place.proposed(REFUND, REFUND_WORDS));
    let story = telling(&place, RUN_A, STORY, &[&refund], &[]);
    let (claim, version) = split(&refund);
    let asked = Asked {
        ending: Ending::SendBack,
        reason: "Say more.".to_owned(),
        ..accept_of(vec![Head::alone(claim, version)], place.log().len() as u64)
    };
    let both = vec![refund.clone(), story.clone()];
    assert_eq!(written(&place, &asked), Ok(both.clone()));
    place.json(&[
        "reject",
        &refund,
        "--send-back",
        "--reason",
        "Say more.",
        "--key",
        &ada,
    ]);
    assert_eq!(named_by(&last(&place)), both);
    let told = place.keys.told();
    assert!(
        told.contains(&format!("narrative {story}, which includes")),
        "{told}"
    );
}

/// Two versions of [`RUN_A`] that wait as one batch, and the narrative of
/// [`RUN_B`] that includes the first, with ada's note on it: ada's key, the
/// two versions, the narrative and the note.
fn two_and_their_narrative(place: &Place) -> (String, [String; 2], String, String) {
    let ada = place.made();
    let money = under(place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let story = telling(place, RUN_B, STORY, &[&money], &[]);
    let refund = under(place, RUN_A, REFUND, REFUND_WORDS, &[]);
    let note = place.noted(&story, 2, "Say whose money.")["note"]
        .as_str()
        .unwrap()
        .to_owned();
    (ada, [money, refund], story, note)
}

/// The send back of a whole batch by the module and by the command sign the
/// same bytes: each version of the batch, then the narrative of another batch
/// that includes one, with its open note, which the module gives beside it.
#[test]
fn send_back_of_a_whole_batch_is_the_commands() {
    let place = Place::new();
    let (ada, [money, refund], story, note) = two_and_their_narrative(&place);
    let asked = |act: &str, named: Value| {
        let mut asked = json!({
            "act": act,
            "person": "ada",
            "at": place.env.clock.now(),
            "fixed": place.log().len(),
            "reason": "Not now.",
        });
        let fields = asked.as_object_mut().unwrap();
        fields.extend(named.as_object().unwrap().clone());
        let given = place
            .opened()
            .read(|db| boom_judge::host::act(&asked.to_string(), db).map_err(boom::Failure::from))
            .unwrap();
        serde_json::from_str::<Value>(&given).unwrap()
    };
    let by_id = json!({ "correlation": RUN_A });
    let dropped = asked("drop", by_id.clone());
    assert_eq!(targets(&dropped["takes"]), list(&[&money, &refund]));
    assert_eq!(targets(&dropped["remains"]), list(&[&story]));
    let given = asked("send_back", by_id.clone());
    assert_eq!(
        whys(&given["takes"]),
        [
            (money.clone(), None),
            (refund.clone(), None),
            (
                story.clone(),
                Some(format!("it includes {money}, which is sent back"))
            ),
        ]
    );
    let notes: Vec<Vec<&str>> = given["takes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|taken| {
            let notes = taken["notes"].as_array().unwrap().iter();
            notes.map(|note| note["note"].as_str().unwrap()).collect()
        })
        .collect();
    assert_eq!(notes, [vec![], vec![], vec![note.as_str()]]);
    assert_eq!(given["takes"][2]["notes"][0]["words"], "Say whose money.");
    assert_eq!(given["remains"], json!([]));
    let listed = asked("send_back", json!({ "batches": [by_id] }));
    assert_eq!(listed, given);

    place.json(&[
        "reject",
        &money,
        &refund,
        "--send-back",
        "--reason",
        "Not now.",
        "--key",
        &ada,
    ]);
    let last = place.log().pop().unwrap();
    assert_eq!(last["counted"], true, "{last}");
    assert_eq!(last["signed"], given["signed"]);
}

/// Of several batches, a narrative that a send back adds and that its person
/// had not read is refused by the batch that brings it.
#[test]
fn send_back_of_batches_with_a_narrative_newer_than_its_reader() {
    let place = Place::new();
    place.made();
    let cents = format!("{CENTS}@{}", place.proposed(CENTS, CENTS_WORDS));
    under(&place, RUN_A, MONEY, MONEY_WORDS, &[]);
    let refund = under(&place, RUN_A, REFUND, REFUND_WORDS, &[]);
    let (claim, version) = split(&cents);
    let asked = Asked {
        ending: Ending::SendBack,
        reason: "Not now.".to_owned(),
        ..accept_of(
            vec![
                Head::of(claim, version),
                Head::Correlation(RUN_A.to_owned()),
            ],
            place.log().len() as u64,
        )
    };
    let story = telling(&place, RUN_B, STORY, &[&refund], &[]);
    let why = written(&place, &asked).unwrap_err();
    assert!(why.starts_with("the batch of run-a: "), "{why}");
    assert!(
        why.contains(&format!("{story} was proposed after the last entry")),
        "{why}"
    );
}

/// The form of a batch gives the narrative of another batch that its send
/// back takes, with its note, and no key signs one that the form did not give.
#[test]
fn page_sends_back_the_narrative_that_its_form_gave() {
    let place = Place::new();
    let (ada, [money, refund], story, note) = two_and_their_narrative(&place);
    place.settings_key(&ada);
    let page = served(&place, &["--correlation", RUN_A]);
    let html = page.at("waiting").body;
    let batch = section(&html, "elaboration-run-a");
    assert_eq!(values(batch, "version"), [&money, &refund]);
    assert_eq!(values(batch, "goes-back"), [&story]);
    assert_eq!(values(batch, "note"), [&note]);
    assert!(batch.contains("Send back, 1 open note<"), "{batch}");
    assert!(
        batch.contains("A send back takes the narrative "),
        "{batch}"
    );
    let mut fields = vec![
        ("batch", "elaboration-run-a"),
        ("back", "/waiting"),
        ("act", "send-back"),
        ("reason", "Not now."),
        ("version", &money),
        ("version", &refund),
        ("note", &note),
    ];
    let (signatures, before) = (place.keys.signatures(), place.log());
    assert_eq!(act_sent(&page, &fields).status, 303);
    assert_eq!(place.keys.signatures(), signatures);
    assert_eq!(place.log(), before);
    let html = page.at("waiting").body;
    assert!(html.contains("The batch's versions changed."), "{html}");
    fields.push(("goes-back", &story));
    assert_eq!(act_sent(&page, &fields).status, 303);
    assert_eq!(place.keys.signatures(), signatures + 1);
    let signed = last(&place);
    assert_eq!(named_by(&signed), list(&[&money, &refund, &story]));
    assert_eq!(signed["notes"], json!([note]));
}

/// The same for a batch of another shape: its page signs no send back that
/// takes a narrative proposed after it was drawn.
#[test]
fn page_of_a_revision_whose_narrative_came_later() {
    let place = Place::new();
    let ada = place.made();
    place.settings_key(&ada);
    let cause = format!("{CENTS}@{}", place.proposed(CENTS, CENTS_WORDS));
    let args = ["propose", "invariant", MONEY, MONEY_WORDS];
    let args = [&args[..], &["--cause", &cause, "--provenance", "run-1"]].concat();
    let money = format!("{MONEY}@{}", place.json(&args)["version"].as_str().unwrap());
    let page = served(&place, &[]);
    let at = format!("revision-{CENTS}");
    let drawn = page.at("waiting").body;
    assert!(values(section(&drawn, &at), "goes-back").is_empty());
    let story = telling(&place, RUN_B, STORY, &[&money], &[]);
    let mut fields = vec![
        ("batch", at.as_str()),
        ("back", "/waiting"),
        ("act", "send-back"),
        ("reason", "Not now."),
    ];
    let signatures = place.keys.signatures();
    assert_eq!(act_sent(&page, &fields).status, 303);
    assert_eq!(place.keys.signatures(), signatures);
    let html = page.at("waiting").body;
    assert!(html.contains("The batch's versions changed."), "{html}");
    assert_eq!(values(section(&html, &at), "goes-back"), [&story]);
    fields.push(("goes-back", &story));
    assert_eq!(act_sent(&page, &fields).status, 303);
    assert_eq!(place.keys.signatures(), signatures + 1);
    assert_eq!(named_by(&last(&place)), list(&[&cause, &money, &story]));
}

/// The judge's own act of a send back alone, which a page signs, names the
/// narrative that it adds before the key signs.
#[test]
fn a_judges_send_back_names_the_narrative_that_it_adds() {
    use boom::sign::Keys as _;
    let five = five();
    let asked = five.asked(Ending::SendBack, &[&five.refund]);
    let key = boom::sign::Key::at(std::path::Path::new(&five.ada));
    let signer = five.place.keys.signer(&key).unwrap();
    let mut store = five.place.opened();
    boom::cli::write_act(&mut store, signer.as_ref(), &asked).unwrap();
    let told = five.place.keys.told();
    assert!(
        told.contains(&format!("narrative {}, which includes", five.story)),
        "{told}"
    );
}

/// The rows are the judge's batches after each entry of a send back that
/// adds a narrative, and after a drop that leaves one waiting.
#[test]
fn rows_after_a_narrative_goes_or_stays() {
    let five = five();
    let (place, ada) = (&five.place, &five.ada);
    let shop = telling(place, RUN_B, "the-shop", &[&five.money], &[]);
    place.json(&["reject", &five.names, "--drop", "--key", ada]);
    let dropped = place.log().len() as u64;
    place.json(&[
        "reject",
        &five.money,
        "--send-back",
        "--reason",
        "Say more.",
        "--key",
        ada,
    ]);
    assert_eq!(named_by(&last(place)), list(&[&five.money, &shop]));
    let fold = super::fold::Fold::new();
    for event in &super::fold::log(place) {
        fold.fold(std::slice::from_ref(event));
        support::held_to_the_judges_batches(&fold.tables, &format!("entry {}", event.number));
        if event.number == dropped {
            let (rows, _) = support::batches_by_sql(&fold.tables);
            let batch = rows.iter().find(|row| row["shape"] == "elaboration");
            let batch = batch.unwrap();
            assert_eq!(batch["refused"], Value::Null, "{batch}");
            assert_eq!(targets(&batch["remains"]), list(&[&five.story]));
        }
    }
    let (rows, _) = support::batches_by_sql(&fold.tables);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(
        targets(&rows[0]["versions"]),
        list(&[&five.cents, &five.refund, &five.story])
    );
}
