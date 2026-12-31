//! `boom hook`: the answers to the events of Claude Code, which give an
//! agent its claims in layers.
//!
//! At session start, the agent gets how to read the rules of its
//! repository, with `boom rules`, in a text that its harness shows whole,
//! and no rule. Before the first edit of a file in a context, the hook
//! stops the edit and gives the rules of that context with their bodies.
//! The agent then makes the edit again. Each hook that gives claims also
//! gives the person one line.
//!
//! The text of each layer comes from two functions: [`session_layer`] and
//! [`edit_layer`]. Each takes the claims and gives text, so another writer
//! of the same layers calls the same functions.
//!
//! A hook reads the store and writes nothing into it. Boom keeps the
//! contexts that a session got in the record of the session, outside
//! each repository and outside the store.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::claim::Kind;
use crate::cli::Env;
use crate::db::Stopped;
use crate::elsewhere::Mark;
use crate::judge::{Claim, State, Version};
use crate::relationship::Relationship;
use crate::rules::{Counts, OPENING};
use crate::store::{self, Wanted};
use crate::{context, repository, terms, Failure};

/// A claim that stands, with its accepted version.
pub type Given<'a> = (&'a Claim, &'a Version);

/// The days after which boom deletes a record that no hook changed.
pub const RECORD_DAYS: u64 = 30;

/// The text of session start has fewer characters than this in every
/// repository
/// (session-start-tells-an-agent-how-to-read-the-rules-within-the-harnesss-limit).
pub const SESSION_LIMIT: usize = 5_000;

/// The most characters of a cause that the text of session start gives,
/// so that text is within [`SESSION_LIMIT`] too.
const CAUSE_LIMIT: usize = 1_000;

/// The line of session start that says how to propose a claim, in a drive
/// that takes entries on this computer.
const PROPOSE: &str = "boom propose <kind> <name> \"<statement>\": propose a claim for a person to accept. Load the skill boom:proposing-claims first.";

/// The last line of session start after a compaction
/// (a-session-that-compacts-gets-the-repositorys-rules-again).
const COMPACTED: &str = "Your conversation was compacted. Read again, with `boom show`, each rule that your plan, your brief or your draft names.\n";

/// `n` with the word for one or for many.
fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// The rules of `claims`, in their order: each invariant, then each
/// term.
fn rules<'a>(claims: &[Given<'a>]) -> Vec<Given<'a>> {
    [Kind::Invariant, Kind::Term]
        .into_iter()
        .flat_map(|kind| claims.iter().filter(move |(claim, _)| claim.kind == kind))
        .copied()
        .collect()
}

/// The claims of `kind` in `claims`.
fn of_kind<'a>(claims: &[Given<'a>], kind: Kind) -> Vec<Given<'a>> {
    claims
        .iter()
        .filter(|(claim, _)| claim.kind == kind)
        .copied()
        .collect()
}

/// The line of a rule: `<kind> <name>@<version>: <statement>`.
fn rule_line((claim, version): Given<'_>) -> String {
    format!(
        "{} {}@{}: {}\n",
        claim.kind.as_str(),
        claim.name,
        version.proposal.version,
        version.proposal.statement
    )
}

/// The lines of `body`, each set in under the line of its rule.
pub(crate) fn set_in(body: &str) -> String {
    body.trim_end()
        .lines()
        .map(|line| {
            if line.trim().is_empty() {
                "\n".to_owned()
            } else {
                format!("  {line}\n")
            }
        })
        .collect()
}

