//! `boom page`: the page where a person reads a narrative with the claims
//! that it includes, and writes a note on a paragraph, and the page of the
//! design book, which links to the page of each narrative.
//!
//! Boom serves the page on `127.0.0.1`, each path under a token of 128
//! random bits that only the line boom prints holds. Each response is
//! computed from the views at the log's last entry, and no file holds
//! the page (`views-computed-from-the-ledger`). The page holds its own
//! style and loads nothing from another host. A note is a plain HTML
//! form. Its scripts are boom's page script, loaded by a narrative's
//! page, a claim's page and the view "Waiting on you", and Mermaid's,
//! loaded only by a page that draws a diagram; boom
//! holds both in its binary and serves them under the token, and each
//! response refuses each other script with its policy.

use crate::db::{Db, Stopped};
use std::borrow::Cow;
use std::fmt::Write as _;
use std::io::{Read as _, Write as _};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use boom_judge::html::{markdown, DIAGRAM};

use crate::claim::Kind;
use crate::cli::{Env, Unseen};
use crate::entry::Actor;
use crate::judge::{self, Claim, State, Version};
use crate::narrative::{self, Paragraph};
use crate::notes::Shown;
use crate::settings::{self, Signing};
use crate::store::{self, Scope, Store};
use crate::view::Book;
use crate::Failure;

mod claims;
mod made_in;
mod touch;
mod waiting;

/// The policy of each response but an image's: nothing from another
/// host, no script but the page's own origin's, which serves boom's page
/// script and Mermaid's alone, the style the page holds, the images of
/// the page's own origin, which serves a narrative's images alone, and
/// forms sent to the page alone: the page runs nothing from a body or
/// another host.
pub const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; img-src 'self'; form-action 'self'";

/// The policy of an image's response: an SVG opened alone in the browser
/// runs no script and loads nothing.
pub const IMAGE_POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; sandbox";

/// The referrer policy of each response and of each page: a request to
/// another host gets no URL of the page, so no token leaves it, and the
/// page's own form keeps its origin, which a `POST` of a note must name.
/// Under `no-referrer` a browser sends `Origin: null` with that form,
/// which boom refuses.
pub const REFERRER_POLICY: &str = "same-origin";

/// The version of Mermaid that boom holds: the package `mermaid` at this
/// version gives `crates/boom/assets/mermaid/`, which boom serves from
/// its binary.
pub const MERMAID_VERSION: &str = "11.17.2";

/// The SHA-256 of [`MERMAID_SCRIPT`], which a test holds it to.
pub const MERMAID_SHA256: &str = "581ed7d74bd9048d0e3a91363927d72ef22942d7722546b27f7cc29e35390eb8";

/// Mermaid's script, `dist/mermaid.min.js` of its package, byte for byte.
pub const MERMAID_SCRIPT: &[u8] = include_bytes!("../assets/mermaid/mermaid.min.js");

/// Mermaid's license, `LICENSE` of its package, byte for byte.
pub const MERMAID_LICENSE: &[u8] = include_bytes!("../assets/mermaid/LICENSE");

/// boom's page script, `crates/boom/assets/page/page.js`: the viewer of
/// a narrative's figures, mdBook's keys, and the page held while the
/// person's key waits, which boom serves from its binary.
pub const PAGE_SCRIPT: &[u8] = include_bytes!("../assets/page/page.js");

/// The path of boom's page script under the token.
const PAGE_SCRIPT_PATH: &str = "page.js";

/// The mark of an image in the page's HTML: a body's raw HTML is text,
/// so only the judge's writer and boom write it.
const IMAGE: &str = "<img";

/// The control that shows a narrative's first figure, hidden until boom's
/// page script shows it, so a reader with no script sees no control that
/// does nothing.
const FIGURES: &str = "<button type=\"button\" class=\"figures\" hidden>Figures</button>\n";

/// The path of Mermaid's script under the token.
fn script_path() -> String {
    format!("mermaid-{MERMAID_VERSION}.min.js")
}

/// The path of Mermaid's license under the token.
fn license_path() -> String {
    format!("mermaid-{MERMAID_VERSION}.LICENSE")
}

/// The largest note a form sends, in bytes.
const LARGEST_FORM: u64 = 64 * 1024;

/// What `boom page` was asked to serve.
#[derive(Debug, Clone)]
pub struct Options {
    /// The narrative, `<name>` or `<name>@<version>`; none for a view.
    pub target: Option<String>,
    /// The outline whose view is served; with no target and no outline,
    /// the design book.
    pub view: Option<String>,
    /// The correlation id whose page is served, in place of a narrative or
    /// a view.
    pub correlation: Option<String>,
    /// The port; 0 for a free one.
    pub port: u16,
    /// Whether to open the URL in the browser.
    pub open: bool,
    /// How many minutes boom serves with no request.
    pub idle: u64,
    /// How long the page waits for a key's touch before it lets the
    /// signature go: [`crate::sign::TOUCH_FOR`], unless a test gives less.
    pub touch_for: Duration,
}

/// A note written: its name, the person, the paragraph's fingerprint and
/// the entry that holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    /// The note's name.
    pub note: String,
    /// The person who wrote it.
    pub person: String,
    /// The fingerprint of its paragraph.
    pub fingerprint: String,
    /// The words selected in its paragraph, where it holds some.
    pub selected: Option<crate::entry::Selected>,
    /// The entry that holds it, or the one it repeats.
    pub entry: u64,
}

/// The person of an act that no key signs, a note or a send: `given`,
/// registered, or the one person the store registers. `does` is what they
/// do, `writes` or `sends`, for the words of a refusal.
pub(crate) fn person_who(
    state: &State,
    given: Option<&str>,
    does: &str,
) -> Result<String, Failure> {
    match given {
        Some(name) if state.persons.contains_key(name) => Ok(name.to_owned()),
        Some(name) => Err(Failure::refused(format!(
            "{name} is not registered in this store: --person names a person it registers"
        ))),
        None => match state.persons.keys().collect::<Vec<_>>().as_slice() {
            [one] => Ok((*one).clone()),
            all => Err(Failure::refused(format!(
                "the store registers {} persons: --person names the person who {does}",
                all.len()
            ))),
        },
    }
}

/// Writes the note `asked` of a person on a paragraph of a version of any
/// claim, its statement as paragraph 0: the entry that `boom note` and the
/// page append, as boom's judge prepares it, with the person's name and no
/// signature (a-note-takes-no-touch-and-the-end-of-a-round-takes-one,
/// a-note-is-on-a-paragraph-of-any-claims-version). It waits for no key and
/// no push. A note that the log holds already appends nothing, and gives
/// the entry that holds it.
pub fn write_note(store: &mut Store, asked: &crate::act::AskedOfNote) -> Result<Written, Failure> {
    let prepared = store.read(|db| crate::act::noted(db, asked))?;
    let entry = match prepared.repeats {
        Some(seq) => seq,
        None => store.append(&prepared.signed, None, &[])?.0.seq(),
    };
    Ok(Written {
        note: prepared.note,
        person: asked.person.clone(),
        fingerprint: prepared.fingerprint,
        selected: prepared.selected,
        entry,
    })
}

// The HTML

/// Why the page writes no act where Boom's settings name no key.
const NO_ACT_KEY: &str =
    "Boom's settings name the key that signs an act: set key in them to the person's security key";

/// Why the page gives no note form where it knows no person.
const NO_WRITER: &str =
    "Boom does not know who writes here until Boom's settings name the person's key";

/// Why the page gives no note form, as a hint, where it gives none: it
/// knows no person; else nothing.
fn no_form_hint(context: &Context) -> String {
    if note_writer(context).is_some() {
        return String::new();
    }
    let why = match &context.settings {
        Some(file) => format!("{NO_WRITER}: set key in {}", file.display()),
        None => NO_WRITER.to_owned(),
    };
    format!("<p class=\"hint\">{}</p>\n", escape(&why))
}

/// The person who writes the page's notes, which no key signs: the page's
/// person.
fn note_writer(context: &Context) -> Option<&str> {
    context.person.as_deref()
}

/// Where the page's paths start and who writes its notes.
#[derive(Debug, Clone, Default)]
pub struct Context {
    /// The start of each path, `/<token>`.
    pub base: String,
    /// The person who writes the page's notes, and whose notes the bar
    /// counts and sends: the holder of the key of Boom's settings, else the
    /// one person the store registers; none where boom knows none, and the
    /// page then gives no note form and the bar no Send.
    pub person: Option<String>,
    /// How the commands of the page name the person's key, read from
    /// Boom's settings for each request.
    pub signing: Signing,
    /// The file of Boom's settings, where boom knows one.
    pub settings: Option<PathBuf>,
    /// The number of the person's notes not yet sent, which the bar
    /// gives with Send; 0 where the page knows no person.
    pub unsent: usize,
    /// The event that stopped the store's tables, where one did, which
    /// each page says at its top.
    pub stopped: Option<Stopped>,
    /// The path of the page under the base, which the bar's Send sends
    /// the browser back to.
    pub back: String,
    /// What the page shows at the place of an act made on it that the
    /// person's key signs, and of a note made on it: the words that ask
    /// for the touch, or how it ended where nothing was written, and the
    /// forms drawn again with their words.
    pub asking: Vec<touch::Asking>,
    /// The key of Boom's settings as the person knows it, where the
    /// settings name one.
    pub key: Option<touch::KeyWords>,
    /// How long the page waits for a key's touch.
    pub touch_for: Option<Duration>,
}

impl Context {
    /// The box of the act or the note made at `at`, an element of the
    /// page, where the page shows one there; else nothing.
    fn asking_at(&self, at: &str) -> String {
        self.asking
            .iter()
            .filter(|asking| asking.at == at)
            .map(|asking| asking.html.as_str())
            .collect()
    }

    /// The form at `at` drawn again with the words that the person had
    /// given it, where the page draws it so: a note form, `p<n>`, open, or
    /// a batch's form, `<shape>-<name>`, with its reason.
    fn filled_at(&self, at: &str) -> Option<&touch::Filled> {
        self.asking
            .iter()
            .rev()
            .flat_map(|asking| asking.filled.iter().rev())
            .find(|filled| filled.at == at)
    }

    /// The `<template>` of the box that the page script shows at the form
    /// of an act that it sends, while the key waits: none where the page
    /// signs no act.
    fn asking_template(&self) -> String {
        self.key
            .as_ref()
            .map(|key| {
                format!(
                    "<template class=\"asking\">{}</template>\n",
                    touch::asking("act", key, self.touch_for).trim_end()
                )
            })
            .unwrap_or_default()
    }
}

/// `text` with `&`, `<`, `>`, `"` and `'` written as entities, as the
/// judge writes a body's HTML.
pub use boom_judge::html::escape;

/// A time in Unix seconds as `YYYY-MM-DD HH:MM`, in UTC.
pub fn time_words(at: u64) -> String {
    let days = i64::try_from(at / 86_400).unwrap_or(0);
    let seconds = at % 86_400;
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        seconds / 3600,
        seconds % 3600 / 60
    )
}

fn actor_words(actor: &Actor) -> String {
    match actor {
        Actor::Person(name) => name.clone(),
        Actor::Agent { provenance } => format!("an agent ({provenance})"),
    }
}

/// A view of `boom page`: its words in the bar, and the path of its
/// first page under the token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    /// Its words in the bar.
    pub words: &'static str,
    /// The path of its first page, after `<base>`.
    pub path: &'static str,
}

/// The book: `<base>/`, `<base>/v/<outline>` and `<base>/n/<name>`.
pub const BOOK: View = View {
    words: "The book",
    path: "/",
};

/// The rules: each accepted invariant and assumption, by level.
pub const RULES: View = View {
    words: "The rules",
    path: "/rules",
};

/// The decisions: each accepted decision, by level, in the order
/// accepted.
pub const DECISIONS: View = View {
    words: "The decisions",
    path: "/decisions",
};

/// The terms: each accepted term, by repository.
pub const TERMS: View = View {
    words: "The terms",
    path: "/terms",
};

/// The claims: `<base>/claims/` and `<base>/claims/<name>[@<version>]`.
pub const CLAIMS: View = View {
    words: "The claims",
    path: "/claims/",
};

/// What waits on the person: `<base>/waiting`, each batch with its one
/// command.
pub const WAITING: View = View {
    words: "Waiting on you",
    path: "/waiting",
};

/// Each view that boom serves, in the bar's order, each in the same
/// shell. A later view adds itself here and its routes.
pub const VIEWS: &[View] = &[WAITING, BOOK, RULES, DECISIONS, TERMS, CLAIMS];

/// The number of batches that wait on a person, which the bar gives.
fn waiting_count(conn: &dyn Db) -> Result<usize, Failure> {
    Ok(crate::batch::waiting(conn, None)?.batches.len())
}

/// What the shell of a page holds besides its `<main>`.
struct Shell<'a> {
    /// The page's title.
    title: &'a str,
    /// The log's last entry.
    entry: u64,
    /// The start of each path.
    base: &'a str,
    /// The view of the page; none for the page of a search.
    view: Option<View>,
    /// The HTML of the view's sidebar; none where the view gives none.
    side: Option<String>,
    /// The words of the search, given back in its field.
    query: &'a str,
    /// The number of batches that wait on a person.
    waiting: usize,
    /// Whether the page loads boom's page script: a narrative's page, a
    /// claim's page and the view "Waiting on you" do
    /// (boom-pages-own-script-runs-on-a-narratives-page-a-claims-page-and-waiting-on-you).
    script: bool,
    /// The number of the person's notes not yet sent.
    unsent: usize,
    /// The path of the page under the base.
    back: &'a str,
    /// The event that stopped the store's tables, where one did.
    stopped: Option<&'a Stopped>,
}

