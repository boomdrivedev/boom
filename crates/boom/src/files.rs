//! The files of a drive's Boom store on this machine: each file that an
//! entry names, a file of an origin, a narrative's image or a file of a
//! change record, kept by its fingerprint beside the store and never in
//! an event
//! (booms-event-holds-the-signed-part-as-written-and-its-new-blobs).
//!
//! Boom keeps them in a SQLite database of its own in the store's folder,
//! [`FILES`], since LiveStore builds the store's tables again from the
//! events, which hold no file
//! (a-machine-keeps-a-drives-boom-files-in-files-sqlite-in-the-stores-folder).
//! Each drive has its own, `stores/boom_<drive>/files.sqlite`, the home
//! of the drive's files on this machine, and the only home of the files
//! of a drive that no account holds, which `boom host` sends nowhere and
//! fetches from nowhere. A command keeps each file before it
//! commits the event that lists it, alone or through `boom host`, and
//! each commit refuses an event that lists a file that the database does
//! not keep. A file read back is checked against its fingerprint.

use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension};
use weir_attach::StoreFile;

use crate::Failure;

/// The database of the files in the store's folder.
pub const FILES: &str = "files.sqlite";

/// How long a write waits for another process's lock on the database.
const BUSY: Duration = Duration::from_secs(30);

/// The files that this machine keeps for one drive's store.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Files {
    path: PathBuf,
}

impl Files {
    /// The files of the store whose folder is `store`.
    pub fn at(store: &Path) -> Files {
        Files {
            path: store.join(FILES),
        }
    }

    /// The database's path.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// A connection to the database, made with its table where `make`;
    /// none where it is not made and `make` is false.
    fn open(&self, make: bool) -> Result<Option<Connection>, Failure> {
        if !make && !self.path.is_file() {
            return Ok(None);
        }
        let unopened = |error: rusqlite::Error| {
            Failure::not_run(format!(
                "the files of the store at {} cannot be opened: {error}",
                self.path.display()
            ))
        };
        let flags = if make {
            if let Some(folder) = self.path.parent() {
                std::fs::create_dir_all(folder).map_err(|error| {
                    Failure::not_run(format!(
                        "the folder {} could not be made: {error}",
                        folder.display()
                    ))
                })?;
            }
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_NO_MUTEX
        } else {
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX
        };
        let conn = Connection::open_with_flags(&self.path, flags).map_err(unopened)?;
        conn.busy_timeout(BUSY).map_err(unopened)?;
        if make {
            conn.execute_batch(
                "PRAGMA journal_mode = WAL; \
                 CREATE TABLE IF NOT EXISTS files ( \
                   fingerprint TEXT PRIMARY KEY NOT NULL, \
                   bytes BLOB NOT NULL \
                 );",
            )
            .map_err(unopened)?;
        }
        Ok(Some(conn))
    }

    /// Keeps each of `files` by its fingerprint, in one transaction; a
    /// file kept already is kept once.
    pub fn keep<'a>(&self, files: impl IntoIterator<Item = &'a [u8]>) -> Result<(), Failure> {
        let files: Vec<&[u8]> = files.into_iter().collect();
        if files.is_empty() {
            return Ok(());
        }
        let mut conn = self.open(true)?.expect("a made database opens");
        let failed = |error: rusqlite::Error| {
            Failure::not_run(format!(
                "the files of the store at {} could not be kept: {error}",
                self.path.display()
            ))
        };
        let transaction = conn.transaction().map_err(failed)?;
        for bytes in files {
            transaction
                .execute(
                    "INSERT OR IGNORE INTO files (fingerprint, bytes) VALUES (?1, ?2)",
                    rusqlite::params![crate::sha256_hex(bytes), bytes],
                )
                .map_err(failed)?;
        }
        transaction.commit().map_err(failed)
    }

    /// The bytes of the file `fingerprint`, where this machine keeps it,
    /// checked against it: not run where they no longer match.
    pub fn bytes(&self, fingerprint: &str) -> Result<Option<Vec<u8>>, Failure> {
        let Some(conn) = self.open(false)? else {
            return Ok(None);
        };
        let bytes: Option<Vec<u8>> = conn
            .query_row(
                "SELECT bytes FROM files WHERE fingerprint = ?1",
                [fingerprint],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| self.unread(&error))?;
        match bytes {
            Some(bytes) if crate::sha256_hex(&bytes) != fingerprint => Err(Failure::not_run(
                format!(
                    "the file {fingerprint} is unreadable: its bytes no longer match its fingerprint"
                ),
            )),
            bytes => Ok(bytes),
        }
    }

    /// The size of the file `fingerprint`, where this machine keeps it.
    pub fn size(&self, fingerprint: &str) -> Result<Option<u64>, Failure> {
        let Some(conn) = self.open(false)? else {
            return Ok(None);
        };
        conn.query_row(
            "SELECT length(bytes) FROM files WHERE fingerprint = ?1",
            [fingerprint],
            |row| row.get::<_, i64>(0),
        )
        .optional()
        .map(|size| size.map(|size| u64::try_from(size).unwrap_or(0)))
        .map_err(|error| self.unread(&error))
    }

    /// The files of `files` that this machine does not keep, in their
    /// order, read by one connection.
    pub fn unkept(&self, files: Vec<StoreFile>) -> Result<Vec<StoreFile>, Failure> {
        let Some(conn) = self.open(false)? else {
            return Ok(files);
        };
        let mut kept = conn
            .prepare("SELECT 1 FROM files WHERE fingerprint = ?1")
            .map_err(|error| self.unread(&error))?;
        let mut unkept = Vec::new();
        for file in files {
            let is_kept = kept
                .exists([file.fingerprint()])
                .map_err(|error| self.unread(&error))?;
            if !is_kept {
                unkept.push(file);
            }
        }
        Ok(unkept)
    }

    /// The first of `fingerprints` that this machine does not keep.
    pub fn first_unkept<'a>(
        &self,
        fingerprints: impl IntoIterator<Item = &'a str>,
    ) -> Result<Option<String>, Failure> {
        for fingerprint in fingerprints {
            if self.size(fingerprint)?.is_none() {
                return Ok(Some(fingerprint.to_owned()));
            }
        }
        Ok(None)
    }

    /// Refuses `events` where one lists a file that this machine does not
    /// keep, naming it.
    pub fn hold_each(&self, events: &[crate::entry::Event]) -> Result<(), Failure> {
        let listed = events
            .iter()
            .flat_map(|event| event.files.iter().flatten())
            .map(|file| file.fingerprint.as_str());
        match self.first_unkept(listed)? {
            Some(fingerprint) => Err(Failure::refused(format!(
                "an event lists the file {fingerprint}, which this machine does not keep beside the store"
            ))),
            None => Ok(()),
        }
    }

    fn unread(&self, error: &rusqlite::Error) -> Failure {
        Failure::not_run(format!(
            "the files of the store at {} cannot be read: {error}",
            self.path.display()
        ))
    }
}