/// The lines of the decisions and the assumptions of `claims`: for each
/// kind with one claim at least, its count, then each claim by name.
fn by_name(claims: &[Given<'_>]) -> String {
    let mut text = String::new();
    for (kind, heading) in [
        (Kind::Decision, "Decisions"),
        (Kind::Assumption, "Assumptions"),
    ] {
        let named = of_kind(claims, kind);
        if named.is_empty() {
            continue;
        }
        text.push_str(&format!("{heading}, {}, by name:\n", named.len()));
        for (claim, _) in named {
            text.push_str(&format!("{} {}\n", claim.kind.as_str(), claim.name));
        }
    }
    text
}

/// The session layer: how the agent knows whether it holds the rules, and
/// how it reads them before it plans and before it builds
/// (session-start-tells-an-agent-how-to-read-the-rules-within-the-harnesss-limit).
/// `claims` are those of `repository`, the repository of the session, and
/// `counts` its rules at `entry`, the numbers that `boom rules` gives. It
/// gives `propose` as the line that says how to propose ([`propose_line`]),
/// says that the tables are stale where the event `stopped` stopped them,
/// gives no claim's statement, and names the contexts alone, or gives
/// their number where the names would take the text to [`SESSION_LIMIT`]. Nothing else of it grows with the store.
pub fn session_layer(
    entry: u64,
    repository: &str,
    counts: &Counts,
    claims: &[Given<'_>],
    propose: &str,
    compacted: bool,
    stopped: Option<&Stopped>,
) -> String {
    let stale = stopped.map_or_else(String::new, |stopped| {
        format!("Tell the person: {}.\n", stopped.words())
    });
    let bind = match counts.all() {
        1 => "1 rule binds".to_owned(),
        n => format!("{n} rules bind"),
    };
    let of_contexts = match counts.contexts {
        0 => String::new(),
        n => format!(", {n} of its contexts"),
    };
    let numbers = format!(
        "{bind} {repository} at entry {entry}: {} of the whole system, {} of {repository}{of_contexts}.",
        counts.system, counts.repository,
    );
    let text = |contexts: &str| {
        format!(
            "Where your instructions open the rules with '{OPENING}', you hold them. \
             Otherwise you do not hold them yet. {numbers}\n\
             Before you plan, design or judge work: run `boom rules`, save the text to a file, and read the file whole, in parts where your reader has a limit.\n\
             Before you build: read each rule that your plan or your brief names, with `boom show <name>`.\n\
             More:\n\
             - boom search <words>: the claims whose words hold <words>.\n\
             - boom show <name>: a claim in full, with its version. A rule gives what breaks it and what does not.\n\
             - {propose}\n\
             {contexts}{stale}{}",
            if compacted { COMPACTED } else { "" }
        )
    };
    let contexts: Vec<&str> = of_kind(claims, Kind::Context)
        .iter()
        .map(|(claim, _)| claim.name.as_str())
        .collect();
    if contexts.is_empty() {
        return text("");
    }
    let named = text(&format!(
        "Contexts, {}, whose rules come at your first edit of a file in each: {}.\n",
        contexts.len(),
        contexts.join(", ")
    ));
    if named.chars().count() < SESSION_LIMIT {
        return named;
    }
    text(&format!(
        "This repository has {}, whose rules come at your first edit of a file in each. `boom rules` lists them.\n",
        count(contexts.len(), "context", "contexts")
    ))
}

/// The line of session start on proposing in the drive at `location`: how
/// to, or, where boom takes no write to it, that its rules are signed in
/// another place, and to propose there. Of a long name it gives the first
/// characters, so the text is within [`SESSION_LIMIT`].
fn propose_line(location: &store::Location) -> String {
    let short = |text: &str| text.chars().take(CAUSE_LIMIT).collect::<String>();
    match Mark::of(location) {
        Mark::Absent => PROPOSE.to_owned(),
        Mark::Stands(place) => format!(
            "This drive's rules are signed on {}. Propose a claim there: boom refuses it here.",
            short(&place)
        ),
        Mark::Unreadable(why) => format!(
            "boom takes no claim here: it cannot tell where this drive's rules are signed. The file that says it does not read, {}.",
            short(&why)
        ),
    }
}

/// The counts of what a context gives at the edit: its `relationships`,
/// its rules, then its decisions and its assumptions, where it has them.
pub fn edit_counts(relationships: usize, claims: &[Given<'_>]) -> String {
    let mut parts = Vec::new();
    if relationships > 0 {
        parts.push(count(relationships, "relationship", "relationships"));
    }
    let rules = rules(claims).len();
    if rules > 0 {
        parts.push(count(rules, "rule", "rules"));
    }
    for (kind, one, many) in [
        (Kind::Decision, "decision", "decisions"),
        (Kind::Assumption, "assumption", "assumptions"),
    ] {
        let n = of_kind(claims, kind).len();
        if n > 0 {
            parts.push(count(n, one, many));
        }
    }
    repository::words(&parts)
}

/// A relationship, its accepted version, and how it relates its contexts.
type Related<'a> = (&'a Claim, &'a Version, &'a Relationship);

/// The edit layer of `context`, which comes before the first edit in it
/// (the-first-edit-in-a-context-gives-its-rules): the context with its
/// globs, the line of each accepted relationship that names it, each rule
/// with its body as `boom show` gives it, then the
/// decisions and the assumptions by name. `body` gives the text of the
/// body of a version.
/// Boom reads no heading in a body, so a body in another form comes
/// whole.
pub fn edit_layer(
    (context, version): Given<'_>,
    relationships: &[Related<'_>],
    claims: &[Given<'_>],
    mut body: impl FnMut(&Version) -> Result<Option<String>, Failure>,
) -> Result<String, Failure> {
    let mut text = format!(
        "context {}@{}: {}\n  paths: {}\n",
        context.name,
        version.proposal.version,
        version.proposal.statement,
        version.proposal.paths.join(", ")
    );
    for (claim, version, relationship) in relationships {
        text.push_str(&format!(
            "{} {}@{}: {}\n",
            claim.kind.as_str(),
            claim.name,
            version.proposal.version,
            relationship.line()
        ));
    }
    let rules = rules(claims);
    if !rules.is_empty() {
        text.push_str(&format!("Rules, {}:\n", rules.len()));
        for rule in rules {
            text.push_str(&rule_line(rule));
            if let Some(body) = body(rule.1)? {
                text.push_str(&set_in(&body));
            }
        }
    }
    text.push_str(&by_name(claims));
    Ok(text)
}

/// The claims whose accepted version binds the context `name`, in the
/// order of [`State::standing_for`]; no narrative and no outline, which
/// no hook gives.
pub fn bound<'a>(state: &'a State, name: &str) -> Vec<Given<'a>> {
    state
        .standing_for(None, &[])
        .into_iter()
        .filter(|(claim, _)| !matches!(claim.kind, Kind::Narrative | Kind::Outline))
        .filter(|(_, version)| context::names(&version.contexts).contains(&name))
        .collect()
}

/// The accepted version of the context `name`, with its claim.
fn context_of<'a>(state: &'a State, name: &str) -> Option<Given<'a>> {
    state
        .named(name)
        .into_iter()
        .filter(|claim| claim.kind == Kind::Context)
        .find_map(|claim| {
            let version = claim.version(claim.standing.as_deref()?)?;
            Some((claim, version))
        })
}

