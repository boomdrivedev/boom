//! boom host, boom's resident (boom-host): the stores it leads, the
//! commands that ask it and those that open the store alone, the writes
//! that start it, and its end.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use boom::host::{self, Accounts, Host};
use weir_attach::{HostKey, KeyError, KeyName, KeyStore};
use weir_resident::kit::{self, Setup};
use weir_resident::sync::Backend;

use super::support::Place;

/// A host's keys kept in memory, in place of the host's credential store.
#[derive(Default)]
struct MemoryKeys(Mutex<BTreeMap<String, HostKey>>);

impl KeyStore for MemoryKeys {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        self.0
            .lock()
            .unwrap()
            .insert(name.account().to_string(), key.clone());
        Ok(())
    }

    fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError> {
        Ok(self.0.lock().unwrap().get(name.account()).cloned())
    }
}

/// An origin of this machine that refuses every connection.
const REFUSING: &str = "http://127.0.0.1:9";

/// Writes the account `account`'s `host.toml` in `accounts`, attaching the
/// host to the cloud at `origin` for `drives`.
fn attach(accounts: &Path, account: &str, origin: &str, drives: &[&str]) {
    let folder = accounts.join(account);
    std::fs::create_dir_all(&folder).unwrap();
    let attachment = weir_attach::Attachment {
        host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
        account_id: account.into(),
        cloud_origin: weir_attach::Origin::of_address(origin).unwrap(),
        drives: drives
            .iter()
            .map(|id| weir_attach::Drive {
                id: (*id).to_string(),
                name: None,
            })
            .collect(),
        tools: Default::default(),
    };
    weir_attach::write_attachment(&folder.join(host::HOST_TOML), &attachment).unwrap();
}

/// The accounts of the folder `folder`, with keys in memory.
fn accounts(folder: &Path) -> Accounts {
    Accounts {
        folder: folder.to_path_buf(),
        keys: Arc::new(MemoryKeys::default()),
        words: host::host_calls(),
    }
}

/// boom-host, "A second boom host".
#[test]
fn a_second_boom_host_exits_3() {
    let place = Place::new();
    let lock = host::lock(&place.store).unwrap();
    let store = place.store_arg();
    let second = place.run_bare(&["host", "--store", &store]);
    assert_eq!(second.code, 3, "{second:?}");
    assert!(
        second.stderr.contains("a boom host runs for the folder"),
        "{second:?}"
    );
    // The first runs on: it holds the folder's lock still.
    assert!(host::lock(&place.store).is_err());
    drop(lock);
    assert!(host::lock(&place.store).is_ok());
}

/// boom-host, "A drive that host.toml names" and "The drive local".
#[test]
fn boom_host_leads_booms_stores() {
    kit::run(Setup::default(), |kit| async move {
        let folder = kit.state().join("boom");
        let accounts_folder = kit.state().join("accounts");
        attach(&accounts_folder, "acc-1", REFUSING, &["d-1"]);
        let tasks = kit.tasks();
        let mut host = Host::new(
            &folder,
            Some(accounts(&accounts_folder)),
            tasks.tracker(),
            tasks.token(),
        );
        host.store("d-1").await.unwrap();
        assert_eq!(
            host.backend("d-1"),
            Some(Backend::Cloud {
                origin: weir_attach::Origin::of_address(REFUSING).unwrap()
            })
        );
        host.store("local").await.unwrap();
        assert_eq!(host.backend("local"), Some(Backend::None));
        assert!(folder.join("stores/boom_d-1").is_dir());
        assert!(folder.join("stores/boom_local").is_dir());
        host.shut().await;
    });
}
