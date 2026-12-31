//! What a version was made in, on `boom page`: the words "Made in" on the
//! page of a version with a correlation id, and the page of that id, which
//! lists each version that carries it and gives the acts on those that wait
//! as an elaboration's batch. The id is any text that a launcher chose, and
//! boom knows no name for what it stands for, so the page gives the
//! provenance of a version, writes the id as text alone, and percent-encodes
//! it in an address
//! (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).

use std::fmt::Write as _;

use super::{actor_words, escape, segment, shell, waiting, Context, Shell, WAITING};
use crate::batch::{self, Batch};
use crate::claim::Kind;
use crate::db::Db;
use crate::judge::{Status, Version};
use crate::settings::Signing;
use crate::store;
use crate::Failure;

/// The path, under the token, of the page of a correlation id, before the
/// id.
pub const MADE_IN: &str = "made-in/";

/// The path of the page of the correlation id `id`, under the token.
pub fn path(id: &str) -> String {
    format!("/{MADE_IN}{}", segment(id))
}

/// "Made in" on the page of `version`: its provenance, which links to the
/// page of its correlation id, and the id; nothing where it has none.
pub fn made_in_html(base: &str, version: &Version) -> String {
    version
        .correlation
        .as_deref()
        .map(|id| {
            format!(
                "<p class=\"meta made-in\">Made in <a href=\"{base}{}\">{}</a> · <code>{}</code></p>\n",
                path(id),
                escape(&actor_words(&version.proposer)),
                escape(id)
            )
        })
        .unwrap_or_default()
}

/// The link from the page of the proposed version `name@version` to the
/// page of the elaboration whose batch takes it, where one of `batches`
/// does.
pub fn batch_link_html(base: &str, batches: &[Batch], name: &str, version: &str) -> String {
    batches
        .iter()
        .find_map(|batch| {
            let id = batch.elaboration()?;
            batch
                .takes
                .versions
                .iter()
                .any(|named| named.name == name && named.version == version)
                .then_some((id, batch.takes.versions.len()))
        })
        .map(|(id, count)| {
            format!(
                "<p class=\"hint\">It waits with its elaboration: <a href=\"{base}{}\">accept, send back or drop the {count} versions together</a>.</p>\n",
                path(id)
            )
        })
        .unwrap_or_default()
}

/// The page of the correlation id `id`: each version that carries it, in
/// the order proposed, and, where they wait as an elaboration's batch, its
/// counts, its command and its acts, as the view "Waiting on you" gives
/// them. Refused where no version carries the id.
pub fn page(conn: &dyn Db, id: &str, context: &Context) -> Result<String, Failure> {
    let versions = store::versions_of_correlation(conn, id)?;
    if versions.is_empty() {
        return Err(no_version(id));
    }
    let (entry, _) = store::head_entry(conn)?;
    let base = &context.base;
    let waiting = batch::waiting(conn, context.signing.person())?;
    let mut main = format!(
        "<h1>Made in <code>{}</code></h1>\n<p class=\"hint\">{} with this correlation id, in the order proposed.</p>\n<ul class=\"edges made-in\">\n",
        escape(id),
        if versions.len() == 1 {
            "1 version".to_owned()
        } else {
            format!("{} versions", versions.len())
        }
    );
    for found in &versions {
        let view = if found.kind == Kind::Narrative {
            "n"
        } else {
            "claims"
        };
        let target = format!("{}@{}", found.name, found.version);
        let status = if found.status == Status::Proposed.as_str() {
            "proposed, binds nothing"
        } else {
            found.status.as_str()
        };
        let _ = writeln!(
            main,
            "<li>{} <a href=\"{base}/{view}/{target}\"><code>{target}</code></a> · <span class=\"status\">{}</span> · proposed by {}<br>{}</li>",
            found.kind.as_str(),
            escape(status),
            escape(&actor_words(&found.proposer)),
            escape(&found.statement),
            target = escape(&target),
        );
    }
    main.push_str("</ul>\n");
    let found = waiting
        .batches
        .iter()
        .find(|batch| batch.elaboration() == Some(id));
    if let Some(batch) = found {
        main.push_str("<h2>Waiting on you</h2>\n");
        main.push_str(&waiting::batch_html(conn, batch, &waiting, context, None)?);
        if matches!(context.signing, Signing::Settings { .. }) {
            main.push_str(&context.asking_template());
        }
    }
    let page = Shell {
        title: "Made in",
        entry,
        base,
        view: found.is_some().then_some(WAITING),
        side: None,
        query: "",
        waiting: waiting.batches.len(),
        // Its form holds the page while the key waits
        // (no-page-loses-what-a-person-has-typed).
        script: found.is_some(),
        unsent: context.unsent,
        stopped: context.stopped.as_ref(),
        back: &context.back,
    };
    Ok(shell(&page, &main))
}

/// The refusal of an id that no version carries.
pub fn no_version(id: &str) -> Failure {
    Failure::refused(format!("no version carries the correlation id {id}"))
}