/// The whole document around `main`, which starts with the words of the
/// event that stopped the store's tables, where one did: the bar with each
/// view, the search form, the count of the person's notes not yet sent with
/// Send, where there are some, and the log's entry; the control that folds
/// the sidebar and the sidebar, where the view gives one; `<main>`; Mermaid's license where
/// `main` draws a diagram; boom's page script where the page loads it;
/// and Mermaid's script where `main` draws a diagram. Each view has this
/// one shell.
fn shell(page: &Shell<'_>, main: &str) -> String {
    let base = page.base;
    let diagram = main.contains(DIAGRAM);
    let mut scripts = String::new();
    if diagram {
        let _ = writeln!(
            scripts,
            "<footer class=\"hint\">Diagrams drawn by Mermaid {MERMAID_VERSION}, under its <a href=\"{base}/{}\">license</a>.</footer>",
            license_path()
        );
    }
    if page.script {
        let _ = writeln!(
            scripts,
            "<script src=\"{base}/{PAGE_SCRIPT_PATH}\"></script>"
        );
    }
    if diagram {
        let _ = writeln!(
            scripts,
            "<script src=\"{base}/{}\"></script>",
            script_path()
        );
    }
    let views: String = VIEWS
        .iter()
        .map(|view| {
            let current = if page.view == Some(*view) {
                " aria-current=\"page\""
            } else {
                ""
            };
            let count = if *view == WAITING && page.waiting > 0 {
                format!("<span class=\"waits\">{}</span>", page.waiting)
            } else {
                String::new()
            };
            format!(
                "<a href=\"{base}{}\"{current}>{}{count}</a>",
                view.path, view.words
            )
        })
        .collect();
    // A plain form, which needs no key and no script
    // (the-person-sends-the-notes-written-outside-a-round-in-one-act).
    let send = if page.unsent > 0 {
        format!(
            "<form class=\"send\" method=\"post\" action=\"{base}/send\">\
             <input type=\"hidden\" name=\"back\" value=\"{back}\">\
             <span class=\"unsent\">{count} not yet sent</span>\
             <button type=\"submit\">Send</button></form>",
            back = escape(page.back),
            count = judge::notes_words(page.unsent),
        )
    } else {
        String::new()
    };
    let stale = page.stopped.map_or_else(String::new, stale_line);
    let (control, side) = match &page.side {
        Some(side) => (
            "<input type=\"checkbox\" id=\"contents\" class=\"fold\">\
             <label for=\"contents\" class=\"fold\">Contents</label>\n",
            format!("<nav class=\"side\" aria-label=\"Contents\">\n{side}</nav>\n"),
        ),
        None => ("", String::new()),
    };
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta name=\"referrer\" content=\"{REFERRER_POLICY}\">\n\
         <title>{title} · Boom</title>\n<style>{STYLE}</style>\n</head>\n<body>\n\
         <header class=\"bar\"><span class=\"name\">Boom</span><nav class=\"views\" aria-label=\"Views\">{views}</nav>\
         <form class=\"search\" role=\"search\" method=\"get\" action=\"{base}/search\">\
         <input type=\"search\" name=\"q\" value=\"{query}\" placeholder=\"Search the book and the claims\" aria-label=\"Search the book and the claims\">\
         <button type=\"submit\">Search</button></form>{send}\
         <span class=\"entry\">entry {entry}</span></header>\n\
         {control}<div class=\"page\">\n{side}<main>\n{stale}{main}</main>\n</div>\n{scripts}</body>\n</html>\n",
        title = escape(page.title),
        query = escape(page.query),
        entry = page.entry,
    )
}