// The record of a session

/// The folder of the records of the sessions:
/// `$XDG_STATE_HOME/boom/sessions`, else `~/.local/state/boom/sessions`;
/// none where neither is set.
pub fn sessions(env: &Env) -> Option<PathBuf> {
    let state = env
        .xdg_state_home
        .clone()
        .or_else(|| env.home.as_ref().map(|home| home.join(".local/state")))?;
    Some(state.join("boom/sessions"))
}

/// True where `session_id` is a name: one character at least, each a
/// letter, a digit, `-` or `_`.
pub fn session_name(session_id: &str) -> bool {
    !session_id.is_empty()
        && session_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The record of one session: one empty file for each context that the
/// session got, named by the context.
#[derive(Debug, Clone)]
pub struct Record {
    folder: PathBuf,
}

impl Record {
    /// The record of the session `session_id` in `sessions`; none where
    /// `session_id` is not a name.
    pub fn of(sessions: &Path, session_id: &str) -> Option<Record> {
        session_name(session_id).then(|| Record {
            folder: sessions.join(session_id),
        })
    }

    /// The folder of the record.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Puts the context `name` into the record: true where this call
    /// made its file, false where the file was there. Only the hook that
    /// makes the file gives the rules of the context.
    pub fn take(&self, name: &str) -> Result<bool, Failure> {
        let cannot = |error: std::io::Error| {
            Failure::not_run(format!(
                "the record of the session {} could not be written: {error}",
                self.folder.display()
            ))
        };
        std::fs::create_dir_all(&self.folder).map_err(cannot)?;
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(self.folder.join(name))
        {
            Ok(_) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
            Err(error) => Err(cannot(error)),
        }
    }

    /// True where the record holds the context `name`.
    pub fn holds(&self, name: &str) -> bool {
        self.folder.join(name).is_file()
    }

    /// Deletes the record.
    pub fn clear(&self) -> Result<(), Failure> {
        remove(&self.folder)
    }
}

/// Deletes the folder `folder` and what it holds. A folder that is not
/// there is already deleted.
fn remove(folder: &Path) -> Result<(), Failure> {
    match std::fs::remove_dir_all(folder) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(Failure::not_run(format!(
            "the record {} could not be deleted: {error}",
            folder.display()
        ))),
    }
}

