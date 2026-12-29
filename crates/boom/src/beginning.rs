//! The one beginning of a drive's Boom, where a computer brings a store of
//! its own: the drive had no account while its store began here, or another
//! computer began the drive's Boom meanwhile
//! (a-drives-boom-begins-once).
//!
//! LiveStore's sync writes the events of a store that never synced after
//! those that the cloud holds, so two beginnings would become one log with
//! two first owners. So before the sync of such a store connects, `boom host`
//! offers the store's first entry to the cloud as its log's first, from the
//! one place that each connection passes: the source of its sync tokens
//! ([`Gated`]). Where the cloud holds that entry, the sync goes on and the
//! rest of the store follows it. Where the cloud holds another, no
//! connection opens, and `boom host` sets the store aside whole and opens
//! the drive's Boom. Where the cloud does not answer, the store reads and
//! writes on, and its events wait.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};

use livestore_sync_cf::transport::{self, Client, GlobalEvent, SyncError};
use tokio::sync::watch;
use weir_attach::{CallError, SyncToken};
use weir_bounded::Halt;
use weir_resident::store::OpenStore;
use weir_resident::sync::{Backend, Tokens};

use crate::store::Location;
use crate::Failure;

/// The folder, in the folder of boom's stores, of the stores set aside: each
/// in a folder named for its time, which holds it as a folder of boom's
/// stores does, so `--store` reads it.
pub const ASIDE: &str = "aside";

/// The file of a drive's store that says where the store before it was set
/// aside, until a command has told it.
const UNTOLD: &str = "set-aside";

/// How the first entry of a store stands with the cloud.
#[derive(Debug, Clone)]
enum Stands {
    /// The store is not open yet.
    Unlooked,
    /// The sync goes on: the cloud holds the store's first entry, or the
    /// store holds none of its own.
    Same,
    /// The store never synced, and the cloud at the address has not said
    /// yet whether this entry begins its log.
    Unsaid(String, Box<GlobalEvent>),
    /// Another entry begins the cloud's log.
    Another,
}

/// What `boom host` knows of the first entry of one open store.
#[derive(Debug, Clone)]
pub struct Beginning(Arc<watch::Sender<Stands>>);

impl Beginning {
    /// The beginning of a store that is not open yet, whose sync waits.
    pub fn unlooked() -> Beginning {
        Beginning(Arc::new(watch::channel(Stands::Unlooked).0))
    }

    /// Looks at `open`, just opened, which lets its sync go on where the
    /// cloud confirmed an event of it, or it holds none.
    pub fn look(&self, open: &OpenStore) -> Result<(), Failure> {
        let stands = match (open.backend(), open.log()) {
            (Backend::Cloud { origin, .. } | Backend::Given { origin, .. }, Some(log)) => {
                let state = log.sync_state();
                let state = state.borrow();
                let first = state
                    .pending
                    .iter()
                    .find(|event| event.seq_num.global == 1)
                    .filter(|_| state.upstream_head.global == 0);
                match first {
                    Some(first) => {
                        let url = weir_resident::sync::url_of(origin)
                            .map_err(|error| Failure::not_run(error.to_string()))?;
                        Stands::Unsaid(url.to_string(), Box::new(first.to_global()))
                    }
                    None => Stands::Same,
                }
            }
            _ => Stands::Same,
        };
        self.0.send_replace(stands);
        Ok(())
    }

    /// Whether another entry begins the cloud's log.
    pub fn is_another(&self) -> bool {
        matches!(*self.0.borrow(), Stands::Another)
    }

    /// Whether the cloud has not said yet which entry begins its log.
    pub fn is_unsaid(&self) -> bool {
        matches!(*self.0.borrow(), Stands::Unsaid(..))
    }
}

/// The sync tokens of a store, from `tokens`, which gives none before the
/// cloud holds the store's first entry. It keeps the token that it asked
/// with, so an offer that is not answered costs no other ask for one.
pub struct Gated {
    tokens: Arc<dyn Tokens>,
    beginning: Beginning,
    kept: Mutex<Option<SyncToken>>,
}

impl Gated {
    /// `tokens` behind `beginning`.
    pub fn new(tokens: Arc<dyn Tokens>, beginning: Beginning) -> Gated {
        Gated {
            tokens,
            beginning,
            kept: Mutex::new(None),
        }
    }
}

