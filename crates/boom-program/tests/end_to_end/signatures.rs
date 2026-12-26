//! The program that signs, in the place of ssh-keygen: it gets the
//! passphrase program of the settings as ssh-keygen does; and OpenSSH's
//! own ssh-keygen, which verifies a passkey's signature that boom takes.
//! The other tests of signatures run in the crate boom, in
//! src/tests/signatures.rs.

use super::support;

use boom::sign::{Key, Keys, SshKeygen};
use boom::Failure;
use support::SoftKeys;

#[test]
fn the_passphrase_program_of_the_settings_reaches_ssh_keygen() {
    let _slot = super::slot();
    use std::os::unix::fs::PermissionsExt as _;

    let dir = tempfile::tempdir().unwrap();
    let keys = SoftKeys::new(dir.path());
    let ada = keys.security_key("ada", 1);
    // A program in the place of ssh-keygen: it asks the passphrase
    // program as ssh-keygen does, writes what it got, and signs nothing.
    let program = dir.path().join("ssh-keygen");
    let seen = dir.path().join("seen");
    std::fs::write(
        &program,
        format!(
            "#!/bin/sh\n{{ echo \"require=$SSH_ASKPASS_REQUIRE\"; echo \"passphrase=$(\"$SSH_ASKPASS\" 'Enter passphrase for key')\"; }} > '{}'\ncat > /dev/null\nexit 1\n",
            seen.display()
        ),
    )
    .unwrap();
    let askpass = dir.path().join("askpass");
    std::fs::write(&askpass, "#!/bin/sh\necho the-tests-passphrase\n").unwrap();
    for file in [&program, &askpass] {
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let keygen = SshKeygen { program };
    let key = Key {
        path: ada.clone(),
        askpass: Some(askpass),
    };
    match boom::sign::sign(&*keygen.signer(&key).unwrap(), ENTRY) {
        Err(Failure::NotRun(why)) => {
            assert!(why.starts_with("the key's program did not sign"), "{why}")
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        std::fs::read_to_string(&seen).unwrap(),
        "require=force\npassphrase=the-tests-passphrase\n"
    );
}

/// OpenSSH's `ssh-keygen -Y verify` verifies a passkey's signature that
/// boom takes, and refuses it over other words: one reading of the form
/// in boom's judge and in the tests' passkey, held to OpenSSH's
/// (a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key).
#[test]
fn a_passkeys_signature_verifies_by_ssh_keygen() {
    let _slot = super::slot();
    let Some(ssh_keygen) = std::env::var_os("BOOM_SSH_KEYGEN") else {
        panic!(
            "BOOM_SSH_KEYGEN names no ssh-keygen: run the test in devenv's shell, which gives OpenSSH's ssh-keygen by its path"
        );
    };
    let dir = tempfile::tempdir().unwrap();
    let keys = SoftKeys::new(dir.path());
    let bo = keys.passkey("bo", 2);
    let signature = boom::sign::sign(&*keys.signer(&Key::at(&bo)).unwrap(), ENTRY).unwrap();
    let public = keys.public_key(&bo);
    assert_eq!(boom::sign::form(&signature), boom::sign::Form::Passkey);
    assert_eq!(boom::sign::verify(&public, ENTRY, &signature), Ok(()));
    let allowed = dir.path().join("allowed_signers");
    std::fs::write(
        &allowed,
        format!("bo namespaces=\"boom\" {}\n", boom::sign::key_line(&public)),
    )
    .unwrap();
    let signature_file = dir.path().join("entry.sig");
    std::fs::write(&signature_file, &signature).unwrap();
    let verify = |message: &[u8]| {
        use std::io::Write as _;
        use std::process::{Command, Stdio};
        let mut child = Command::new(&ssh_keygen)
            .args(["-Y", "verify", "-f"])
            .arg(&allowed)
            .args(["-I", "bo", "-n", "boom", "-s"])
            .arg(&signature_file)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(message).unwrap();
        child.wait_with_output().unwrap()
    };
    let verified = verify(ENTRY);
    assert!(verified.status.success(), "{verified:?}");
    let refused = verify(b"other words");
    assert!(!refused.status.success(), "{refused:?}");
}

const ENTRY: &[u8] = br#"{"format":"boom-entry/1","act":"accepted"}"#;
