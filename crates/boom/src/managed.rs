//! `boom host --managed`: the `boom host` that the computer's service
//! manager starts, and starts again each time it ends
//! (the-service-manager-starts-each-resident).
//!
//! It never ends for being idle. Where another `boom host` holds the
//! folder's lock, it asks that one to end, one time, waits for its end and
//! takes its place. The other answers each ask that it has begun before it
//! ends, and the events that it had not sent are sent by this one, which
//! leads each store that syncs from its start
//! ([`crate::host::Host::set_managed`]). It ends none by force: one that
//! refuses, or does not answer, is named by its process id, and waited for
//! with longer looks.
//!
//! It asks nothing of a `boom host` that a service manager started and that
//! is not older, and leaves a newer one alone
//! (an-older-client-never-ends-a-newer-resident). Where a newer version has
//! run in the folder, it says so and ends with exit 0, and it ends with
//! [`AGAIN`] for each other cause, so a service that starts again only what
//! failed starts it again but where a newer one is to run.

use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use weir_resident::version::{Reach, Refused, Version};

use crate::host::{self, Accounts, Identity, Resident, Waits};
use crate::host_log::Say;
use crate::Failure;

/// The exit code of a `boom host --managed` that ended and that its
/// service manager is to start again: a temporary failure, as `sysexits.h`
/// numbers it.
pub const AGAIN: u8 = 75;

/// How often the lock is asked for within the bound.
const LOOK: Duration = Duration::from_millis(25);

/// How long a managed `boom host` waits for another's end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wait {
    /// How long it looks often, before it says which process it waits for.
    pub bound: Duration,
    /// How long it waits between two looks after that.
    pub later: Duration,
}

impl Default for Wait {
    fn default() -> Wait {
        Wait {
            bound: Duration::from_secs(30),
            later: Duration::from_secs(5),
        }
    }
}

/// How a managed `boom host` ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// It ran and ended, and is to be started again.
    Ran,
    /// A newer version has run as `boom host` in the folder, so it led
    /// nothing, and is not to be started again.
    LeftToNewer,
}

impl Ended {
    /// The exit code that tells the service manager.
    pub fn code(self) -> u8 {
        match self {
            Ended::Ran => AGAIN,
            Ended::LeftToNewer => 0,
        }
    }
}

/// `boom host --managed --store <folder>`, as the resident `resident`.
pub fn run(
    folder: &Path,
    accounts: Option<Accounts>,
    waits: Waits,
    wait: Wait,
    resident: &Resident,
) -> Result<Ended, Failure> {
    let resident = Resident {
        managed: true,
        ..resident.clone()
    };
    let say = resident.log.say();
    match take(folder, &resident.identity, wait, &say)? {
        Took::Newer(why) => {
            say(&format!(
                "leads nothing and ends, so that its service does not start it again: {why}. Update the service"
            ));
            Ok(Ended::LeftToNewer)
        }
        Took::Lock(lock) => {
            host::run_on(lock, folder, accounts, waits, &resident).map(|()| Ended::Ran)
        }
    }
}

/// What became of the ask for the folder's lock.
enum Took {
    /// This process holds it.
    Lock(File),
    /// A newer version runs or has run as `boom host` in the folder, in
    /// these words.
    Newer(String),
}

/// Takes the lock of `folder` for a managed `boom host` of `identity`,
/// having another that holds it end as the module says, for as long as that
/// takes.
fn take(folder: &Path, identity: &Identity, wait: Wait, say: &Say) -> Result<Took, Failure> {
    let lock = host::lock_file(folder)?;
    let mut holder: Option<Holder> = None;
    let mut last: Option<Option<u32>> = None;
    let mut said: Option<Option<u32>> = None;
    let mut since = Instant::now();
    loop {
        let taken = host::try_lock(&lock, folder)?;
        if let Some(why) = newer_has_run(folder, identity)? {
            if taken {
                let _ = lock.unlock();
            }
            return Ok(Took::Newer(why));
        }
        if taken {
            return Ok(Took::Lock(lock));
        }
        if holder.is_none() {
            if let Some(stream) = connected(folder) {
                let pid = pid_of(&stream);
                let another = last != Some(pid);
                if another {
                    since = Instant::now();
                    last = Some(pid);
                }
                // One process is asked one time. A look at it again only
                // sees its end, and writes nothing, since each ask starts
                // its idle time again.
                holder = Some(Holder::of(stream, pid, another.then_some(identity)));
            }
        }
        match holder.as_mut().map(|holder| holder.look(identity, say)) {
            Some(Saw::Newer(why)) => return Ok(Took::Newer(why)),
            Some(Saw::Closed) => {
                // It ends, or has ended: its lock is free at any moment.
                holder = None;
                since = Instant::now();
            }
            Some(Saw::Runs) | None => {}
        }
        if since.elapsed() < wait.bound {
            std::thread::sleep(LOOK);
            continue;
        }
        let pid = holder
            .as_ref()
            .and_then(|holder| holder.pid)
            .or_else(|| marked(folder));
        if said != Some(pid) {
            say(&waits_for(folder, pid, holder.as_ref()));
            said = Some(pid);
        }
        std::thread::sleep(wait.later);
    }
}

/// The line that says which process a managed `boom host` waits for.
fn waits_for(folder: &Path, pid: Option<u32>, holder: Option<&Holder>) -> String {
    let process = pid.map_or_else(
        || {
            format!(
                "the process that holds {}",
                folder.join(host::LOCK).display()
            )
        },
        |pid| format!("process {pid}"),
    );
    let version = holder
        .and_then(|holder| holder.version.as_deref())
        .map(|version| format!(", {},", named(version)))
        .unwrap_or_default();
    format!(
        "waits for {process}{version} to end: it runs for the folder {}, and this boom host takes its place once it ends",
        folder.display()
    )
}

