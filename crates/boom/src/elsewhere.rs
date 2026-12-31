//! A drive whose rules are signed in another place. This computer then holds
//! a copy of the drive's log, which is read as any other and takes no entry
//! of its own.
//!
//! One file for each drive, `signed-elsewhere/<drive>` in the folder of
//! boom's stores, holds the name of that place in one line. A person writes
//! it by hand. While it stands, boom refuses every write to the drive before
//! it writes anything, in the command and in `boom host`. The sync, the judge
//! and each read go on. It lies beside the stores and not in one, since
//! `boom host` can set a store's folder aside ([`crate::beginning`]).
//!
//! Absent and unreadable are two answers: an absent file refuses nothing,
//! and with an unreadable one boom writes nothing, since it can't tell.

use std::io::ErrorKind;
use std::path::PathBuf;

use crate::store::Location;
use crate::Failure;

/// The folder of the files, in the folder of boom's stores.
pub const FOLDER: &str = "signed-elsewhere";

/// What the file of a drive says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mark {
    /// There is none.
    Absent,
    /// The drive's rules are signed on this place.
    Stands(String),
    /// There is one, and why it names no place.
    Unreadable(String),
}

/// The file of the drive at `location`.
pub fn file(location: &Location) -> PathBuf {
    location.folder.join(FOLDER).join(&location.drive)
}

impl Mark {
    /// What the file of the drive at `location` says now.
    pub fn of(location: &Location) -> Mark {
        let file = file(location);
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            // A link whose target is gone is a file that does not read.
            Err(error)
                if error.kind() == ErrorKind::NotFound && file.symlink_metadata().is_err() =>
            {
                return Mark::Absent
            }
            Err(error) => return Mark::Unreadable(error.to_string()),
        };
        let place = text.trim();
        if place.is_empty() {
            return Mark::Unreadable("it names no place".to_owned());
        }
        if place.chars().any(char::is_control) {
            return Mark::Unreadable("it holds more than one line of plain words".to_owned());
        }
        Mark::Stands(place.to_owned())
    }

    /// The word that names it in an answer.
    pub fn word(&self) -> &'static str {
        match self {
            Mark::Absent => "absent",
            Mark::Stands(_) => "stands",
            Mark::Unreadable(_) => "unreadable",
        }
    }
}

/// Refused where the rules of the drive at `location` are signed in another
/// place, naming it, and not run where its file does not read.
pub fn takes_a_write(location: &Location) -> Result<(), Failure> {
    match Mark::of(location) {
        Mark::Absent => Ok(()),
        Mark::Stands(place) => Err(Failure::refused(format!(
            "This drive's rules are signed on {place}. Propose it there."
        ))),
        Mark::Unreadable(why) => Err(Failure::not_run(format!(
            "boom cannot tell where the rules of the drive {} are signed, so it writes nothing: the file that says it does not read, {why}",
            location.drive
        ))),
    }
}
