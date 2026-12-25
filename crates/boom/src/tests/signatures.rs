//! The keys seam and a person's signature
//! (a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key).

use super::support;

use std::ffi::OsString;
use std::path::Path;

use base64::Engine as _;
use boom::sign::{form, sign, signing_key, verify, Form, Key, Keys, SshKeygen};
use boom::Failure;
use ssh_key::HashAlg;
use support::{PasskeyAssertion, SoftKeys, ABSENT, PRESENT};

const ENTRY: &[u8] = br#"{"format":"boom-entry/1","act":"accepted"}"#;

#[test]
fn a_security_keys_signature_verifies() {
    let dir = tempfile::tempdir().unwrap();
    let keys = SoftKeys::new(dir.path());
    let ada = keys.security_key("ada", 1);
    let signer = keys.signer(&Key::at(&ada)).unwrap();
    let signature = sign(&*signer, ENTRY).unwrap();
    assert!(signature.starts_with("-----BEGIN SSH SIGNATURE-----"));
    assert_eq!(verify(signer.public_key(), ENTRY, &signature), Ok(()));
    assert!(verify(signer.public_key(), b"another entry", &signature).is_err());
    let bo = keys.security_key("bo", 2);
    assert_eq!(
        verify(&keys.public_key(&bo), ENTRY, &signature),
        Err("its signature is by another key".to_owned())
    );
}

#[test]
fn a_signature_without_presence_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let keys = SoftKeys::new(dir.path());
    let ada = keys.security_key("ada", 1);
    keys.set_flags(&ada, ABSENT);
    let signature = sign(&*keys.signer(&Key::at(&ada)).unwrap(), ENTRY).unwrap();
    let refused = verify(&keys.public_key(&ada), ENTRY, &signature).unwrap_err();
    assert!(
        refused.starts_with("the signature does not show its person present"),
        "{refused}"
    );
}

#[test]
fn a_plain_keys_signature_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let keys = SoftKeys::new(dir.path());
    let plain = keys.plain_key("ada", 1);
    let signature = sign(&*keys.signer(&Key::at(&plain)).unwrap(), ENTRY).unwrap();
    let refused = verify(&keys.public_key(&plain), ENTRY, &signature).unwrap_err();
    assert!(refused.contains("a key of type ssh-ed25519"), "{refused}");
    assert!(
        refused.contains("sk-ssh-ed25519@openssh.com")
            && refused.contains("sk-ecdsa-sha2-nistp256@openssh.com"),
        "{refused}"
    );
}

#[test]
fn a_signature_in_another_namespace_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let keys = SoftKeys::new(dir.path());
    let ada = keys.security_key("ada", 1);
    let signature = keys.sign_with(&ada, "git", ENTRY);
    let refused = verify(&keys.public_key(&ada), ENTRY, &signature).unwrap_err();
    assert_eq!(refused, "its signature is in the namespace git, not boom");
}

// A passkey's signature, in OpenSSH's form
// webauthn-sk-ecdsa-sha2-nistp256@openssh.com
// (a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key)

#[test]
fn a_passkeys_signature_verifies() {
    let dir = tempfile::tempdir().unwrap();
    let keys = SoftKeys::new(dir.path());
    let bo = keys.passkey("bo", 2);
    let signer = keys.signer(&Key::at(&bo)).unwrap();
    assert_eq!(
        signer.public_key().algorithm().as_str(),
        "sk-ecdsa-sha2-nistp256@openssh.com"
    );
    let signature = sign(&*signer, ENTRY).unwrap();
    assert!(signature.starts_with("-----BEGIN SSH SIGNATURE-----"));
    assert_eq!(form(&signature), Form::Passkey);
    assert_eq!(signing_key(&signature).as_ref(), Some(signer.public_key()));
    assert_eq!(verify(signer.public_key(), ENTRY, &signature), Ok(()));
    assert!(verify(signer.public_key(), b"another entry", &signature).is_err());
    let cy = keys.passkey("cy", 3);
    assert_eq!(
        verify(&keys.public_key(&cy), ENTRY, &signature),
        Err("its signature is by another key".to_owned())
    );
    let ada = keys.security_key("ada", 1);
    assert_eq!(
        form(&keys.sign_with(&ada, "boom", ENTRY)),
        Form::SecurityKey
    );
}

#[test]
fn a_passkeys_signature_whose_s_is_high_verifies() {
    let dir = tempfile::tempdir().unwrap();
    let keys = SoftKeys::new(dir.path());
    let bo = keys.passkey("bo", 2);
    let low = keys.sign_as_passkey(&bo, &PasskeyAssertion::default(), ENTRY);
    let high = PasskeyAssertion {
        high_s: true,
        ..PasskeyAssertion::default()
    };
    let high = keys.sign_as_passkey(&bo, &high, ENTRY);
    assert_ne!(low, high);
    assert_eq!(verify(&keys.public_key(&bo), ENTRY, &low), Ok(()));
    assert_eq!(verify(&keys.public_key(&bo), ENTRY, &high), Ok(()));
}