/// Deletes each record in `sessions` that no hook changed in
/// [`RECORD_DAYS`] days before `now`, in Unix seconds.
pub fn prune(sessions: &Path, now: u64) -> Result<(), Failure> {
    let entries = match std::fs::read_dir(sessions) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(Failure::not_run(format!(
                "the records {} could not be read: {error}",
                sessions.display()
            )))
        }
    };
    let oldest = now.saturating_sub(RECORD_DAYS * 24 * 60 * 60);
    for entry in entries.flatten() {
        let changed = entry
            .metadata()
            .ok()
            .filter(std::fs::Metadata::is_dir)
            .and_then(|metadata| metadata.modified().ok())
            .and_then(|modified| modified.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|elapsed| elapsed.as_secs());
        if changed.is_some_and(|changed| changed < oldest) {
            remove(&entry.path())?;
        }
    }
    Ok(())
}

// The events

/// A text field of the event, where it has one.
fn field<'a>(event: &'a Value, name: &str) -> Option<&'a str> {
    event.get(name).and_then(Value::as_str)
}

/// The record of the session of `event`; none where boom has no folder
/// for records or the `session_id` is not a name.
fn record_of(env: &Env, event: &Value) -> Option<Record> {
    Record::of(&sessions(env)?, field(event, "session_id")?)
}

/// `boom hook session-start`: the answer to a
/// `SessionStart` event, or none. It deletes the record of the session
/// where `source` is `clear` or `compact`, and each record that no hook
/// changed in 30 days. It gives the session layer of the repository of
/// the session, found from the `cwd` of the event. Where it
/// cannot read the store, it answers with the cause, and exits 0
/// (boom-hook-session-start-never-fails-because-of-the-store).
pub fn session_start(
    path: Result<crate::store::Location, Failure>,
    env: &Env,
    event: &Value,
) -> Result<Option<Value>, Failure> {
    repository::check_launcher(env.boom_repository.as_deref())?;
    let compacted = field(event, "source") == Some("compact");
    if let Some(sessions) = sessions(env) {
        if matches!(field(event, "source"), Some("clear" | "compact")) {
            if let Some(record) = record_of(env, event) {
                record.clear()?;
            }
        }
        prune(&sessions, env.clock.now())?;
    }
    let path = path?;
    if !path.exists() {
        return Ok(None);
    }
    let cwd = field(event, "cwd")
        .map(PathBuf::from)
        .or_else(|| env.cwd.clone());
    let given = store::read_now(&path, Wanted::Accepted, |db, read| {
        let Some(repository) = repository::find(
            None,
            env.boom_repository.as_deref(),
            cwd.as_deref(),
            &read.repositories,
        )?
        else {
            return Ok(None);
        };
        if !delivered(&read.repositories, &repository) {
            return Ok(None);
        }
        // A narrative and an outline are read by a person and never given
        // as a rule, and a relationship comes at the first edit in one of
        // its contexts: session start gives no line for one.
        let claims: Vec<Given<'_>> = read
            .state
            .standing_for(Some(&repository), &[])
            .into_iter()
            .filter(|(claim, _)| {
                !matches!(
                    claim.kind,
                    Kind::Narrative | Kind::Outline | Kind::Relationship
                )
            })
            .collect();
        if claims.is_empty() {
            return Ok(None);
        }
        let contexts = store::contexts_in(db, &repository)?;
        let counts = Counts::of(
            read.state.standing_for(Some(&repository), &contexts),
            &repository,
        );
        let text = session_layer(
            read.head.0,
            &repository,
            &counts,
            &claims,
            &propose_line(&path),
            compacted,
            read.stopped.as_ref(),
        );
        Ok(Some(json!({
            "systemMessage": format!(
                "Boom: {} for {repository}, at entry {}{}",
                count(claims.len(), "claim", "claims"),
                read.head.0,
                read.stopped
                    .as_ref()
                    .map_or_else(String::new, |stopped| format!("; {}", stopped.words()))
            ),
            "hookSpecificOutput": {
                "hookEventName": "SessionStart",
                "additionalContext": text,
            },
        })))
    });
    match given {
        Err(Failure::NotRun(cause)) => Ok(Some(no_claims_given(&cause, compacted))),
        given => given,
    }
}