impl Tokens for Gated {
    fn token<'a>(
        &'a self,
        store_id: &'a str,
        held: Option<SyncToken>,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<SyncToken, CallError>> + Send + 'a>> {
        Box::pin(async move {
            let shut = || CallError::Given(format!("the store {store_id} is shut"));
            let kept = || self.kept.lock().unwrap_or_else(PoisonError::into_inner);
            let held = held.or_else(|| kept().clone());
            let token = self.tokens.token(store_id, held, halt).await?;
            *kept() = Some(token.clone());
            let mut stands = self.beginning.0.subscribe();
            let stands = tokio::select! {
                () = halt.wait() => return Err(shut()),
                stands = stands.wait_for(|stands| !matches!(stands, Stands::Unlooked)) => {
                    stands.map_err(|_| shut())?.clone()
                }
            };
            let another = || {
                CallError::Given(format!(
                    "the cloud's log of {store_id} begins with another first entry than this computer's store, so nothing of this store goes to it"
                ))
            };
            match stands {
                Stands::Unlooked | Stands::Same => Ok(token),
                Stands::Another => Err(another()),
                Stands::Unsaid(url, first) => {
                    let asked = tokio::time::timeout(
                        crate::arrival::WAIT,
                        begins(&url, store_id, token.token(), *first),
                    );
                    let begins = tokio::select! {
                        () = halt.wait() => return Err(shut()),
                        begins = asked => begins,
                    };
                    match begins {
                        Ok(Ok(true)) => {
                            self.beginning.0.send_replace(Stands::Same);
                            Ok(token)
                        }
                        Ok(Ok(false)) => {
                            self.beginning.0.send_replace(Stands::Another);
                            Err(another())
                        }
                        Ok(Err(error)) => Err(CallError::Given(format!(
                            "the cloud did not say whether its log of {store_id} begins with this computer's first entry: {error}"
                        ))),
                        Err(_) => Err(CallError::Given(format!(
                            "the cloud did not say within {} seconds whether its log of {store_id} begins with this computer's first entry",
                            crate::arrival::WAIT.as_secs()
                        ))),
                    }
                }
            }
        })
    }
}

/// A socket to the cloud's log of the store `store_id` at `url`, under the
/// sync token `token`, beside the store's own sync.
pub async fn socket(url: &str, store_id: &str, token: &str) -> Result<Client, SyncError> {
    let authorization = format!("Bearer {token}");
    let options = transport::ClientOptions {
        connect_timeout: Some(crate::arrival::WAIT),
        upgrade_headers: Some(transport::upgrade_headers(move || {
            let header = ("authorization".to_owned(), authorization.clone());
            async move { Ok(vec![header]) }
        })),
        ..transport::ClientOptions::default()
    };
    transport::connect_with(url, store_id, None, options).await
}

/// Whether the cloud's log of the store begins with `first`, once it was
/// offered to it: the cloud takes the entry as the first of an empty log,
/// and otherwise the log's own first entry says, since an offer before this
/// one may have been taken with its answer lost.
async fn begins(
    url: &str,
    store_id: &str,
    token: &str,
    first: GlobalEvent,
) -> Result<bool, SyncError> {
    let client = socket(url, store_id, token).await?;
    let said = async {
        match client.push(vec![first.clone()], None).await {
            Ok(()) => return Ok(true),
            Err(SyncError::ServerAhead { .. }) => {}
            Err(error) => return Err(error),
        }
        let mut pull = client.pull(None, false)?;
        while let Some(page) = pull.next().await {
            if let Some(item) = page?.batch.first() {
                let begun = &item.event_encoded;
                return Ok(begun.name == first.name
                    && begun.args["signed"] == first.args["signed"]
                    && begun.client_id == first.client_id);
            }
        }
        Err(SyncError::Protocol(
            "the log is ahead of the offer and gave no entry".to_owned(),
        ))
    }
    .await;
    client.close();
    said
}

/// Moves the store at `location`, which nothing holds open, aside whole,
/// under the time `at`, and notes in the store that takes its place where it
/// lies: the folder of boom's stores that holds it now. It deletes nothing.
pub fn set_aside(location: &Location, at: time::OffsetDateTime) -> Result<PathBuf, Failure> {
    let stamp: String = crate::host_log::utc(at)
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    let mut aside = Location::new(&location.folder.join(ASIDE).join(&stamp), &location.drive);
    let mut again = 1;
    while aside.store().exists() {
        again += 1;
        let folder = location.folder.join(ASIDE).join(format!("{stamp}-{again}"));
        aside = Location::new(&folder, &location.drive);
    }
    let (from, to) = (location.store(), aside.store());
    let failed = |error: std::io::Error| {
        Failure::not_run(format!(
            "the store at {} could not be set aside at {}: {error}",
            from.display(),
            to.display()
        ))
    };
    if let Some(stores) = to.parent() {
        std::fs::create_dir_all(stores).map_err(failed)?;
    }
    std::fs::rename(&from, &to).map_err(failed)?;
    std::fs::create_dir_all(&from)
        .and_then(|()| std::fs::write(from.join(UNTOLD), words(location, &aside.folder)))
        .map_err(failed)?;
    Ok(aside.folder)
}

/// The one line that says that the store of `location` was set aside in the
/// folder of boom's stores `aside`, and how to read it.
fn words(location: &Location, aside: &std::path::Path) -> String {
    let drive = &location.drive;
    let aside = aside.display();
    format!(
        "boom: the drive {drive} has its Boom in the cloud, and this computer had begun another one: that one is set aside whole, with nothing deleted, in {aside}, and boom log --drive {drive} --store '{aside}' reads it"
    )
}

/// The words of where the store before the one at `location` was set aside,
/// once: none where a command told them already.
pub fn untold(location: &Location) -> Option<String> {
    let note = location.store().join(UNTOLD);
    let words = std::fs::read_to_string(&note).ok()?;
    std::fs::remove_file(&note).ok()?;
    Some(words)
}