/// `signature` with the bytes `from` changed to `to`, of one length,
/// armored again.
fn tampered(signature: &str, from: &[u8], to: &[u8]) -> String {
    let engine = base64::engine::general_purpose::STANDARD;
    let text: String = signature
        .lines()
        .filter(|line| !line.starts_with("-----"))
        .collect();
    let mut blob = engine.decode(text).unwrap();
    let at = blob
        .windows(from.len())
        .position(|window| window == from)
        .unwrap();
    blob[at..at + to.len()].copy_from_slice(to);
    let encoded = engine.encode(blob);
    let lines: Vec<&str> = encoded
        .as_bytes()
        .chunks(70)
        .map(|line| std::str::from_utf8(line).unwrap())
        .collect();
    format!(
        "-----BEGIN SSH SIGNATURE-----\n{}\n-----END SSH SIGNATURE-----\n",
        lines.join("\n")
    )
}

#[test]
fn each_refusal_of_a_passkeys_signature() {
    let dir = tempfile::tempdir().unwrap();
    let keys = SoftKeys::new(dir.path());
    let bo = keys.passkey("bo", 2);
    let cy = keys.passkey("cy", 3);
    let browser = PasskeyAssertion::default;
    let signed = |assertion: PasskeyAssertion| keys.sign_as_passkey(&bo, &assertion, ENTRY);
    // Each case: what it is, its signature, the key it is held to, and
    // the words of its refusal, in the order that boom checks them.
    let cases: Vec<(&str, String, &Path, &str)> = vec![
        (
            "bytes after its last field",
            signed(PasskeyAssertion {
                trailing: vec![0],
                ..browser()
            }),
            &bo,
            "its signature is not an SSH signature: it holds bytes after the last field of its signature",
        ),
        (
            "another namespace",
            signed(PasskeyAssertion {
                namespace: "git".to_owned(),
                ..browser()
            }),
            &bo,
            "its signature is in the namespace git, not boom",
        ),
        (
            "another hash",
            signed(PasskeyAssertion {
                hash: HashAlg::Sha256,
                ..browser()
            }),
            &bo,
            "its signature hashes with sha256, not sha512",
        ),
        (
            "another key",
            signed(browser()),
            &cy,
            "its signature is by another key",
        ),
        (
            "flags that say attested data",
            signed(PasskeyAssertion {
                flags: PRESENT | 0x40,
                ..browser()
            }),
            &bo,
            "its passkey's flags say attested data, which a passkey's signature never holds",
        ),
        (
            "flags that say extensions, and none",
            signed(PasskeyAssertion {
                flags: PRESENT | 0x80,
                ..browser()
            }),
            &bo,
            "its passkey's flags and its extensions disagree",
        ),
        (
            "extensions, and flags that say none",
            signed(PasskeyAssertion {
                extensions: vec![0xa0],
                ..browser()
            }),
            &bo,
            "its passkey's flags and its extensions disagree",
        ),
        (
            "an origin that holds a quote",
            signed(PasskeyAssertion {
                origin: "https://boom.example\"".to_owned(),
                ..browser()
            }),
            &bo,
            "its passkey's origin holds a quote",
        ),
        (
            "the type webauthn.create",
            signed(PasskeyAssertion {
                kind: "webauthn.create".to_owned(),
                ..browser()
            }),
            &bo,
            "its passkey's client data does not name webauthn.get, the challenge of its signed part and its origin",
        ),
        (
            "a challenge of other data",
            signed(PasskeyAssertion {
                challenge: Some(b"other data".to_vec()),
                ..browser()
            }),
            &bo,
            "its passkey's client data does not name webauthn.get, the challenge of its signed part and its origin",
        ),
        (
            "client data changed after the passkey signed it",
            tampered(
                &signed(browser()),
                br#""crossOrigin":false"#,
                br#""crossOrigin":fals3"#,
            ),
            &bo,
            "its signature does not verify: signature error",
        ),
        (
            "no user presence",
            signed(PasskeyAssertion {
                flags: ABSENT,
                ..browser()
            }),
            &bo,
            "the signature does not show its person present: its user-presence flag is unset",
        ),
    ];
    for (case, signature, key, words) in cases {
        assert_eq!(form(&signature), Form::Passkey, "{case}");
        assert_eq!(
            verify(&keys.public_key(key), ENTRY, &signature),
            Err(words.to_owned()),
            "{case}"
        );
    }
}

#[test]
fn ssh_keygen_is_asked_to_sign_in_the_namespace_boom() {
    let keygen = SshKeygen::default();
    assert_eq!(keygen.program, Path::new("ssh-keygen"));
    let arguments: Vec<OsString> = ["-Y", "sign", "-n", "boom", "-f", "/keys/ada"]
        .into_iter()
        .map(OsString::from)
        .collect();
    assert_eq!(
        keygen.arguments(boom::sign::NAMESPACE, Path::new("/keys/ada")),
        arguments
    );
}