/// The answer of session start where boom cannot read the store: the
/// person's one line with the cause (each-hook-shows-the-person-one-line),
/// and the agent's text with the first characters of the cause, where it
/// gets the rules and, after a compaction, that it reads its own again.
pub(crate) fn no_claims_given(cause: &str, compacted: bool) -> Value {
    let cause = cause.trim().replace("\r\n", " ").replace(['\n', '\r'], " ");
    let sentence: String = cause.chars().take(CAUSE_LIMIT).collect();
    let sentence = sentence.trim_end_matches('.');
    let again = if compacted { COMPACTED } else { "" };
    json!({
        "systemMessage": format!("Boom: no claims given: {cause}"),
        "hookSpecificOutput": {
            "hookEventName": "SessionStart",
            "additionalContext": format!(
                "Boom gave no claims at this session's start: {sentence}. `boom rules` gives the rules of this repository.\n{again}"
            ),
        },
    })
}

/// True where the delivery at session start of `repository` is on.
fn delivered(registered: &[crate::judge::Repository], repository: &str) -> bool {
    registered
        .iter()
        .find(|registered| registered.name == repository)
        .is_none_or(|registered| registered.session)
}

/// The path of `file` from the root of its worktree, with `/` between
/// its parts; none where git finds no worktree that holds it.
pub fn path_in_worktree(file: &Path) -> Result<Option<String>, Failure> {
    let Some(folder) = terms::folder_of(file) else {
        return Ok(None);
    };
    let Some(prefix) = repository::in_worktree(&folder)? else {
        return Ok(None);
    };
    let absolute = std::path::absolute(file)
        .map_err(|why| Failure::NotRun(format!("{}: {why}", file.display())))?;
    let Ok(inside) = absolute.strip_prefix(&folder) else {
        return Ok(None);
    };
    let parts: Option<Vec<&str>> = std::iter::once(Some(prefix.as_str()))
        .filter(|prefix| *prefix != Some(""))
        .chain(inside.components().map(|part| match part {
            std::path::Component::Normal(part) => part.to_str(),
            _ => None,
        }))
        .collect();
    Ok(parts
        .map(|parts| parts.join("/"))
        .filter(|path| !path.is_empty()))
}

/// A context that the edit gives: its name, the counts of its claims,
/// and its edit layer.
struct Gives {
    name: String,
    counts: String,
    layer: String,
}

