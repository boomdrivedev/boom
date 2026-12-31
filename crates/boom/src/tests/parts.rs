//! A person answers the versions of an elaboration that wait together or
//! one at a time: an act on one version, on some and on all of a batch, by
//! the judge, by the function that the WebAssembly module exports and by
//! the commands
//! (the-book-and-the-drawer-take-notes-and-send-them).

use super::correlations::{
    accept_of, acts, last, named_by, refused, split, telling, under, waited, waiting, written,
    CENTS, CENTS_WORDS, MONEY, MONEY_WORDS, REFUND, REFUND_WORDS, RUN_A, RUN_B, STORY,
};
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
            Ok(given) => {
                let given: Value = serde_json::from_str(&given).unwrap();
                let signed = given["signed"].as_str().unwrap();
                Ok(named_by(&serde_json::from_str(signed).unwrap()))
            }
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