#[test]
fn a_key_whose_program_cannot_be_run_does_not_sign() {
    let dir = tempfile::tempdir().unwrap();
    let keys = SoftKeys::new(dir.path());
    let ada = keys.security_key("ada", 1);
    let keygen = SshKeygen {
        program: dir.path().join("no-such-program"),
    };
    let signer = keygen.signer(&Key::at(&ada)).unwrap();
    assert_eq!(signer.public_key(), &keys.public_key(&ada));
    match sign(&*signer, ENTRY) {
        Err(Failure::NotRun(why)) => {
            assert!(why.starts_with("the key's program did not sign"), "{why}")
        }
        other => panic!("{other:?}"),
    }
}

// The rule set an entry names, and the entry judged by the rules it was
// written under (an-entry-is-judged-by-the-rules-it-was-written-under)

#[test]
fn a_new_entry_names_its_rule_set() {
    let place = support::Place::new();
    place.made();
    place.proposed("money-has-currency", "Every amount names its currency.");
    assert_eq!(boom::judge::RULES, 16);
    for entry in place.log() {
        assert_eq!(entry["rules"], 16, "{entry}");
        let signed = entry["signed"].as_str().unwrap();
        let rules = signed.find("\"rules\":16,").unwrap();
        assert!(rules < signed.find("\"actor\"").unwrap(), "{signed}");
    }
}

#[test]
fn a_rule_set_that_this_boom_does_not_hold() {
    let place = support::Place::new();
    place.made();
    place.stopped_by_rule_set(17);
    let answer = place.json(&["log"]);
    assert_eq!(answer["entries"].as_array().unwrap().len(), 1, "{answer}");
    assert_eq!(
        answer["stopped"],
        serde_json::json!({"number": 2, "event": "v1.Proposed", "rules": 17})
    );
}

#[test]
fn a_signed_accept_of_rule_set_1_names_no_read_and_counts() {
    let place = support::Place::new();
    let ada = place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let entry = boom::entry::Entry {
        rules: 1,
        ..support::accept_entry("ada", "money-has-currency", &version)
    };
    let signed = place.append_by_hand(&entry, Some(Path::new(&ada)));
    assert!(!signed.contains("read_up_to"), "{signed}");
    assert!(!signed.contains("signers_last_act"), "{signed}");
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(place.status("money-has-currency", &version), "accepted");
}

#[test]
fn an_unsigned_note_of_rule_set_1_counts() {
    let place = support::Place::new();
    place.made_by("chuck");
    let narrative = place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        support::NARRATIVE,
        &[],
    );
    let version = narrative["version"].as_str().unwrap().to_owned();
    let paragraph = boom::narrative::fingerprints(support::NARRATIVE)[1].clone();
    let entry = boom::entry::Entry {
        at: 1_763_424_600,
        rules: 1,
        read: None,
        actor: boom::entry::Actor::Person("chuck".to_owned()),
        act: boom::entry::Act::Noted {
            name: "boom-end-to-end".to_owned(),
            version,
            paragraph: 2,
            fingerprint: paragraph,
            words: "Say what a claim is.".to_owned(),
            selected: None,
        },
    };
    place.append_by_hand(&entry, None);
    let logged = place.log().pop().unwrap();
    assert_eq!(logged["act"], "noted");
    assert_eq!(logged["counted"], true, "{logged}");
}

/// A `v8.Proposed` event by another program of the context `payments` of
/// rule set 15, which gives `testing`, as `boom log --json` gives it.
fn context_of_rule_set_15(testing: Option<boom::tier::TestingTier>) -> serde_json::Value {
    let place = support::Place::new();
    place.made();
    let claim = boom::claim::Proposal::context(
        "payments",
        "Payments charges a card.",
        None,
        None,
        &["shop:src/payments/**".to_owned()],
    )
    .giving_tiers(testing, None);
    let entry = boom::entry::Entry {
        at: 1_763_424_600,
        rules: 15,
        read: None,
        actor: boom::entry::Actor::Agent {
            provenance: "run-1".to_owned(),
        },
        act: boom::entry::Act::Proposed {
            claim: Box::new(claim),
            imported: None,
            attach: Some(boom::entry::Attach {
                repositories: vec!["shop".to_owned()],
                contexts: Vec::new(),
            }),
            correlation: None,
        },
    };
    place.append_by_hand(&entry, None);
    place.log().pop().unwrap()
}

#[test]
fn a_tier_of_a_rule_set_before_16_counts_for_nothing() {
    let logged = context_of_rule_set_15(Some(boom::tier::TestingTier::Critical));
    assert_eq!(logged["counted"], false, "{logged}");
    let reason = logged["reason"].as_str().unwrap();
    assert!(
        reason.contains("a context gives its tiers from rule set 16"),
        "{reason}"
    );
}

#[test]
fn a_tier_of_a_rule_set_before_16_left_out_counts() {
    let logged = context_of_rule_set_15(None);
    assert_eq!(logged["counted"], true, "{logged}");
    assert_eq!(logged["rules"], 15);
}