/// `boom hook pre-tool-use`: the answer to a
/// `PreToolUse` event of `Write`, `Edit` or `MultiEdit`, or none. It
/// checks the text that the tool writes for old words, as
/// `boom terms check --hook` does. Then it finds the contexts of the
/// file that the record of the session does not hold and that an
/// accepted claim binds or an accepted relationship names. It stops the edit one time, with the old words
/// first and then the rules, and puts each context that it gives into
/// the record.
pub fn pre_tool_use(
    path: Result<crate::store::Location, Failure>,
    env: &Env,
    event: &Value,
) -> Result<Option<Value>, Failure> {
    let Some((file, texts)) = terms::written(event)? else {
        return Ok(None);
    };
    repository::check_launcher(env.boom_repository.as_deref())?;
    let path = path?;
    if !path.exists() {
        return Ok(None);
    }
    store::read_now(&path, Wanted::Accepted, |conn, read| {
        let Some(repository) = terms::repository_of(
            &file,
            None,
            env.boom_repository.as_deref(),
            &read.repositories,
        )?
        else {
            return Ok(None);
        };
        let inside = path_in_worktree(&file)?;
        let shown = file.display().to_string();

        // The old words of the text that the tool writes.
        let fallen = match &inside {
            Some(inside) => context::falls_in_state(&read.state, &repository, inside)?,
            None => Vec::new(),
        };
        let names: Vec<String> = context::names(&fallen)
            .into_iter()
            .map(str::to_owned)
            .collect();
        let terms = terms::accepted(&read.state, &repository, &names);
        let mut old = 0;
        let mut old_words = String::new();
        for (name, text) in &texts {
            for found in terms::find(text, &terms)? {
                old += 1;
                old_words.push_str(&terms::found_words(&shown, &found, &terms, Some(name)));
            }
        }

        // The rules of each new context of the file.
        let mut gives: Vec<Gives> = Vec::new();
        let record = record_of(env, event);
        if let (true, Some(record)) = (delivered(&read.repositories, &repository), &record) {
            for name in names {
                if record.holds(&name) {
                    continue;
                }
                let claims = bound(&read.state, &name);
                let Some(given) = context_of(&read.state, &name) else {
                    continue;
                };
                let relationships = read.state.relationships_of(&name);
                if claims.is_empty() && relationships.is_empty() {
                    continue;
                }
                let layer = edit_layer(given, &relationships, &claims, |version| {
                    store::body_text(conn, version.proposal.body.as_deref())
                })?;
                gives.push(Gives {
                    name,
                    counts: edit_counts(relationships.len(), &claims),
                    layer,
                });
            }
            // Only the hook that makes the file of a context gives its rules.
            let mut taken = Vec::with_capacity(gives.len());
            for one in gives {
                if record.take(&one.name)? {
                    taken.push(one);
                }
            }
            gives = taken;
        }

        if old == 0 && gives.is_empty() {
            return Ok(None);
        }
        let mut message = Vec::new();
        let mut reason = String::new();
        if old > 0 {
            let place = inside.clone().unwrap_or_else(|| shown.clone());
            message.push(format!(
                "{} in {place}",
                count(old, "old word", "old words")
            ));
            reason.push_str(&format!(
                "Boom: {} of an accepted term: write the term in place of each.\n{old_words}",
                count(old, "old word", "old words")
            ));
        }
        if !gives.is_empty() {
            let names: Vec<String> = gives.iter().map(|one| one.name.clone()).collect();
            let named = repository::words(&names);
            let counts = if gives.len() == 1 {
                gives[0].counts.clone()
            } else {
                let mut all: Vec<Given<'_>> = Vec::new();
                // A relationship of two of the contexts is one.
                let mut related: BTreeSet<&str> = BTreeSet::new();
                for one in &gives {
                    all.extend(bound(&read.state, &one.name));
                    related.extend(
                        read.state
                            .relationships_of(&one.name)
                            .iter()
                            .map(|(claim, ..)| claim.name.as_str()),
                    );
                }
                edit_counts(related.len(), &all)
            };
            message.push(format!("{counts} for {named}"));
            if !reason.is_empty() {
                reason.push('\n');
            }
            let (context_words, rules_words) = if gives.len() == 1 {
                (format!("the context {named}"), "the context")
            } else {
                (format!("the contexts {named}"), "the contexts")
            };
            let (what, these) = if gives
                .iter()
                .all(|one| bound(&read.state, &one.name).is_empty())
            {
                ("the relationships", "keeps to them")
            } else {
                ("the rules", "holds these rules")
            };
            reason.push_str(&format!(
                "Boom: {counts} for {named}, at entry {}\n\
                 This is the first edit in this session of a file in {context_words}. \
                 Boom stopped it so that you read {what} of {rules_words} first. \
                 Make the edit again, so that it {these}.\n",
                read.head.0
            ));
            for one in &gives {
                reason.push_str(&one.layer);
            }
            reason.push_str("More: boom show <name> gives a claim in full.\n");
        }
        if let Some(stopped) = &read.stopped {
            message.push(stopped.words());
            reason.push_str(&format!("\nTell the person: {}.\n", stopped.words()));
        }
        Ok(Some(json!({
            "systemMessage": format!("Boom: {}", message.join(", and ")),
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": reason.trim_end(),
            },
        })))
    })
}