/// The page's style: the bar, the sidebar beside the page from 60rem
/// and folded behind its control under it, one column for reading, the
/// number of each paragraph in its margin, and a box for each claim and
/// each note.
const STYLE: &str = "
:root{--ink:#1d1d1f;--soft:#5c5c66;--line:#dcdce2;--paper:#fbfbf8;--card:#fff;--claim:#eef4ff;--claim-edge:#4b6fd6;--note:#fff6e0;--note-edge:#d29a16;--done:#e9f6ec;--done-edge:#3f9a5a;--link:#2f55c4}
@media (prefers-color-scheme: dark){:root{--ink:#e9e9ee;--soft:#a4a4b0;--line:#34343c;--paper:#141418;--card:#1c1c22;--claim:#1b2236;--claim-edge:#7d9bf0;--note:#2e2716;--note-edge:#e0b13e;--done:#18291d;--done-edge:#5cc27b;--link:#8fa9f5}}
*{box-sizing:border-box}
body{margin:0;background:var(--paper);color:var(--ink);font:17px/1.6 ui-serif,Georgia,'Iowan Old Style',serif}
a{color:var(--link)}
code,pre,.mono{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:.86em}
pre{background:var(--card);border:1px solid var(--line);border-radius:6px;padding:.7rem .9rem;overflow-x:auto}
.bar{display:flex;flex-wrap:wrap;align-items:center;gap:.5rem 1.2rem;padding:.6rem 1rem;border-bottom:1px solid var(--line);font:13px/1.4 system-ui,sans-serif;color:var(--soft)}
.bar .name{font-weight:700;color:var(--ink)}
.bar .views{display:flex;flex-wrap:wrap;gap:.2rem 1rem}
.bar .views a{white-space:nowrap}
.bar .views a{color:var(--soft);text-decoration:none;font-weight:600;padding:.15rem 0;border-bottom:2px solid transparent}
.bar .views a[aria-current]{color:var(--ink);border-bottom-color:var(--claim-edge)}
.bar .send{display:flex;align-items:center;gap:.4rem}
.bar .send .unsent{color:var(--ink);font-weight:600}
.bar .entry{margin-left:auto}
.bar form{display:flex;gap:.4rem;order:3;flex:1 1 100%}
.bar input[type=search]{flex:1;min-width:0;font:14px/1.4 system-ui,sans-serif;padding:.3rem .55rem;border:1px solid var(--line);border-radius:6px;background:var(--card);color:var(--ink)}
.bar button{font:600 13px system-ui,sans-serif;padding:.3rem .7rem;border:1px solid var(--line);border-radius:6px;background:var(--card);color:var(--ink);cursor:pointer}
input.fold{position:absolute;opacity:0;width:1px;height:1px}
label.fold{display:inline-block;margin:.7rem 1rem 0;padding:.25rem .7rem;border:1px solid var(--line);border-radius:6px;background:var(--card);font:600 13px/1.4 system-ui,sans-serif;color:var(--ink);cursor:pointer}
label.fold::before{content:'☰ '}
input.fold:focus-visible+label.fold{outline:2px solid var(--link);outline-offset:2px}
nav.side{display:none;padding:.8rem 1rem 1.2rem;border-bottom:1px solid var(--line);font:14px/1.45 system-ui,sans-serif}
input.fold:checked~.page>nav.side{display:block}
nav.side .book-title{display:block;font-weight:700;color:var(--ink);text-decoration:none;margin:0 0 .6rem}
nav.side .part{margin:1rem 0 .3rem;font-size:12px;font-weight:700;letter-spacing:.02em;text-transform:uppercase;color:var(--soft)}
nav.side .chapter{margin:.7rem 0 .2rem;font-weight:600;color:var(--ink)}
nav.side .section{margin:.5rem 0 .15rem .7rem;font-size:13px;color:var(--soft)}
nav.side ul{list-style:none;margin:0;padding:0}
nav.side li{margin:0}
nav.side li a{display:block;padding:.2rem .5rem;border-radius:5px;color:var(--ink);text-decoration:none}
nav.side .in li a,nav.side li.in>a{padding-left:1.2rem}
nav.side li a:hover{background:var(--card)}
nav.side li a[aria-current]{background:var(--claim);box-shadow:inset 3px 0 0 var(--claim-edge);font-weight:600}
nav.side .unheld{display:block;font-size:11px}
nav.side p.heading{margin:.5rem 0 .1rem;font:600 12px/1.4 system-ui,sans-serif;color:var(--soft)}
nav.side li a .n{float:right;margin-left:.5rem;color:var(--soft);font-size:12px}
main{max-width:46rem;margin:0 auto;padding:1.5rem 1rem 4rem;min-width:0}
@media (min-width:60rem){
.bar{flex-wrap:nowrap}
.bar form{order:0;flex:0 1 24rem;margin-left:auto}
.bar .entry{margin-left:0}
input.fold,label.fold{display:none}
.page{display:grid;grid-template-columns:17rem minmax(0,1fr);align-items:start}
nav.side{display:block;position:sticky;top:0;max-height:100vh;overflow-y:auto;border-bottom:0;border-right:1px solid var(--line);padding:1.2rem 1rem 2rem}
}
h1{font:600 2rem/1.2 system-ui,sans-serif;margin:.4rem 0 .6rem}
h2{font:600 1.05rem/1.3 system-ui,sans-serif;margin:2.2rem 0 .6rem;padding-top:1rem;border-top:1px solid var(--line)}
.meta,.versions,.hint{font:13px/1.55 system-ui,sans-serif;color:var(--soft)}
.versions{margin:.4rem 0 1.4rem}
.versions .here{font-weight:600;color:var(--ink)}
.status{display:inline-block;padding:0 .4rem;border-radius:4px;border:1px solid var(--line);font:12px/1.5 system-ui,sans-serif}
.p{position:relative;padding:.1rem 0 .1rem 3rem;border-radius:6px;scroll-margin-top:1rem}
.p:target{background:var(--card);box-shadow:0 0 0 1px var(--line)}
.p>.n{position:absolute;left:0;top:.35rem;width:2.5rem;text-align:right;font:12px/1.6 system-ui,sans-serif;color:var(--soft);text-decoration:none}
.p>.text{overflow-x:auto}
.p>.text>:first-child{margin-top:.3rem}
.p>.text>:last-child{margin-bottom:.3rem}
details.write{font:13px/1.4 system-ui,sans-serif;margin:0 0 .6rem}
details.write>summary{cursor:pointer;color:var(--soft);list-style:none;display:inline-block}
details.write>summary::before{content:'+ note'}
details.write[open]>summary::before{content:'− note'}
details.write textarea,details.write input[type=text]{display:block;box-sizing:border-box;width:100%;margin:.4rem 0;font:15px/1.5 system-ui,sans-serif;padding:.5rem;border:1px solid var(--line);border-radius:6px;background:var(--card);color:var(--ink)}
details.write textarea{min-height:5rem}
details.write label{display:block;margin:.5rem 0 0;font-weight:600;color:var(--ink)}
.hint.touch{margin-left:.4rem;font:12px/1.5 system-ui,sans-serif;color:var(--soft)}
details.write :disabled,form.round :disabled{opacity:.55;cursor:default}
.title{border-radius:6px;scroll-margin-top:1rem}
.title:target{background:var(--card);box-shadow:0 0 0 1px var(--line)}
.quote mark{background:var(--note);color:var(--ink);border-radius:3px;padding:0 .1rem}
details.write button{font:600 13px system-ui,sans-serif;padding:.35rem .8rem;border-radius:6px;border:1px solid var(--note-edge);background:var(--note);color:var(--ink);cursor:pointer}
.box{margin:.4rem 0 .9rem;padding:.55rem .8rem;border-left:3px solid;border-radius:0 6px 6px 0;font:14px/1.5 system-ui,sans-serif}
.box .head{font-size:12px;color:var(--soft);margin-bottom:.2rem}
.box p{margin:.2rem 0}
.claim{background:var(--claim);border-color:var(--claim-edge)}
.claim details>summary{cursor:pointer;color:var(--soft);font-size:12px}
.note{background:var(--note);border-color:var(--note-edge)}
.note.answered{background:var(--done);border-color:var(--done-edge)}
.stale{margin:0 0 1rem;padding:.55rem .8rem;border-left:3px solid #b4452c;border-radius:0 6px 6px 0;background:var(--note);font:14px/1.5 system-ui,sans-serif}
.asking{background:var(--note);border-color:var(--note-edge)}
.asking.ended{border-color:#b4452c}
.asking textarea{width:100%;min-height:3rem;margin:.3rem 0}
.asking code{overflow-wrap:anywhere}
.late{color:#b4452c}
.leaving p{margin:.6rem 0 0}
.leaving .why{opacity:.8}
ul.list{list-style:none;padding:0}
ul.list li{padding:.6rem 0;border-bottom:1px solid var(--line)}
ul.list .title{font:600 1.05rem system-ui,sans-serif}
.unheld{color:#b4452c;font:12px/1.5 system-ui,sans-serif}
h3{font:600 .98rem/1.3 system-ui,sans-serif;margin:1.6rem 0 .3rem}
h4{font:600 .9rem/1.3 system-ui,sans-serif;margin:1.2rem 0 .2rem;color:var(--soft)}
h3.heading,h4.heading,h5.heading{font:italic 600 .9rem/1.3 system-ui,sans-serif;margin:1.1rem 0 .2rem;color:var(--soft)}
ul.list.rest{margin-top:1.6rem}
nav.book{display:flex;justify-content:space-between;gap:1rem;margin:2.4rem 0 0;padding-top:1rem;border-top:1px solid var(--line);font:13px/1.5 system-ui,sans-serif}
.quote{border-left:2px solid var(--line);padding-left:.6rem;color:var(--soft)}
.found .quote{margin:.3rem 0 0;font:14px/1.5 system-ui,sans-serif;display:-webkit-box;-webkit-line-clamp:3;-webkit-box-orient:vertical;overflow:hidden}
.box .head a{color:inherit}
form.filters{display:flex;flex-wrap:wrap;gap:.5rem .8rem;align-items:end;margin:1rem 0;padding:.7rem .8rem;border:1px solid var(--line);border-radius:8px;background:var(--card);font:13px/1.4 system-ui,sans-serif;color:var(--soft)}
form.filters label{display:flex;flex-direction:column;gap:.2rem}
form.filters select,form.filters input{font:14px/1.3 system-ui,sans-serif;padding:.25rem .4rem;border:1px solid var(--line);border-radius:5px;background:var(--paper);color:var(--ink)}
form.filters button{font:600 13px system-ui,sans-serif;padding:.35rem .8rem;border:1px solid var(--claim-edge);border-radius:6px;background:var(--claim);color:var(--ink);cursor:pointer}
.count{display:inline-block;min-width:1.4rem;margin-left:.3rem;padding:0 .35rem;border-radius:9px;background:var(--card);border:1px solid var(--line);font-size:11px;text-align:center;color:var(--soft)}
.item{margin:.5rem 0 .8rem;padding:.55rem .8rem;border-left:3px solid var(--claim-edge);border-radius:0 6px 6px 0;background:var(--claim);font:14px/1.5 system-ui,sans-serif}
.item p{margin:.2rem 0}
.item details>summary{cursor:pointer;color:var(--soft);font-size:12px}
.item.proposed,.waiting.frame{background:transparent;border:1.5px dashed var(--note-edge);border-radius:6px}
.mark{display:inline-block;padding:0 .4rem;border-radius:4px;background:var(--note);border:1px solid var(--note-edge);font:600 11px/1.6 system-ui,sans-serif;text-transform:uppercase;letter-spacing:.03em;color:var(--ink)}
.waiting.frame{padding:.6rem .9rem;margin:1rem 0;font:14px/1.5 system-ui,sans-serif}
section.waiting{margin:1.4rem 0 2rem;padding:.2rem 1rem 1rem;border:1px solid var(--note-edge);border-radius:8px;background:color-mix(in srgb,var(--note) 45%,transparent)}
section.waiting h2{border-top:0;margin-top:.8rem}
pre.command{margin:.4rem 0;font-size:12.5px;white-space:pre-wrap;word-break:break-all}
h3.group{font-size:.9rem;color:var(--soft)}
ul.edges{padding-left:1.1rem;font:14px/1.55 system-ui,sans-serif}
ul.edges li{margin:.3rem 0}
ul.edges li.note-of{list-style:none}
details.history>summary{cursor:pointer;list-style:none}
details.history>summary h2{display:inline-block}
.meta.globs{margin-top:-.1rem}
.p table,.box table{border-collapse:collapse;margin:.5rem 0;font:15px/1.45 system-ui,sans-serif}
.p th,.p td,.box th,.box td{border:1px solid var(--line);padding:.35rem .7rem;text-align:left;vertical-align:top}
.p th,.box th{background:var(--card);font-weight:600}
pre.mermaid{background:#fff;color:#1d1d1f;border-color:#dcdce2}
pre.mermaid[data-processed]{font:inherit;text-align:center}
pre.mermaid svg{max-width:100%;height:auto}
button.figures{position:sticky;top:.6rem;z-index:1;display:block;margin:0 0 .6rem auto;padding:.3rem .8rem;border:1px solid var(--line);border-radius:6px;background:var(--card);color:var(--ink);font:600 13px/1.4 system-ui,sans-serif;cursor:pointer;box-shadow:0 1px 4px rgba(0,0,0,.12)}
button.figures[hidden]{display:none}
.figure{cursor:zoom-in}
dialog.viewer{position:fixed;inset:0;width:100%;height:100%;max-width:none;max-height:none;margin:0;padding:0;border:0;background:var(--paper);color:var(--ink);overflow:hidden}
dialog.viewer[open]{display:flex;flex-direction:column}
dialog.viewer::backdrop{background:var(--paper)}
.viewer .stage{flex:1;min-height:0;display:flex;align-items:center;justify-content:center;padding:3.2rem 1rem 1rem}
.viewer .copy{display:block;margin:0;padding:0;border:0;border-radius:4px;max-width:100%;max-height:100%}
.viewer img.copy{object-fit:contain}
.viewer pre.copy{background:#fff;color:#1d1d1f;overflow:hidden}
.viewer pre.copy:not([data-processed]){padding:1rem;overflow:auto}
.viewer pre.copy svg{display:block}
.viewer button{min-width:2.6rem;padding:.45rem .7rem;border:1px solid var(--line);border-radius:6px;background:var(--card);color:var(--ink);font:600 15px/1 system-ui,sans-serif;cursor:pointer}
.viewer .close{position:absolute;top:.6rem;right:.6rem}
dialog.viewer{touch-action:pinch-zoom}
.viewer .controls{display:flex;justify-content:center;align-items:center;gap:1rem;padding:.6rem 1rem 1rem;font:600 14px/1.4 system-ui,sans-serif;color:var(--soft)}
.viewer .place{min-width:5.5rem;text-align:center;font-variant-numeric:tabular-nums}
.viewer button[aria-disabled=true]{opacity:.4;cursor:default}
footer.hint{max-width:46rem;margin:0 auto;padding:0 1rem 2rem}
.bar .views .waits{display:inline-block;margin-left:.3rem;padding:0 .35rem;border-radius:9px;background:var(--note-edge);color:#fff;font-size:11px}
.how,.total{margin:.4rem 0 1rem;padding:.6rem .8rem;border-radius:6px;border:1px solid var(--line);background:var(--card);font:14px/1.5 system-ui,sans-serif}
.how p{margin:0}.how ul{margin:.3rem 0 0;padding-left:1.2rem}
.total{background:var(--done);border-color:var(--done-edge)}
section.wait{margin:1rem 0;padding:.9rem 1rem;border:1.5px dashed var(--claim-edge);border-radius:8px;background:var(--card);scroll-margin-top:1rem}
section.wait.ruling{border-color:var(--note-edge)}
section.wait.revision{border-color:var(--soft)}
section.wait .hd{margin:0;font:13px/1.4 system-ui,sans-serif;color:var(--soft)}
.shape{display:inline-block;margin-right:.4rem;padding:0 .4rem;border-radius:4px;font:700 11px/1.6 system-ui,sans-serif;letter-spacing:.06em;text-transform:uppercase;color:#fff;background:var(--claim-edge)}
.ruling .shape{background:var(--note-edge)}
.revision .shape{background:var(--soft)}
section.wait h3{margin:.35rem 0 .2rem;font:600 1.15rem/1.3 system-ui,sans-serif}
section.wait p{margin:.25rem 0}
section.wait .counts{font:600 14px/1.5 system-ui,sans-serif}
section.wait .read{font:14px/1.5 system-ui,sans-serif}
.cmdl{font:12px/1.4 system-ui,sans-serif;color:var(--soft);margin-top:.5rem}
label.pick{display:inline-block;margin-top:.3rem;font:600 13px/1.4 system-ui,sans-serif;cursor:pointer}
form.pick,p.pick{margin:.6rem 0;font:14px/1.5 system-ui,sans-serif}
form.pick p{margin:0}
.total p{margin:0}.total pre.command{margin:.35rem 0}
details.takes{font:14px/1.5 system-ui,sans-serif;margin:.3rem 0}
details.takes>summary{cursor:pointer;color:var(--soft);font-size:13px}
.diff p{margin:.15rem 0;padding:.2rem .5rem;border-radius:4px}
.diff .o{background:color-mix(in srgb,#b4452c 12%,transparent)}
.diff .w{background:var(--claim)}
";

/// The binding of a version in words.
fn binds(version: &Version) -> String {
    crate::context::binds_words(&version.repositories, &version.contexts)
}

/// The page of the version `version` of the narrative `name`, or of its
/// newest where none is given, from the views on `conn`.
pub fn narrative_page(
    conn: &dyn Db,
    name: &str,
    version: Option<&str>,
    context: &Context,
) -> Result<String, Failure> {
    let first = store::load_state_for(conn, &Scope::names([name]))?;
    let claim = narrative_claim(&first, name)?;
    let shown = match version {
        Some(version) => claim.version(version).ok_or_else(|| {
            Failure::refused(format!("the narrative {name} has no version {version}"))
        })?,
        None => claim
            .versions
            .last()
            .ok_or_else(|| Failure::not_run(format!("the narrative {name} has no version")))?,
    };
    // The claims it includes are read with it.
    let names = std::iter::once(name.to_owned()).chain(
        shown
            .proposal
            .includes
            .iter()
            .filter_map(|edge| edge.split_once('@'))
            .map(|(name, _)| name.to_owned()),
    );
    let state = store::load_state_for(conn, &Scope::names(names))?;
    let claim = narrative_claim(&state, name)?;
    let (entry, _) = store::head_entry(conn)?;
    let version = shown.proposal.version.clone();
    let shown = claim.version(&version).expect("the version was found");
    let base = &context.base;
    // The paragraphs and the claims after each, as the judge gives them
    // (booms-judge-crate-gives-the-page-of-a-version-of-any-claim).
    let page = boom_judge::page::page(conn, name, &version, &format!("{base}/{IMAGES}"))?
        .ok_or_else(|| {
            Failure::refused(format!("the narrative {name} has no version {version}"))
        })?;
    let at = format!("{name}@{version}");
    let mut main = String::new();

    // The head: the title, the version, its status, its proposer, its
    // base, what it binds, and each version as a link. The title is the
    // statement, paragraph 0, with its form and the notes that the
    // judge's page gives on it
    // (a-note-is-on-a-paragraph-of-any-claims-version).
    let action = format!("{base}/n/{at}/note");
    let _ = write!(
        main,
        "<section class=\"title\" id=\"p0\"><h1>{}</h1>",
        escape(&shown.proposal.statement)
    );
    if let Some(person) = note_writer(context) {
        main.push_str(&note_form(&action, 0, person, context));
    }
    for paragraph in page
        .paragraphs
        .iter()
        .filter(|paragraph| paragraph.number == 0)
    {
        for note in &paragraph.notes {
            main.push_str(&note_box(note, None));
        }
    }
    main.push_str("</section>\n");
    let _ = write!(
        main,
        "<p class=\"meta\">narrative <code>{}</code> · <span class=\"status\">{}</span> · proposed by {}",
        escape(&at),
        shown.status.as_str(),
        escape(&actor_words(&shown.proposer)),
    );
    if let Some(by) = &shown.decided_by {
        let act = shown.decided_word();
        let _ = write!(main, " · {act} by {}", escape(by));
    }
    if let Some(amended) = &shown.proposal.base {
        let _ = write!(
            main,
            " · amends <a href=\"{base}/n/{name}@{amended}\">{amended}</a>"
        );
    }
    let _ = writeln!(main, " · binds {}</p>", escape(&binds(shown)));
    let deprecated = store::deprecations(conn)?;
    main.push_str(&deprecated_html(
        deprecated.get(&(claim.name.clone(), shown.proposal.version.clone())),
    ));
    main.push_str(&made_in::made_in_html(base, shown));
    // The Figures control goes here, once the page is written and holds
    // a figure.
    let control_at = main.len();
    main.push_str("<p class=\"versions\">versions: ");
    let links: Vec<String> = claim
        .versions
        .iter()
        .rev()
        .map(|other| {
            let v = &other.proposal.version;
            let here = if *v == version { " class=\"here\"" } else { "" };
            format!(
                "<a{here} href=\"{base}/n/{name}@{v}\">{v}</a> {}",
                other.status.as_str()
            )
        })
        .collect();
    main.push_str(&links.join(" · "));
    main.push_str("</p>\n");
    main.push_str(&no_form_hint(context));

    main.push_str("<article>\n");
    // The statement, paragraph 0, is the page's title.
    for paragraph in page
        .paragraphs
        .iter()
        .filter(|paragraph| paragraph.number > 0)
    {
        let n = paragraph.number;
        let _ = write!(
            main,
            "<section class=\"p\" id=\"p{n}\"><a class=\"n\" href=\"#p{n}\">¶{n}</a><div class=\"text\">{}</div>",
            paragraph.html
        );
        if let Some(person) = note_writer(context) {
            main.push_str(&note_form(&action, n, person, context));
        }
        for included in &paragraph.claims {
            main.push_str(&claim_box(
                conn,
                base,
                &state,
                &included.claim,
                &included.version,
            )?);
        }
        for note in &paragraph.notes {
            main.push_str(&note_box(note, None));
        }
        main.push_str("</section>\n");
    }
    main.push_str("</article>\n");

    // The end: the claims no paragraph names, the notes of the earlier
    // versions, and the command line of the accept.
    if !page.unnamed.is_empty() {
        main.push_str("<h2>Claims it includes that no paragraph names</h2>\n");
        for included in &page.unnamed {
            main.push_str(&claim_box(
                conn,
                base,
                &state,
                &included.claim,
                &included.version,
            )?);
        }
    }
    if !page.others.is_empty() {
        main.push_str("<h2>Notes on the other versions, and their answers</h2>\n");
        for other in &page.others {
            main.push_str(&note_box(&other.shown, Some(&other.paragraph_words)));
        }
    }
    if shown.status == judge::Status::Proposed {
        // What its accept takes: the narrative and each proposed version
        // it includes, or the closed versions that refuse it
        // (the-accept-of-a-narrative-accepts-the-claims-it-includes).
        let takes = crate::batch::of_narrative(&state, name, shown);
        // The judge's own check, as the accept of the person would be
        // judged: the page gives only a command that the accept takes.
        let refusal =
            crate::batch::refusal_on(conn, context.signing.person().unwrap_or_default(), &takes)?;
        main.push_str("<h2>To accept</h2>\n");
        // The batch of its own that this version heads, where it heads one.
        let waiting = crate::batch::waiting(conn, context.signing.person())?;
        let own = waiting.batches.iter().find(|batch| {
            matches!(
                batch.shape,
                crate::batch::Shape::Narrative | crate::batch::Shape::Ruling
            ) && batch.head.name == name
                && batch.head.version == shown.proposal.version
        });
        // Before the first command that accepts it, as on the view "Waiting
        // on you" and a context's own page: the accept takes each context
        // that the narrative includes.
        if let Some(batch) = own {
            main.push_str(&waiting::lighter_tiers_html(conn, batch, base)?);
        }
        if let Some(why) = refusal {
            let _ = writeln!(
                main,
                "<p class=\"unheld\">Boom refuses its accept: {}.</p>",
                escape(&why)
            );
        } else {
            let _ = writeln!(
                main,
                "<p class=\"hint\">In your terminal, with your key:</p>\n<pre>{}</pre>\n<p class=\"hint\">This accept takes {} in one entry:</p>\n<ul class=\"edges takes\">",
                escape(&format!("boom accept {at}{}", context.signing.key_words())),
                if takes.versions.len() == 1 {
                    "1 version".to_owned()
                } else {
                    format!("{} versions", takes.versions.len())
                }
            );
            for named in &takes.versions {
                // The claims that it takes out of force, beside it.
                let leaving =
                    crate::batch::leaving(&state, [(named.name.as_str(), named.version.as_str())]);
                let _ = writeln!(
                    main,
                    "<li>{} <code>{}</code>{}</li>",
                    named.kind.as_str(),
                    escape(&named.target()),
                    leaving_html(&leaving, &takes_words(leaving.len()), true, base)
                );
            }
            main.push_str("</ul>\n");
        }
        // The acts that end the round on the batch of its own that this
        // version heads, as the view "Waiting on you" gives them, or the
        // link to the elaboration that it waits with.
        main.push_str(&made_in::batch_link_html(
            base,
            &waiting.batches,
            name,
            &version,
        ));
        if let Some(batch) = own {
            let _ = writeln!(
                main,
                "<div id=\"{}\">{}</div>",
                escape(&waiting::anchor(batch)),
                waiting::acts_html(batch, &waiting, context)
            );
            // The box that the page script shows at the acts' form, which
            // the page gives where Boom's settings name the key.
            if matches!(context.signing, Signing::Settings { .. }) {
                main.push_str(&context.asking_template());
            }
        }
    }
    let (_, book) = book_of(conn, None)?;
    main.push_str(&neighbors(&book, name, base));
    if main.contains(DIAGRAM) || main.contains(IMAGE) {
        main.insert_str(control_at, FIGURES);
    }
    let page = Shell {
        title: &shown.proposal.statement,
        entry,
        base,
        view: Some(BOOK),
        side: Some(book_side(&book, base, BOOK.path, Some(name))),
        query: "",
        waiting: waiting_count(conn)?,
        script: true,
        unsent: context.unsent,
        stopped: context.stopped.as_ref(),
        back: &context.back,
    };
    Ok(shell(&page, &main))
}

/// The links of a narrative that the design book gives: to the book, and
/// to the narratives before it and after it in the book's order; nothing
/// for a narrative that the book does not give.
fn neighbors(book: &Book, name: &str, base: &str) -> String {
    let order = book.order();
    let Some(at) = order.iter().position(|entry| entry.narrative == name) else {
        return String::new();
    };
    let link = |entry: &crate::view::Entry, rel: &str, words: &str| {
        format!(
            "<a rel=\"{rel}\" href=\"{base}/n/{}\">{words} {}</a>",
            escape(&entry.narrative),
            escape(&entry.title)
        )
    };
    let before = at
        .checked_sub(1)
        .and_then(|before| order.get(before))
        .map(|entry| link(entry, "prev", "←"))
        .unwrap_or_default();
    let after = order
        .get(at + 1)
        .map(|entry| link(entry, "next", "→"))
        .unwrap_or_default();
    format!(
        "<nav class=\"book\"><span>{before}</span><a rel=\"contents\" href=\"{base}/\">the design book</a><span>{after}</span></nav>\n"
    )
}

/// The design book of the store at the log's last entry, from the
/// outline `outline`, or from the outline of the view `book` where none
/// is named, computed once for a request.
fn book_of(conn: &dyn Db, outline: Option<&str>) -> Result<(State, Book), Failure> {
    let state = store::view_state(conn)?;
    if let Some(name) = outline {
        outline_claim(&state, name)?;
    }
    // The judge's book: the design book as the store's table keeps it, or
    // the view of another outline, computed for the request
    // (booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch).
    let book = crate::view::book_of(conn, outline)?.ok_or_else(|| {
        Failure::not_run(format!(
            "the tables hold no outline {}",
            outline.unwrap_or_default()
        ))
    })?;
    Ok((state, book))
}

/// The book's contents in the sidebar: its title, Part I with its
/// narratives and a section for each of its contexts, then Part II with
/// a chapter for each repository and a section for each of its
/// contexts. Each narrative is a link to its page with its title, in the
/// book's order, under its heading; `current` has `aria-current="page"`,
/// and each narrative that stands last in its level is marked.
fn book_side(book: &Book, base: &str, home: &str, current: Option<&str>) -> String {
    let entries = |html: &mut String, entries: &[crate::view::Entry], class: &str| {
        if entries.is_empty() {
            return;
        }
        for (heading, group) in crate::view::by_heading(entries) {
            if let Some(title) = heading {
                let _ = writeln!(html, "<p class=\"heading\">{}</p>", escape(title));
            }
            let _ = writeln!(html, "<ul{class}>");
            for entry in group {
                let here = if current == Some(entry.narrative.as_str()) {
                    " aria-current=\"page\""
                } else {
                    ""
                };
                let unheld = entry.mark().map_or_else(String::new, |mark| {
                    format!("<span class=\"unheld\">{}</span>", escape(&mark))
                });
                let _ = writeln!(
                    html,
                    "<li><a href=\"{base}/n/{}\"{here}>{}{unheld}</a></li>",
                    escape(&entry.narrative),
                    escape(&entry.title)
                );
            }
            html.push_str("</ul>\n");
        }
    };
    let title = book
        .outline
        .as_ref()
        .map_or("The design book", |head| head.title.as_str());
    let mut html = format!(
        "<a class=\"book-title\" href=\"{base}{home}\">{}</a>\n",
        escape(title)
    );
    let _ = writeln!(html, "<p class=\"part\">{}</p>", crate::view::PART_I);
    entries(&mut html, &book.system.narratives, "");
    for section in &book.system.sections {
        let _ = writeln!(
            html,
            "<p class=\"section\">{}</p>",
            escape(&section.context)
        );
        entries(&mut html, &section.narratives, " class=\"in\"");
    }
    let _ = writeln!(html, "<p class=\"part\">{}</p>", crate::view::PART_II);
    for chapter in &book.repositories {
        let _ = writeln!(
            html,
            "<p class=\"chapter\">{}</p>",
            escape(&chapter.repository)
        );
        entries(&mut html, &chapter.narratives, "");
        for section in &chapter.sections {
            let _ = writeln!(
                html,
                "<p class=\"section\">{}</p>",
                escape(&section.context)
            );
            entries(&mut html, &section.narratives, " class=\"in\"");
        }
    }
    html
}

/// The claim `name` of `state`, a narrative.
fn narrative_claim<'a>(state: &'a State, name: &str) -> Result<&'a Claim, Failure> {
    let claim = state
        .named(name)
        .into_iter()
        .next()
        .ok_or_else(|| Failure::refused(format!("no claim has the name {name}")))?;
    if claim.kind != Kind::Narrative {
        return Err(Failure::refused(format!(
            "boom page gives a narrative: {name} is {} {}",
            crate::claim::article(claim.kind),
            claim.kind.as_str()
        )));
    }
    Ok(claim)
}

fn body_text(conn: &dyn Db, fingerprint: Option<&str>) -> Result<String, Failure> {
    let Some(fingerprint) = fingerprint else {
        return Ok(String::new());
    };
    String::from_utf8(store::blob(conn, fingerprint)?)
        .map_err(|_| Failure::not_run(format!("the blob {fingerprint} is not text")))
}

/// How the page says that an accept takes `count` claims out of force.
fn takes_words(count: usize) -> String {
    format!(
        "This accept takes {} out of force:",
        if count == 1 {
            "1 claim".to_owned()
        } else {
            format!("{count} claims")
        }
    )
}

/// The mark of a link that is out of date, after a dot: the version of
/// the claim accepted now, or the version that superseded a claim that
/// left force; nothing for any other link.
fn late_html(link: &store::Link) -> String {
    let Some(why) = link.why() else {
        return String::new();
    };
    let words = match (&link.accepted, &link.superseded_by) {
        (Some(now), _) => format!("accepted now {now}"),
        (None, Some(by)) => format!("superseded by {by}"),
        (None, None) => why,
    };
    format!(
        " · <span class=\"late\">out of date: {}</span>",
        escape(&words)
    )
}

/// Who deprecated the version that a page gives, when and why; nothing
/// where nobody did.
fn deprecated_html(act: Option<&store::Deprecation>) -> String {
    let Some(act) = act else {
        return String::new();
    };
    format!(
        "<p class=\"meta deprecated\">deprecated by {} on {} in entry {} · why: {}</p>\n",
        escape(&act.by),
        &time_words(act.at)[..10],
        act.entry,
        escape(&act.reason)
    )
}

/// Each claim that an accept takes out of force, as a link to the version
/// that leaves it, with its statement, its reason and, where `beside` is
/// not set, the version that supersedes it, under the words `said`;
/// nothing where none leaves it.
fn leaving_html(leaving: &[crate::batch::Leaving], said: &str, beside: bool, base: &str) -> String {
    if leaving.is_empty() {
        return String::new();
    }
    let mut html = format!(
        "<div class=\"leaving\"><p>{}</p>\n<ul class=\"edges\">\n",
        escape(said)
    );
    for left in leaving {
        let _ = write!(
            html,
            "<li>{} <a href=\"{base}/claims/{at}\"><code>{at}</code></a>",
            left.kind.as_str(),
            at = escape(&left.target()),
        );
        if !beside {
            let _ = write!(
                html,
                ", superseded by <code>{by}</code>",
                by = escape(&left.by)
            );
        }
        let _ = write!(html, "<br>{}", escape(&left.statement));
        if let Some(reason) = &left.reason {
            let _ = write!(
                html,
                "<br><span class=\"why\">Why: {}</span>",
                escape(reason)
            );
        }
        html.push_str("</li>\n");
    }
    html.push_str("</ul></div>\n");
    html
}

/// The box of an included claim: its kind, `<name>@<version>` as a link
/// to its page in the claims view at the version meant, its status, its
/// statement and its body, marked out of date as [`store::link`] says.
fn claim_box(
    conn: &dyn Db,
    base: &str,
    state: &State,
    name: &str,
    meant: &str,
) -> Result<String, Failure> {
    let Some((claim, version)) = state
        .holding(name, meant)
        .and_then(|claim| Some((claim, claim.version(meant)?)))
    else {
        return Ok(format!(
            "<div class=\"box claim\"><div class=\"head\">{}@{} is not in the store</div></div>\n",
            escape(name),
            escape(meant)
        ));
    };
    let mut html = format!(
        "<div class=\"box claim\"><div class=\"head\">{} <a href=\"{base}/claims/{at}\"><code>{at}</code></a> · {}",
        claim.kind.as_str(),
        version.status.as_str(),
        at = format!("{}@{}", escape(name), escape(meant)),
    );
    html.push_str(&late_html(&store::link(conn, name, meant)?));
    let _ = write!(html, "</div><p>{}</p>", escape(&version.proposal.statement));
    if version.proposal.body.is_some() {
        let body = body_text(conn, version.proposal.body.as_deref())?;
        let _ = write!(
            html,
            "<details><summary>details</summary>{}</details>",
            markdown(&body)
        );
    }
    html.push_str("</div>\n");
    Ok(html)
}

/// The box of a note as the judge shows it: its name, its person, its
/// time, its words, and `open` or its answer; for a note on another
/// version, its version, its paragraph and that paragraph's words.
fn note_box(shown: &Shown, paragraph: Option<&str>) -> String {
    let note = &shown.note;
    let class = if shown.open() {
        "box note"
    } else {
        "box note answered"
    };
    let mut html = format!(
        "<div class=\"{class}\" id=\"note-{}\"><div class=\"head\">note {} · {} · {}",
        note.name,
        note.name,
        escape(&note.person),
        time_words(note.at)
    );
    if paragraph.is_some() {
        let _ = write!(html, " · on ¶{} of {}", note.paragraph, note.version);
    }
    match &shown.answer {
        Some(_) => html.push_str(" · answered</div>"),
        None => html.push_str(" · open</div>"),
    }
    // The words it is on: the words selected in its paragraph, marked
    // between the words before and after them, or else, for a note of an
    // earlier version, its paragraph's words.
    if let Some(selected) = &note.selected {
        let _ = write!(
            html,
            "<p class=\"quote\">…{}<mark>{}</mark>{}…</p>",
            escape(&selected.before),
            escape(&selected.words),
            escape(&selected.after)
        );
    } else if let Some(words) = paragraph {
        let _ = write!(html, "<p class=\"quote\">{}</p>", escape(words));
    }
    let _ = write!(html, "<p>{}</p>", escape(&note.words).replace('\n', "<br>"));
    if let Some(answer) = &shown.answer {
        let _ = write!(
            html,
            "<p><strong>answered by {}:</strong> {}</p>",
            answer.version,
            escape(&answer.words)
        );
    }
    html.push_str("</div>\n");
    html
}

/// The form that sends `person`'s note on paragraph `n` to `action`:
/// one box, the note, with its label, on the whole paragraph
/// (a-note-on-the-page-is-on-a-whole-paragraph,
/// each-field-says-what-it-takes-in-the-persons-words), which no key signs
/// (a-note-takes-no-touch-and-the-end-of-a-round-takes-one). It follows the
/// box of a note made there that was not written, and is drawn open with
/// the words that the person had given it, where the page keeps them
/// (no-page-loses-what-a-person-has-typed).
fn note_form(action: &str, n: u64, person: &str, context: &Context) -> String {
    let at = format!("p{n}");
    let (open, words, button) = match context.filled_at(&at) {
        Some(filled) => (
            " open",
            filled.words.as_str(),
            if filled.again {
                "Try again"
            } else {
                "Send note"
            },
        ),
        None => ("", "", "Send note"),
    };
    format!(
        "{asking}<details class=\"write\"{open}><summary title=\"Write a note on ¶{n} as {person}\"></summary>\
         <form method=\"post\" action=\"{action}\" data-at=\"{at}\">\
         <input type=\"hidden\" name=\"paragraph\" value=\"{n}\">\
         <label for=\"note-{n}\">Your note on ¶{n}</label>\
         <textarea id=\"note-{n}\" name=\"words\" required>{words}</textarea>\
         <button type=\"submit\">{button}</button>\
         </form></details>",
        asking = context.asking_at(&at),
        action = escape(action),
        person = escape(person),
        words = escape(words),
    )
}

/// The count of open notes in words.
fn open_words(open: usize) -> String {
    match open {
        0 => "no open note".to_owned(),
        1 => "1 open note".to_owned(),
        n => format!("{n} open notes"),
    }
}

/// The entries of a level of the book, each a link to its narrative's
/// page with its title, `<name>@<version>`, status, open notes and mark.
/// Each heading of the level that holds one is a heading of the page, of
/// the rank `rank`.
fn entries_html(entries: &[crate::view::Entry], base: &str, rank: u8) -> String {
    let mut html = String::new();
    let mut under = false;
    for (heading, group) in crate::view::by_heading(entries) {
        if let Some(title) = heading {
            let _ = writeln!(
                html,
                "<h{rank} class=\"heading\">{}</h{rank}>",
                escape(title)
            );
        }
        // What stands last is not under the heading before it.
        let class = if under && heading.is_none() {
            "list rest"
        } else {
            "list"
        };
        under |= heading.is_some();
        let _ = writeln!(html, "<ul class=\"{class}\">");
        for entry in group {
            let unheld = entry.mark().map_or_else(String::new, |mark| {
                format!(" · <span class=\"unheld\">{}</span>", escape(&mark))
            });
            let _ = writeln!(
            html,
            "<li data-narrative=\"{name}\"><a class=\"title\" href=\"{base}/n/{name}\">{title}</a><div class=\"meta\"><code>{name}@{version}</code> · <span class=\"status\">{status}</span> · <span class=\"open\" data-open=\"{open}\">{open_words}</span>{unheld}</div></li>",
            name = escape(&entry.narrative),
            title = escape(&entry.title),
            version = entry.version,
            status = entry.status,
            open = entry.open_notes,
            open_words = open_words(entry.open_notes),
        );
        }
        html.push_str("</ul>\n");
    }
    html
}

/// The page of the design book, computed from the outline `outline`, or
/// from the outline of the view `book` where none is named: the outline's
/// head, each part, chapter and section as a heading, and each narrative
/// as a link to its page.
pub fn book_page(
    conn: &dyn Db,
    outline: Option<&str>,
    context: &Context,
) -> Result<String, Failure> {
    let (state, book) = book_of(conn, outline)?;
    let (entry, _) = store::head_entry(conn)?;
    let base = &context.base;
    let mut main = String::new();
    let title = match &book.outline {
        Some(head) => {
            let count = state
                .named(&head.name)
                .first()
                .and_then(|claim| claim.version(&head.version))
                .map_or(0, |version| version.proposal.narratives.len());
            let _ = writeln!(
                main,
                "<h1>{}</h1>\n<p class=\"meta\">outline <code>{}@{}</code> · <span class=\"status\">{}</span> · {count} narratives</p>",
                escape(&head.title),
                escape(&head.name),
                head.version,
                head.status
            );
            if head.body.is_some() {
                // A layout is shown as written; an older outline's body is
                // Markdown.
                let body = body_text(conn, head.body.as_deref())?;
                if crate::layout::Layout::read(&body).is_ok() {
                    let _ = writeln!(
                        main,
                        "<details><summary>The outline's text</summary><pre><code>{}</code></pre></details>",
                        escape(&body)
                    );
                } else {
                    main.push_str(&markdown(&body));
                }
            }
            head.title.clone()
        }
        None => {
            main.push_str("<h1>The design book</h1>\n<p class=\"hint\">No outline orders this book, so each narrative is given by name, marked as not in the outline. An agent proposes the outline with <code>boom propose outline &lt;name&gt; \"&lt;title&gt;\" --view book --narrative &lt;name&gt; ...</code>, and a person accepts it.</p>\n");
            "The design book".to_owned()
        }
    };
    let _ = writeln!(main, "<h2>{}</h2>", crate::view::PART_I);
    main.push_str(&entries_html(&book.system.narratives, base, 3));
    for section in &book.system.sections {
        let _ = writeln!(main, "<h3>{}</h3>", escape(&section.context));
        main.push_str(&entries_html(&section.narratives, base, 4));
    }
    if book.system.narratives.is_empty() && book.system.sections.is_empty() {
        main.push_str("<p class=\"hint\">No narrative binds the whole system.</p>\n");
    }
    let _ = writeln!(main, "<h2>{}</h2>", crate::view::PART_II);
    for chapter in &book.repositories {
        let _ = writeln!(main, "<h3>{}</h3>", escape(&chapter.repository));
        main.push_str(&entries_html(&chapter.narratives, base, 4));
        for section in &chapter.sections {
            let _ = writeln!(main, "<h4>{}</h4>", escape(&section.context));
            main.push_str(&entries_html(&section.narratives, base, 5));
        }
    }
    if book.repositories.is_empty() {
        main.push_str("<p class=\"hint\">No narrative binds a repository.</p>\n");
    }
    let home = outline.map_or_else(|| BOOK.path.to_owned(), |name| format!("/v/{name}"));
    let page = Shell {
        title: &title,
        entry,
        base,
        view: Some(BOOK),
        side: Some(book_side(&book, base, &home, None)),
        query: "",
        waiting: waiting_count(conn)?,
        script: false,
        unsent: context.unsent,
        stopped: context.stopped.as_ref(),
        back: &context.back,
    };
    Ok(shell(&page, &main))
}

/// The page of the search `query`: the narratives of the book whose
/// paragraphs, at the version that the book gives, hold each word, each
/// linked to its first paragraph that holds them all; then each other
/// claim that `boom search --all` gives, each linked to its page in the
/// claims view.
pub fn search_page(conn: &dyn Db, query: &str, context: &Context) -> Result<String, Failure> {
    let (state, book) = book_of(conn, None)?;
    let (entry, _) = store::head_entry(conn)?;
    let base = &context.base;
    let given: Vec<String> = query.split_whitespace().map(str::to_owned).collect();
    let words = crate::search::words(&given);
    let mut main = String::from("<h1>Search</h1>\n");
    if words.is_empty() {
        let _ = writeln!(
            main,
            "<p class=\"hint\">{}.</p>",
            escape(crate::search::NO_WORD)
        );
    } else {
        let _ = writeln!(
            main,
            "<p class=\"meta\">“{}”, across the book and every repository, at entry {entry} of the store's log</p>",
            escape(&words.join(" "))
        );
        main.push_str(&found_narratives(conn, &state, &book, &words, base)?);
        main.push_str(&found_claims(conn, &words, base)?);
    }
    let page = Shell {
        title: "Search",
        entry,
        base,
        view: None,
        side: Some(book_side(&book, base, BOOK.path, None)),
        query,
        waiting: waiting_count(conn)?,
        script: false,
        unsent: context.unsent,
        stopped: context.stopped.as_ref(),
        back: &context.back,
    };
    Ok(shell(&page, &main))
}

/// The narratives of `book` whose paragraphs hold each of `words`, in
/// the book's order, each with a link to the first paragraph that holds
/// them all and that paragraph's words.
fn found_narratives(
    conn: &dyn Db,
    state: &State,
    book: &Book,
    words: &[String],
    base: &str,
) -> Result<String, Failure> {
    let order = book.order();
    let mut documents = Vec::with_capacity(order.len());
    for entry in &order {
        let body = state
            .named(&entry.narrative)
            .first()
            .and_then(|claim| claim.version(&entry.version))
            .and_then(|version| version.proposal.body.clone());
        let body = body_text(conn, body.as_deref())?;
        documents.push(
            narrative::paragraphs(&body)
                .iter()
                .map(Paragraph::words)
                .collect::<Vec<_>>(),
        );
    }
    let found = crate::search::paragraphs(&documents, words)?;
    let mut html = format!(
        "<h2>Narratives of the book</h2>\n<p class=\"hint\">{}</p>\n",
        count_words(
            found.len(),
            "narrative holds",
            "narratives hold",
            "each word"
        )
    );
    if found.is_empty() {
        return Ok(html);
    }
    html.push_str("<ul class=\"list found\">\n");
    for (place, held) in found {
        let entry = order[place];
        let name = escape(&entry.narrative);
        let (at, excerpt) = match held {
            crate::search::Held::Paragraph(n) => (
                format!("#p{}", n + 1),
                Some(format!("¶{} {}", n + 1, documents[place][n])),
            ),
            crate::search::Held::Across(excerpt) => (String::new(), excerpt),
        };
        let _ = write!(
            html,
            "<li data-narrative=\"{name}\"><a class=\"title\" href=\"{base}/n/{name}{at}\">{}</a><div class=\"meta\">narrative <code>{name}@{}</code> · <span class=\"status\">{}</span></div>",
            escape(&entry.title),
            entry.version,
            entry.status,
        );
        if let Some(excerpt) = excerpt {
            let _ = write!(html, "<p class=\"quote\">{}</p>", escape(&excerpt));
        }
        html.push_str("</li>\n");
    }
    html.push_str("</ul>\n");
    Ok(html)
}

/// Each claim that `boom search --all` gives for `words`, in its order,
/// but the narratives, which [`found_narratives`] gives: its kind,
/// `<name>@<version>`, status, statement and excerpt, as a link to its
/// page in the claims view.
fn found_claims(conn: &dyn Db, words: &[String], base: &str) -> Result<String, Failure> {
    let found: Vec<crate::search::Standing> = crate::search::standing(conn, None, &[], words)?
        .into_iter()
        .filter(|found| found.claim.kind != Kind::Narrative)
        .collect();
    let mut html = format!(
        "<h2>Claims that stand</h2>\n<p class=\"hint\">{}</p>\n",
        count_words(found.len(), "claim holds", "claims hold", "each word")
    );
    if found.is_empty() {
        return Ok(html);
    }
    html.push_str("<ul class=\"list found\">\n");
    for found in &found {
        let at = format!(
            "{}@{}",
            escape(&found.claim.name),
            found.version.proposal.version
        );
        let _ = write!(
            html,
            "<li data-claim=\"{name}\"><div class=\"meta\">{kind} <a href=\"{base}/claims/{at}\"><code>{at}</code></a> · <span class=\"status\">{status}</span> · binds {binds}</div><a class=\"title\" href=\"{base}/claims/{at}\">{statement}</a>",
            name = escape(&found.claim.name),
            kind = found.claim.kind.as_str(),
            status = judge::Status::Accepted.as_str(),
            binds = escape(&binds(&found.version)),
            statement = escape(&found.version.proposal.statement),
        );
        if let Some(excerpt) = &found.excerpt {
            let _ = write!(html, "<p class=\"quote\">{}</p>", escape(excerpt));
        }
        html.push_str("</li>\n");
    }
    html.push_str("</ul>\n");
    Ok(html)
}

/// A count in words: "No narrative holds each word", "1 claim holds
/// each word", "3 claims hold each word".
fn count_words(count: usize, one: &str, many: &str, what: &str) -> String {
    match count {
        0 => format!("No {one} {what}."),
        1 => format!("1 {one} {what}."),
        n => format!("{n} {many} {what}."),
    }
}

/// The claim `name` of `state`, an outline.
fn outline_claim<'a>(state: &'a State, name: &str) -> Result<&'a Claim, Failure> {
    let claim = state
        .named(name)
        .into_iter()
        .next()
        .ok_or_else(|| Failure::refused(format!("no claim has the name {name}")))?;
    if claim.kind != Kind::Outline {
        return Err(Failure::refused(format!(
            "--view names an outline: {name} is {} {}",
            crate::claim::article(claim.kind),
            claim.kind.as_str()
        )));
    }
    Ok(claim)
}

// The server

/// 128 random bits from the random source of the operating system, as 32
/// hexadecimal characters.
fn token() -> Result<String, Failure> {
    let mut bits = [0u8; 16];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut source| source.read_exact(&mut bits))
        .map_err(|error| {
            Failure::not_run(format!(
                "boom page could not read the random source of the operating system: {error}"
            ))
        })?;
    Ok(crate::hex(&bits))
}

/// The query of `url`, after its `?` and before its `#`.
fn query_of(url: &str) -> &str {
    url.split_once('?')
        .map(|(_, query)| query.split('#').next().unwrap_or_default())
        .unwrap_or_default()
}

/// A form's fields, `application/x-www-form-urlencoded`.
fn form(body: &str) -> Vec<(String, String)> {
    body.split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (decoded(name), decoded(value))
        })
        .collect()
}

/// `text` as one segment of a path or as a fragment: each byte that is not
/// a letter, a digit or `-._~` as `%XX`.
fn segment(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// `text` with each `+` a space and each `%XX` its byte.
fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'+' => out.push(b' '),
            b'%' => {
                let byte = bytes
                    .get(at + 1..at + 3)
                    .filter(|hex| hex.iter().all(u8::is_ascii_hexdigit))
                    .and_then(|hex| std::str::from_utf8(hex).ok())
                    .and_then(|hex| u8::from_str_radix(hex, 16).ok());
                if let Some(byte) = byte {
                    out.push(byte);
                    at += 3;
                    continue;
                }
                out.push(b'%');
            }
            byte => out.push(byte),
        }
        at += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The line at the top of a page of a store whose tables `stopped` stopped.
fn stale_line(stopped: &Stopped) -> String {
    format!(
        "<p class=\"stale\" role=\"status\">This page is stale: {}.</p>\n",
        escape(&stopped.words())
    )
}

/// A response: its status, its type, its bytes, and a place to go to.
pub struct Reply {
    /// The status, such as 200, 303 or 404.
    pub status: u16,
    /// The type of the body.
    pub content_type: &'static str,
    /// The body.
    pub body: Cow<'static, [u8]>,
    /// Where a 303 sends the browser.
    pub location: Option<String>,
    /// Its `Content-Security-Policy`: [`POLICY`], or an image's
    /// [`IMAGE_POLICY`].
    pub policy: &'static str,
}

impl Reply {
    /// The headers of the response, each with its value, beside the
    /// length that the server gives.
    pub fn headers(&self) -> Vec<(&'static str, String)> {
        let mut fields = vec![
            ("Content-Type", self.content_type.to_owned()),
            ("Content-Security-Policy", self.policy.to_owned()),
            ("Cache-Control", "no-store".to_owned()),
            ("Referrer-Policy", REFERRER_POLICY.to_owned()),
            ("X-Content-Type-Options", "nosniff".to_owned()),
        ];
        if let Some(location) = &self.location {
            fields.push(("Location", location.clone()));
        }
        fields
    }

    fn page(html: String) -> Reply {
        Reply {
            status: 200,
            content_type: "text/html; charset=utf-8",
            body: Cow::Owned(html.into_bytes()),
            location: None,
            policy: POLICY,
        }
    }

    fn words(status: u16, words: &str) -> Reply {
        Reply::said(status, &format!("<p>{}</p>", escape(words)))
    }

    /// A short page of `status`, whose body is the HTML `body`.
    fn said(status: u16, body: &str) -> Reply {
        Reply {
            status,
            ..Reply::page(format!(
                "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>Boom</title></head><body>{body}</body></html>\n"
            ))
        }
    }

    /// 404 with `why`, for what the tables lack. Where the event `stopped`
    /// stopped the tables, it says first that they are stale: the store's
    /// log may hold what they lack.
    fn lacking(why: &str, stopped: Option<&Stopped>) -> Reply {
        let Some(stopped) = stopped else {
            return Reply::words(404, why);
        };
        Reply::said(
            404,
            &format!("{}<p>{}</p>", stale_line(stopped), escape(why)),
        )
    }

    /// A file that boom holds in its binary.
    fn held(content_type: &'static str, bytes: &'static [u8]) -> Reply {
        Reply {
            status: 200,
            content_type,
            body: Cow::Borrowed(bytes),
            location: None,
            policy: POLICY,
        }
    }

    /// An image's bytes, with the type that they give and the policy of
    /// an image.
    fn image(kind: crate::image::Kind, bytes: Vec<u8>) -> Reply {
        Reply {
            status: 200,
            content_type: kind.content_type(),
            body: Cow::Owned(bytes),
            location: None,
            policy: IMAGE_POLICY,
        }
    }
}

/// What one run of `boom page` serves, checked before it binds a port:
/// the words of its line and the path of its first page.
pub struct Page {
    path: crate::store::Location,
    shown: String,
    first: String,
    env: Env,
}

impl Page {
    /// Checks what `options` asks `boom page` to serve from the store at
    /// `path`: the narrative or the outline.
    pub fn checked(
        path: &crate::store::Location,
        options: &Options,
        env: &Env,
    ) -> Result<Page, Failure> {
        let mut store = Store::open(path)?;
        if let Some(id) = &options.correlation {
            if options.target.is_some() || options.view.is_some() {
                return Err(Failure::refused(
                    "boom page takes --correlation <id> with no narrative and no --view",
                ));
            }
            if store
                .read(|conn| store::versions_of_correlation(conn, id))?
                .is_empty()
            {
                return Err(made_in::no_version(id));
            }
            return Ok(Page {
                path: path.to_owned(),
                shown: format!("the correlation id {id}"),
                first: made_in::path(id),
                env: env.clone(),
            });
        }
        let name = options
            .target
            .as_deref()
            .map(|target| target.split_once('@').map_or(target, |(name, _)| name))
            .or(options.view.as_deref());
        let state = store.state_for(&Scope::names(name))?;
        let shown = match (&options.target, &options.view) {
            (Some(_), Some(_)) => {
                return Err(Failure::refused(
                    "boom page takes a narrative or --view <outline>, and not both",
                ))
            }
            (None, Some(view)) => {
                let claim = outline_claim(&state, view)?;
                let version = crate::view::shown(claim)
                    .map(|version| version.proposal.version.clone())
                    .unwrap_or_default();
                format!("{view}@{version}")
            }
            (Some(target), None) => {
                let (name, version) = match target.split_once('@') {
                    Some((name, version)) => (name, Some(version)),
                    None => (target.as_str(), None),
                };
                let claim = narrative_claim(&state, name)?;
                let version = match version {
                    Some(version) => claim
                        .version(version)
                        .ok_or_else(|| {
                            Failure::refused(format!(
                                "the narrative {name} has no version {version}"
                            ))
                        })?
                        .proposal
                        .version
                        .clone(),
                    None => claim
                        .versions
                        .last()
                        .map(|version| version.proposal.version.clone())
                        .unwrap_or_default(),
                };
                format!("{name}@{version}")
            }
            (None, None) => "the design book".to_owned(),
        };
        let first = match (&options.target, &options.view) {
            (Some(target), _) => format!("/n/{target}"),
            (None, Some(view)) => format!("/v/{view}"),
            (None, None) => "/".to_owned(),
        };
        Ok(Page {
            path: path.to_owned(),
            shown,
            first,
            env: env.clone(),
        })
    }

    /// What the page serves, as its line names it: `<name>@<version>`,
    /// the correlation id or the design book.
    pub fn shown(&self) -> &str {
        &self.shown
    }

    /// The server of the page at `port` of `127.0.0.1`, each of its
    /// paths under `base`, `/<token>`, whose acts `keys` sign.
    pub fn server(
        self,
        port: u16,
        base: String,
        keys: Arc<dyn crate::sign::Keys + Send + Sync>,
    ) -> Server {
        Server {
            first: format!("{base}{}", self.first),
            context: Context {
                base,
                person: None,
                signing: Signing::Given,
                settings: settings::path(&self.env),
                unsent: 0,
                stopped: None,
                back: String::new(),
                asking: Vec::new(),
                key: None,
                touch_for: None,
            },
            path: self.path,
            port,
            env: self.env,
            keys,
            signing: touch::Signing::default(),
            touch_for: crate::sign::TOUCH_FOR,
        }
    }
}

/// The server of one run of `boom page`.
pub struct Server {
    path: crate::store::Location,
    port: u16,
    first: String,
    context: Context,
    env: Env,
    keys: Arc<dyn crate::sign::Keys + Send + Sync>,
    signing: touch::Signing,
    touch_for: Duration,
}

impl Server {
    /// The path of the page that the line of `boom page` gives.
    pub fn first(&self) -> &str {
        &self.first
    }

    /// The server with `bound` for the wait of each signature of its
    /// acts, in place of [`crate::sign::TOUCH_FOR`]: for a test.
    pub fn touch_for(self, bound: Duration) -> Server {
        Server {
            touch_for: bound,
            ..self
        }
    }

    /// How many threads still sign an act of the page: one whose
    /// signature the page let go runs on until its key's program ends.
    pub fn signing(&self) -> usize {
        self.signing.running()
    }

    /// The answer to one request: a page computed from the views at the
    /// log's last entry, a note written, or a refusal.
    pub fn answer(
        &self,
        method: &str,
        url: &str,
        headers: &[(String, String)],
        body: &[u8],
    ) -> Reply {
        let base = &self.context.base;
        let path = url.split(['?', '#']).next().unwrap_or_default();
        let Some(rest) = path.strip_prefix(base.as_str()) else {
            return Reply::words(404, "Not found.");
        };
        if !rest.is_empty() && !rest.starts_with('/') {
            return Reply::words(404, "Not found.");
        }
        let header = |name: &str| {
            headers
                .iter()
                .find(|(field, _)| field.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.as_str())
        };
        if header("host") != Some(format!("127.0.0.1:{}", self.port).as_str()) {
            return Reply::words(403, "This page answers only at 127.0.0.1.");
        }
        let rest = rest.trim_start_matches('/');
        let back = format!("/{rest}");
        let back = back.as_str();
        match (method, rest.strip_prefix("n/")) {
            ("GET" | "HEAD", None) if rest == PAGE_SCRIPT_PATH => {
                Reply::held("text/javascript; charset=utf-8", PAGE_SCRIPT)
            }
            ("GET" | "HEAD", None) if rest == script_path() => {
                Reply::held("text/javascript; charset=utf-8", MERMAID_SCRIPT)
            }
            ("GET" | "HEAD", None) if rest == license_path() => {
                Reply::held("text/plain; charset=utf-8", MERMAID_LICENSE)
            }
            ("GET" | "HEAD", None) if rest.is_empty() => {
                self.read(back, |conn, context| book_page(conn, None, context))
            }
            ("GET" | "HEAD", None) if rest.starts_with(IMAGES) => self.image(&rest[IMAGES.len()..]),
            ("GET" | "HEAD", None) if rest == "waiting" => {
                let fields = form(query_of(url));
                self.read(back, |conn, context| {
                    waiting::waiting_page(conn, &fields, context)
                })
            }
            ("GET" | "HEAD", None) if rest == "search" => {
                let words = form(query_of(url))
                    .into_iter()
                    .find(|(name, _)| name == "q")
                    .map(|(_, words)| words)
                    .unwrap_or_default();
                self.read(back, |conn, context| search_page(conn, &words, context))
            }
            ("GET" | "HEAD", None) if claims::Of::from_path(rest).is_some() => {
                let of = claims::Of::from_path(rest).expect("a view of the claims");
                let fields = form(query_of(url));
                let mut stopped = None;
                let answered = Store::open(&self.path).and_then(|mut store| {
                    store.read(|conn| {
                        let context = self.viewing(conn, back)?;
                        stopped.clone_from(&context.stopped);
                        claims::view_page(conn, of, &fields, &context)
                    })
                });
                match answered {
                    Ok(Ok(html)) => Reply::page(html),
                    Ok(Err(words)) => Reply::words(400, &words),
                    Err(Failure::Refused(why)) => Reply::lacking(&why, stopped.as_ref()),
                    Err(Failure::NotRun(why)) => Reply::words(500, &why),
                }
            }
            ("GET" | "HEAD", None)
                if rest.len() > "claims/".len()
                    && rest.starts_with("claims/")
                    && !rest["claims/".len()..].contains('/') =>
            {
                let target = &rest["claims/".len()..];
                let (name, version) = match target.split_once('@') {
                    Some((name, version)) => (name, Some(version)),
                    None => (target, None),
                };
                self.read(back, |conn, context| {
                    claims::claim_page(conn, name, version, context)
                })
            }
            ("GET" | "HEAD", None)
                if rest.starts_with(made_in::MADE_IN)
                    && !rest[made_in::MADE_IN.len()..].contains('/') =>
            {
                let id = decoded(&rest[made_in::MADE_IN.len()..]);
                self.read(&made_in::path(&id), |conn, context| {
                    made_in::page(conn, &id, context)
                })
            }
            ("GET" | "HEAD", None) if rest.starts_with("v/") && !rest[2..].contains('/') => self
                .read(back, |conn, context| {
                    book_page(conn, Some(&rest[2..]), context)
                }),
            ("GET" | "HEAD", Some(target)) if !target.contains('/') => {
                let (name, version) = match target.split_once('@') {
                    Some((name, version)) => (name, Some(version)),
                    None => (target, None),
                };
                self.read(back, |conn, context| {
                    narrative_page(conn, name, version, context)
                })
            }
            ("POST", None)
                if rest.starts_with("claims/")
                    && rest.ends_with("/note")
                    && !rest["claims/".len()..rest.len() - "/note".len()].contains('/') =>
            {
                if header("origin") != Some(format!("http://127.0.0.1:{}", self.port).as_str()) {
                    return Reply::words(403, "A note is sent from this page alone.");
                }
                let target = &rest["claims/".len()..rest.len() - "/note".len()];
                self.note(target, "claims", body)
            }
            ("POST", None) if rest == SEND => {
                if header("origin") != Some(format!("http://127.0.0.1:{}", self.port).as_str()) {
                    return Reply::words(403, "A send is sent from this page alone.");
                }
                self.send(body)
            }
            ("POST", None) if rest == waiting::ACT => {
                if header("origin") != Some(format!("http://127.0.0.1:{}", self.port).as_str()) {
                    return Reply::words(403, "An act is sent from this page alone.");
                }
                self.act(body)
            }
            ("POST", Some(target)) => {
                if header("origin") != Some(format!("http://127.0.0.1:{}", self.port).as_str()) {
                    return Reply::words(403, "A note is sent from this page alone.");
                }
                let Some(target) = target.strip_suffix("/note") else {
                    return Reply::words(404, "Not found.");
                };
                self.note(target, "n", body)
            }
            _ => Reply::words(404, "Not found."),
        }
    }

    /// The image whose SHA-256 is `hex`, where a version of a narrative
    /// names it in its images and its bytes are an image of 1 MiB or less:
    /// 404 otherwise.
    fn image(&self, hex: &str) -> Reply {
        let address = format!("{}{hex}", crate::image::BLOB);
        let Some(hex) = crate::image::blob_of(&address) else {
            return Reply::words(404, "Not found.");
        };
        let found = Store::open(&self.path).and_then(|mut store| {
            let named = store.read(|conn| {
                Ok(conn
                    .row(
                        "SELECT 1 FROM versions v, json_each(v.proposal, '$.images') i \
                         WHERE i.value = ? AND json_extract(v.proposal, '$.kind') = 'narrative' \
                         LIMIT 1",
                        &crate::binds![hex],
                    )?
                    .is_some())
            })?;
            // The image that this machine keeps, beside the store or in an
            // older boom's event.
            if !named || !store.keeps_file(hex)? {
                return Ok(None);
            }
            store.file(hex).map(Some)
        });
        match found {
            Ok(Some(bytes)) if bytes.len() <= crate::image::LARGEST => {
                match crate::image::kind(&bytes) {
                    Some(kind) => Reply::image(kind, bytes),
                    None => Reply::words(404, "Not found."),
                }
            }
            Ok(_) | Err(Failure::Refused(_)) => Reply::words(404, "Not found."),
            Err(Failure::NotRun(why)) => Reply::words(500, &why),
        }
    }

    /// The page's context for one request: how its commands name the
    /// key, from Boom's settings as they are now, and its person, whom that
    /// key says; a store of one person needs no key to say it
    /// (who-signed-is-read-from-the-key).
    fn now(&self, conn: &dyn Db) -> Result<Context, Failure> {
        let state = store::load_state_for(conn, &Scope::default())?;
        let signing = settings::signing(&self.env, &state);
        Ok(Context {
            person: signing
                .person()
                .map(str::to_owned)
                .or_else(|| person_who(&state, None, "writes").ok()),
            signing,
            ..self.context.clone()
        })
    }

    /// The page's context for one request of the page at `back`, its path
    /// under the base: [`Server::now`], with the number of the person's
    /// notes not yet sent, computed from the views as they are now.
    fn viewing(&self, conn: &dyn Db, back: &str) -> Result<Context, Failure> {
        let mut context = self.now(conn)?;
        context.unsent = match context.person.as_deref() {
            Some(person) => crate::sends::unsent(conn, person)?.len(),
            None => 0,
        };
        context.stopped = conn.stopped()?;
        back.clone_into(&mut context.back);
        context.asking = self.signing.shown(back, Instant::now());
        context.key = match settings::key(&self.env) {
            Ok(Some(key)) => Some(self.key_known(&key)),
            Ok(None) | Err(_) => None,
        };
        context.touch_for = Some(self.touch_for);
        Ok(context)
    }

    fn read(
        &self,
        back: &str,
        page: impl FnOnce(&dyn Db, &Context) -> Result<String, Failure>,
    ) -> Reply {
        let mut stopped = None;
        let answered = Store::open(&self.path).and_then(|mut store| {
            store.read(|conn| {
                let context = self.viewing(conn, back)?;
                stopped.clone_from(&context.stopped);
                page(conn, &context)
            })
        });
        match answered {
            Ok(html) => Reply::page(html),
            Err(Failure::Refused(why)) => Reply::lacking(&why, stopped.as_ref()),
            Err(Failure::NotRun(why)) => Reply::words(500, &why),
        }
    }

    /// The act that ends the round on a batch that waits, which the form
    /// of the batch sends: its accept, or a send back or a drop of each
    /// proposed version of the batch, each the signed part that boom's
    /// judge writes for that act of the person of the settings' key on
    /// that batch, read up to the event that the store had fixed
    /// (booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch),
    /// and signed by the key of Boom's settings
    /// (boom-page-signs-the-acts-that-end-a-round-with-the-key-of-booms-settings)
    /// on a thread of its own ([`Server::signed`]). A send back that would
    /// name a note that no field `note` of the form gives asks no key, and
    /// the batch's place says that its notes changed: the person signs for
    /// no words that they did not see
    /// (a-note-takes-no-touch-and-the-end-of-a-round-takes-one). An act on an
    /// elaboration that would take a version that no field `version` of the
    /// form gives, or an accept that would leave a narrative waiting that no
    /// field `remains` gives, or a send back that would take a narrative of
    /// another batch that no field `goes-back` gives, asks no key either, and
    /// the place says that its versions changed. It sends the browser to the batch on the page that the form is on, `<base><back>#<batch>`,
    /// `<base>/waiting#<batch>` where the form gives no page.
    fn act(&self, body: &[u8]) -> Reply {
        let key = match settings::key(&self.env) {
            Ok(Some(key)) => key,
            Ok(None) => return Reply::words(403, NO_ACT_KEY),
            Err(Failure::Refused(why) | Failure::NotRun(why)) => return Reply::words(403, &why),
        };
        let fields = form(&String::from_utf8_lossy(body));
        let field = |wanted: &str| {
            fields
                .iter()
                .find(|(name, _)| name == wanted)
                .map(|(_, value)| value.as_str())
        };
        let Some(wanted) = field("batch").map(str::to_owned) else {
            return Reply::words(400, "An act names its batch, <shape>-<name>.");
        };
        let (ending, act) = match field("act") {
            Some("accept") => (crate::act::Ending::Accept, "accept"),
            Some("send-back") => (crate::act::Ending::SendBack, "send back"),
            Some("drop") => (crate::act::Ending::Drop, "drop"),
            _ => return Reply::words(400, "An act is accept, send-back or drop."),
        };
        // The words of the form's reason, which its place gives again where
        // the act is not written, whatever the act
        // (no-page-loses-what-a-person-has-typed).
        let typed = field("reason")
            .unwrap_or_default()
            .replace("\r\n", "\n")
            .trim()
            .to_owned();
        let back = back_of(&fields).unwrap_or(WAITING.path).to_owned();
        // The notes that the form gave the person, each by its name.
        let given: Vec<String> = fields
            .iter()
            .filter(|(name, _)| name == waiting::NOTE)
            .map(|(_, note)| note.clone())
            .collect();
        // The versions that an elaboration's form gave the person.
        let versions: Vec<String> = fields
            .iter()
            .filter(|(name, _)| name == waiting::VERSION)
            .map(|(_, version)| version.clone())
            .collect();
        // The narratives that the form said its accept leaves waiting.
        let remains: Vec<String> = fields
            .iter()
            .filter(|(name, _)| name == waiting::REMAINS)
            .map(|(_, version)| version.clone())
            .collect();
        // The narratives of other batches that the form said its send back
        // takes.
        let goes_back: Vec<String> = fields
            .iter()
            .filter(|(name, _)| name == waiting::GOES_BACK)
            .map(|(_, version)| version.clone())
            .collect();
        let place = touch::Place {
            page: back.clone(),
            at: wanted.clone(),
            act,
            action: format!("/{}", waiting::ACT),
            fields: [
                ("batch", wanted.as_str()),
                ("act", field("act").unwrap_or_default()),
                ("reason", typed.as_str()),
                ("back", back.as_str()),
            ]
            .into_iter()
            .chain(given.iter().map(|note| (waiting::NOTE, note.as_str())))
            .chain(
                versions
                    .iter()
                    .map(|version| (waiting::VERSION, version.as_str())),
            )
            .chain(
                remains
                    .iter()
                    .map(|version| (waiting::REMAINS, version.as_str())),
            )
            .chain(
                goes_back
                    .iter()
                    .map(|version| (waiting::GOES_BACK, version.as_str())),
            )
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect(),
            key: self.key_known(&key),
            kept: touch::kept(&fields),
        };
        // An accept gives no reason.
        let reason = match ending {
            crate::act::Ending::Accept => String::new(),
            crate::act::Ending::SendBack | crate::act::Ending::Drop => typed,
        };
        let (path, env, keys) = (self.path.clone(), self.env.clone(), Arc::clone(&self.keys));
        let work = move |touch: &crate::sign::Touch| {
            let mut store = Store::open(&path)?;
            store.waits_with(touch.clone());
            let (found, person) = store.read(|conn| {
                let state = store::load_state_for(conn, &Scope::default())?;
                let person = settings::signing(&env, &state).person().map(str::to_owned);
                let waiting = crate::batch::waiting(conn, person.as_deref())?;
                let found = waiting
                    .batches
                    .into_iter()
                    .find(|batch| waiting::anchor(batch) == wanted);
                Ok((found, person))
            })?;
            let Some(batch) = found else {
                return Err(Failure::refused(format!("the batch {wanted} waits no more")).into());
            };
            let signer = keys.bounded(&key, touch)?;
            let Some(person) = person else {
                return Err(Failure::refused(format!(
                    "the key {} is not registered in this store",
                    key.path.display()
                ))
                .into());
            };
            let elaboration = batch.elaboration().map(str::to_owned);
            let elaborates = elaboration.is_some();
            let held = batch.proposed();
            let asked = crate::act::Asked {
                ending,
                batches: vec![elaboration.map_or_else(
                    || crate::act::Head::of(batch.head.name, batch.head.version),
                    crate::act::Head::Correlation,
                )],
                person,
                at: env.clock.now(),
                fixed: store.fixed()?,
                reason,
            };
            let seen = |act: &crate::act::Written| {
                // A version that the batch lacks is a narrative of another.
                let unread = |named: &crate::batch::Named| {
                    if held.contains(&named.entry()) {
                        elaborates && !versions.contains(&named.target())
                    } else {
                        !goes_back.contains(&named.target())
                    }
                };
                if act.takes.iter().any(unread) {
                    return Err(Unseen::Version);
                }
                let left = |left: &crate::batch::Beside| !remains.contains(&left.named.target());
                if ending == crate::act::Ending::Accept && act.remains.iter().any(left) {
                    return Err(Unseen::Version);
                }
                if act
                    .notes
                    .iter()
                    .any(|shown| !given.contains(&shown.note.name))
                {
                    return Err(Unseen::Note);
                }
                Ok(())
            };
            match crate::cli::write_act_seen(&mut store, signer.as_ref(), &asked, seen)? {
                Ok(_) => Ok(()),
                Err(Unseen::Note) => Err(touch::Unwritten::NotesChanged),
                Err(Unseen::Version) => Err(touch::Unwritten::VersionsChanged),
            }
        };
        if let Some(told) = self.stopped(&place) {
            return told;
        }
        self.signed(place, work)
    }

    /// The answer to an act made at `place` where the store takes no write:
    /// the drive's rules are signed in another place, or the store's tables
    /// stopped. It is 303 to the place, which says so once with the act's
    /// form again, and no key asked. None where the act goes on, as where
    /// the store cannot be read, which the act itself then says.
    fn stopped(&self, place: &touch::Place) -> Option<Reply> {
        let words = match crate::elsewhere::takes_a_write(&self.path) {
            Err(Failure::Refused(why) | Failure::NotRun(why)) => why,
            Ok(()) => Store::open(&self.path)
                .and_then(|store| store.stopped())
                .ok()??
                .words(),
        };
        self.signing.refused(&self.context.base, place, &words);
        Some(self.back_to(place))
    }

    /// 303 to `place`, which shows what was written there, or says once why
    /// it was not.
    fn back_to(&self, place: &touch::Place) -> Reply {
        Reply {
            status: 303,
            location: Some(place.url(&self.context.base)),
            ..Reply::page(String::new())
        }
    }

    /// Signs `work`, an act made at `place`, on a thread of its own, its
    /// key's wait bound to the server's bound, and answers once it has
    /// ended: 303 to the place, which shows the act written, or says once
    /// that it timed out, that its key's program failed or that the batch's
    /// open notes or versions changed, with its form again; 400 for a refusal and 500
    /// for a failure before the key waited, each with why; and 409 where
    /// the key waits on the person for another act already
    /// (the-page-asks-for-the-touch-where-the-act-was-made,
    /// no-page-loses-what-a-person-has-typed).
    fn signed(
        &self,
        place: touch::Place,
        work: impl FnOnce(&crate::sign::Touch) -> Result<(), touch::Unwritten> + Send + 'static,
    ) -> Reply {
        let back = self.back_to(&place);
        match self
            .signing
            .run(&self.context.base, place, self.touch_for, work)
        {
            touch::Ended::Written | touch::Ended::Told => back,
            touch::Ended::Before(Failure::Refused(why)) => {
                Reply::words(400, &format!("The act was not written: {why}"))
            }
            touch::Ended::Before(Failure::NotRun(why)) => {
                Reply::words(500, &format!("The act was not written: {why}"))
            }
            touch::Ended::Busy => Reply::words(
                409,
                "The security key waits for a touch to sign another act of this page: touch it, or wait until the page lets that signature go.",
            ),
        }
    }

    /// `path` as the person reads it on the page: under `~/` where it is
    /// in the home.
    fn path_words(&self, path: &std::path::Path) -> String {
        match self
            .env
            .home
            .as_ref()
            .and_then(|home| path.strip_prefix(home).ok())
        {
            Some(rest) => format!("~/{}", rest.display()),
            None => path.display().to_string(),
        }
    }

    /// The key of Boom's settings as the person knows it: its path, its
    /// kind and its fingerprint, as `ssh-keygen` names them when it asks
    /// for the touch, and its passphrase program.
    fn key_known(&self, key: &crate::sign::Key) -> touch::KeyWords {
        let public = self
            .keys
            .signer(key)
            .ok()
            .map(|signer| signer.public_key().clone());
        touch::KeyWords {
            path: self.path_words(&key.path),
            kind: public.as_ref().map(touch::kind_words),
            fingerprint: public.as_ref().map(crate::sign::fingerprint),
            askpass: key
                .askpass
                .as_deref()
                .map(|askpass| self.path_words(askpass)),
        }
    }

    /// The send of every note of the page's person not yet sent, which the
    /// bar's form sends, through what `boom send` runs, with no key; it
    /// sends the browser back to the page that the form is on, `<base>`
    /// and the form's `back`, or to the book where `back` is not a path of
    /// the page (the-person-sends-the-notes-written-outside-a-round-in-one-act).
    fn send(&self, body: &[u8]) -> Reply {
        let fields = form(&String::from_utf8_lossy(body));
        let back = back_of(&fields).unwrap_or(BOOK.path);
        let sent = Store::open(&self.path).and_then(|mut store| {
            let Some(person) = store.read(|conn| self.now(conn))?.person else {
                return Err(Failure::refused(
                    "boom knows no person of this page: set key in Boom's settings to the person's security key",
                ));
            };
            crate::cli::send(&mut store, Some(&person), self.env.clock.now())
        });
        match sent {
            Ok(_) => Reply {
                status: 303,
                location: Some(format!("{}{back}", self.context.base)),
                ..Reply::page(String::new())
            },
            Err(Failure::Refused(why)) => {
                Reply::words(400, &format!("The notes were not sent: {why}"))
            }
            Err(Failure::NotRun(why)) => {
                Reply::words(500, &format!("The notes were not sent: {why}"))
            }
        }
    }

    /// The note that a form of the page sends on `target`,
    /// `<name>@<version>`, written as the page's person's while it answers,
    /// with no key asked, also while the key of an act waits
    /// (a-note-takes-no-touch-and-the-end-of-a-round-takes-one); it sends
    /// the browser back to the paragraph on the page that the form is on,
    /// `<base>/<page>/<target>#p<n>`, `n` a narrative's page and `claims`
    /// a claim's. Where the note is not written, the paragraph says why
    /// once, with its form open and the person's words in it
    /// (no-page-loses-what-a-person-has-typed).
    fn note(&self, target: &str, page: &str, body: &[u8]) -> Reply {
        let Some((name, version)) = target.split_once('@') else {
            return Reply::words(404, "A note is on a version, <name>@<version>.");
        };
        let fields = form(&String::from_utf8_lossy(body));
        let field = |wanted: &str| {
            fields
                .iter()
                .find(|(name, _)| name == wanted)
                .map(|(_, value)| value.as_str())
        };
        let Some(paragraph) = field("paragraph").and_then(|n| n.parse::<u64>().ok()) else {
            return Reply::words(400, "A note names its paragraph by its number.");
        };
        // A note from the page is on its whole paragraph, and takes no
        // selected words (a-note-on-the-page-is-on-a-whole-paragraph).
        let words = field("words").unwrap_or_default().to_owned();
        let place = touch::Place {
            page: format!("/{page}/{target}"),
            at: format!("p{paragraph}"),
            act: "note",
            action: format!("/{page}/{target}/note"),
            fields: [
                ("paragraph", paragraph.to_string()),
                ("words", words.clone()),
            ]
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
            // No key signs a note.
            key: touch::KeyWords::default(),
            kept: touch::kept(&fields),
        };
        if let Some(told) = self.stopped(&place) {
            return told;
        }
        let written = Store::open(&self.path).and_then(|mut store| {
            let Some(person) = store.read(|conn| self.now(conn))?.person else {
                return Ok(None);
            };
            write_note(
                &mut store,
                &crate::act::AskedOfNote {
                    claim: name.to_owned(),
                    version: version.to_owned(),
                    paragraph,
                    words,
                    selected: None,
                    person,
                    at: self.env.clock.now(),
                },
            )
            .map(Some)
        });
        match written {
            Ok(Some(_)) => self.signing.noted(&place),
            // The page gives no form where it knows no person.
            Ok(None) => return Reply::words(403, NO_WRITER),
            Err(Failure::Refused(why) | Failure::NotRun(why)) => {
                self.signing.refused(&self.context.base, &place, &why);
            }
        }
        self.back_to(&place)
    }
}

/// The path under the token that the bar's Send sends to.
const SEND: &str = "send";

/// The page that a form is on, its field `back`: a path under the base,
/// and nothing else, so the browser goes back to the page alone.
fn back_of(fields: &[(String, String)]) -> Option<&str> {
    fields
        .iter()
        .find(|(name, _)| name == "back")
        .map(|(_, back)| back.as_str())
        .filter(|back| {
            back.starts_with('/')
                && !back.starts_with("//")
                && !back.chars().any(|c| c.is_control() || c == '\\')
        })
}

/// The path of an image under the token, before the SHA-256 of its
/// bytes: `images/sha256-<hex>`.
const IMAGES: &str = "images/sha256-";

/// How long `boom page` serves with no request.
struct Idle {
    limit: Duration,
    last: Instant,
}

impl Idle {
    /// A limit of `minutes`, from `now`.
    fn new(minutes: u64, now: Instant) -> Idle {
        Idle {
            limit: Duration::from_secs(minutes.saturating_mul(60)),
            last: now,
        }
    }

    /// What is left of the limit at `now`, or none once it has passed.
    fn left(&self, now: Instant) -> Option<Duration> {
        let left = self
            .limit
            .saturating_sub(now.saturating_duration_since(self.last));
        (!left.is_zero()).then_some(left)
    }
}

/// `boom page`: checks what it serves, binds `127.0.0.1`, prints its
/// line, opens the URL unless asked not to, and serves until `idle`
/// passes with no request.
pub fn serve(path: &crate::store::Location, options: &Options, env: &Env) -> Result<(), Failure> {
    let page = Page::checked(path, options, env)?;
    let server = tiny_http::Server::http(("127.0.0.1", options.port)).map_err(|error| {
        Failure::not_run(format!(
            "boom page could not serve on 127.0.0.1:{}: {error}",
            options.port
        ))
    })?;
    let port = server
        .server_addr()
        .to_ip()
        .map(|address| address.port())
        .ok_or_else(|| Failure::not_run("boom page serves on no port of 127.0.0.1"))?;
    let shown = page.shown().to_owned();
    let served = Arc::new(
        page.server(
            port,
            format!("/{}", token()?),
            Arc::new(crate::sign::SshKeygen::default()),
        )
        .touch_for(options.touch_for),
    );
    let url = format!("http://127.0.0.1:{port}{}", served.first());
    let mut stdout = std::io::stdout();
    let _ = writeln!(stdout, "Boom: page of {shown} at {url}");
    let _ = stdout.flush();
    if options.open {
        let opener = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        let opened = std::process::Command::new(opener)
            .arg(&url)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        if !opened.is_ok_and(|status| status.success()) {
            eprintln!("boom: {opener} did not open the page: open the URL above in a browser");
        }
    }
    let mut idle = Idle::new(options.idle, Instant::now());
    loop {
        let Some(left) = idle.left(Instant::now()) else {
            eprintln!(
                "boom page stopped: {} minutes passed with no request",
                options.idle
            );
            return Ok(());
        };
        let Some(mut request) = server
            .recv_timeout(left)
            .map_err(|error| Failure::not_run(format!("boom page could not serve: {error}")))?
        else {
            continue;
        };
        idle.last = Instant::now();
        let method = request.method().as_str().to_owned();
        let url = request.url().to_owned();
        let fields: Vec<(String, String)> = request
            .headers()
            .iter()
            .map(|header| {
                (
                    header.field.as_str().as_str().to_owned(),
                    header.value.as_str().to_owned(),
                )
            })
            .collect();
        let mut body = Vec::new();
        if method == "POST" {
            let _ = request
                .as_reader()
                .take(LARGEST_FORM)
                .read_to_end(&mut body);
            // A form whose act a person's key signs is answered once the
            // act ends, so each `POST` is answered on a thread of its own,
            // and the page answers each other request meanwhile
            // (the-page-asks-for-the-touch-where-the-act-was-made).
            let served = Arc::clone(&served);
            let spawned = std::thread::Builder::new()
                .name("boom-page-post".to_owned())
                .spawn(move || {
                    let reply = served.answer(&method, &url, &fields, &body);
                    respond(request, &reply);
                });
            if let Err(error) = spawned {
                eprintln!("boom page could not answer a form: {error}");
            }
            continue;
        }
        let reply = served.answer(&method, &url, &fields, &body);
        respond(request, &reply);
    }
}

/// Sends `reply` as the answer to `request`.
fn respond(request: tiny_http::Request, reply: &Reply) {
    let length = reply.body.len();
    let mut response = tiny_http::Response::new(
        tiny_http::StatusCode(reply.status),
        Vec::new(),
        std::io::Cursor::new(reply.body.clone()),
        Some(length),
        None,
    )
    // Each length is known: the response gives it, never chunks.
    .with_chunked_threshold(usize::MAX);
    for (name, value) in reply.headers() {
        if let Ok(header) = tiny_http::Header::from_bytes(name, value) {
            response.add_header(header);
        }
    }
    let _ = request.respond(response);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_form_is_decoded() {
        assert_eq!(
            form("paragraph=3&words=Say+what+a+drive+is%2E%0A%C3%A9"),
            [
                ("paragraph".to_owned(), "3".to_owned()),
                ("words".to_owned(), "Say what a drive is.\né".to_owned())
            ]
        );
        assert_eq!(decoded("100%"), "100%");
        assert_eq!(decoded("%zz"), "%zz");
    }

    #[test]
    fn a_time_in_words() {
        assert_eq!(time_words(0), "1970-01-01 00:00 UTC");
        assert_eq!(time_words(1_763_424_000), "2025-11-18 00:00 UTC");
    }

    /// The Mermaid that boom holds is the version it names, byte for byte,
    /// with its license.
    #[test]
    fn the_pinned_script() {
        use sha2::Digest as _;
        assert_eq!(
            crate::hex(&sha2::Sha256::digest(MERMAID_SCRIPT)),
            MERMAID_SHA256
        );
        let script = String::from_utf8_lossy(MERMAID_SCRIPT);
        assert!(
            script.contains(&format!("\"{MERMAID_VERSION}\"")),
            "the script names no version {MERMAID_VERSION}"
        );
        assert!(String::from_utf8_lossy(MERMAID_LICENSE).starts_with("The MIT License"));
    }

    /// boom page stops once no request comes for its limit: a limit of
    /// one minute, on instants that the test sets.
    #[test]
    fn idle() {
        let start = Instant::now();
        let mut idle = Idle::new(1, start);
        let at = |seconds| start + Duration::from_secs(seconds);
        assert_eq!(idle.left(start), Some(Duration::from_secs(60)));
        assert_eq!(idle.left(at(59)), Some(Duration::from_secs(1)));
        assert_eq!(idle.left(at(60)), None);
        idle.last = at(30);
        assert_eq!(idle.left(at(60)), Some(Duration::from_secs(30)));
        assert_eq!(idle.left(at(90)), None);
    }
}