/// A `boom host` of the version `version`, as a `hello` names it, in words.
pub(crate) fn named(version: &str) -> String {
    match version {
        "" => "a boom host of no version".to_owned(),
        version => format!("boom host {version}"),
    }
}

/// Why a `boom host` of `identity` leaves `folder` to a newer one, where a
/// newer version has run there. Not run where the record of the newest
/// version does not read.
fn newer_has_run(folder: &Path, identity: &Identity) -> Result<Option<String>, Failure> {
    match weir_resident::version::reach(folder, &identity.word(), None) {
        Reach::StartNone(refused @ Refused::Older { .. }) => Ok(Some(refused.to_string())),
        Reach::StartNone(unread) => Err(Failure::not_run(unread.to_string())),
        _ => Ok(None),
    }
}

/// A connection to the `boom host` of `folder` on which no read waits.
fn connected(folder: &Path) -> Option<UnixStream> {
    let stream = UnixStream::connect(host::socket(folder)).ok()?;
    stream.set_nonblocking(true).ok()?;
    Some(stream)
}

/// The process id of the other end of `stream`, a stream whose reads do
/// not wait.
fn pid_of(stream: &UnixStream) -> Option<u32> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .ok()?;
    let stream = stream.try_clone().ok()?;
    let _entered = runtime.enter();
    let peer = tokio::net::UnixStream::from_std(stream).ok()?;
    u32::try_from(peer.peer_cred().ok()?.pid()?).ok()
}

/// The process id that the mark of the run in `folder` names, for a
/// `boom host` whose socket nothing answers.
fn marked(folder: &Path) -> Option<u32> {
    let mark = folder
        .join(weir_resident::version::FOLDER)
        .join(weir_resident::run::FILE);
    std::fs::read_to_string(mark)
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("pid: "))?
        .parse()
        .ok()
}

/// The `boom host` that holds the lock, on a connection that is open while
/// it runs.
struct Holder {
    stream: UnixStream,
    pid: Option<u32>,
    /// The version that its `hello` named, once it answered.
    version: Option<String>,
    /// What came of a line that is not whole yet.
    read: Vec<u8>,
    awaits: Awaits,
}

/// The answer that a holder still owes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Awaits {
    Hello,
    End,
    Nothing,
}

/// What a look at a holder saw.
enum Saw {
    /// It runs on.
    Runs,
    /// It closed the connection.
    Closed,
    /// It is newer, in these words.
    Newer(String),
}

impl Holder {
    /// The holder on `stream`, of the process id `pid`, asked a `hello` by
    /// `asker`, or nothing for none.
    fn of(stream: UnixStream, pid: Option<u32>, asker: Option<&Identity>) -> Holder {
        let mut holder = Holder {
            stream,
            pid,
            version: None,
            read: Vec::new(),
            awaits: Awaits::Nothing,
        };
        if let Some(asker) = asker {
            holder.put(&asker.hello(json!({"ask": "hello"})), Awaits::Hello);
        }
        holder
    }

    /// Writes `ask`. A connection that does not take it is seen closed at
    /// the next read.
    fn put(&mut self, ask: &Value, awaits: Awaits) {
        let _ = self.stream.write_all(format!("{ask}\n").as_bytes());
        self.awaits = awaits;
    }

    /// Reads what the holder answered since the last look, with no wait,
    /// and asks it to end once its `hello` says that it may be asked.
    fn look(&mut self, own: &Identity, say: &Say) -> Saw {
        loop {
            while let Some(at) = self.read.iter().position(|byte| *byte == b'\n') {
                let line: Vec<u8> = self.read.drain(..=at).collect();
                let answer = serde_json::from_slice(&line).unwrap_or(Value::Null);
                if let Some(newer) = self.heard(&answer, own, say) {
                    return Saw::Newer(newer);
                }
            }
            let mut bytes = [0; 4096];
            match self.stream.read(&mut bytes) {
                Ok(0) => return Saw::Closed,
                Ok(read) => self.read.extend_from_slice(&bytes[..read]),
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) if error.kind() == ErrorKind::WouldBlock => return Saw::Runs,
                Err(_) => return Saw::Closed,
            }
        }
    }

    /// What follows from the holder's `answer`: why it is left alone, where
    /// it is newer.
    fn heard(&mut self, answer: &Value, own: &Identity, say: &Say) -> Option<String> {
        let process = self
            .pid
            .map_or_else(|| "a process".to_owned(), |pid| format!("process {pid}"));
        match std::mem::replace(&mut self.awaits, Awaits::Nothing) {
            Awaits::Hello => {
                let word = answer["version"].as_str().unwrap_or_default().to_owned();
                let theirs = Version::parse(&word);
                let who = named(&word);
                self.version = Some(word);
                if theirs > own.version {
                    return Some(format!(
                        "{process}, {who}, runs for the folder and is newer than this one, {}",
                        named(&own.word())
                    ));
                }
                // One that a service manager started stays, unless it is
                // older: two of one version would end each other for ever.
                let stays = answer["managed"] == true && theirs == own.version;
                // A boom of no version ends none.
                if own.version.is_some() && !stays {
                    say(&format!(
                        "asks {process}, {who}, to end, and takes its place"
                    ));
                    self.put(
                        &json!({"ask": "end", "version": own.word(), "managed": true}),
                        Awaits::End,
                    );
                }
            }
            Awaits::End if answer["answer"] != "ending" => say(&format!(
                "{process} does not end at the ask: {}",
                answer["reason"].as_str().unwrap_or("it gave no reason")
            )),
            Awaits::End | Awaits::Nothing => {}
        }
        None
    }
}
