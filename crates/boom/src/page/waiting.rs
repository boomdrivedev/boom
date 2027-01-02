//! The view "Waiting on you" of `boom page`: each batch that waits on a
//! person, with its shape, its title, why it exists, its counts, what to
//! read and its one command. Each command is the one the person runs:
//! with no `--key` where Boom's settings hold their key. The person
//! picks batches with a form that sends `GET` to the view, and the view
//! gives the one command for those it picks. Under each batch, the person
//! ends its round: where Boom's settings hold their key, with a form of
//! Accept, Send back and Drop that the page signs, and otherwise with
//! the commands of a send back and a drop
//! (boom-page-signs-the-acts-that-end-a-round-with-the-key-of-booms-settings).
//! It is computed from the views at the log's last entry, for each
//! request (`views-computed-from-the-ledger`).

use crate::db::Db;
use std::fmt::Write as _;

use super::claims::lighter_html;
use super::{
    actor_words, escape, leaving_html, made_in, segment, shell, takes_words, Context, Shell,
    WAITING,
};
use crate::batch::{self, Batch, Beside, Named, Shape, Waiting};
use crate::notes::Shown;
use crate::settings::Signing;
use crate::store::{self, Scope};
use crate::Failure;
use boom_judge::page::Tiers;

/// The path, under the token, that the form of a batch's acts sends
/// `POST` to.
pub const ACT: &str = "waiting/act";

/// The field of a batch's form that names a note that the form gives the
/// person, once for each.
pub const NOTE: &str = "note";

/// The field of an elaboration's form that names a version that its act
/// takes, once for each: a later version of the elaboration joins the batch
/// while the person reads it, and no key signs one that they did not see.
pub const VERSION: &str = "version";

/// The field of an elaboration's form that names a narrative that its accept
/// leaves waiting, once for each: no key signs an accept that leaves one that
/// they did not read of.
pub const REMAINS: &str = "remains";

/// The field of a batch's form that names a narrative of another batch that
/// its send back takes, once for each: no key signs a send back that takes one
/// that they did not read of.
pub const GOES_BACK: &str = "goes-back";

/// The form the person picks batches with: its `id`, which each box
/// names.
const PICK: &str = "pick";

/// The words that name a batch, as its anchor on the page and its value in
/// the form: its shape with its head's claim, or with an elaboration's
/// correlation id, whose head can change while it waits.
pub fn anchor(batch: &Batch) -> String {
    format!(
        "{}-{}",
        batch.shape.as_str(),
        batch.elaboration().unwrap_or(&batch.head.name)
    )
}

/// The link that reads a version: a narrative's page, else the claim's.
fn read_link(base: &str, named: &Named) -> String {
    let path = if named.kind == crate::claim::Kind::Narrative {
        "n"
    } else {
        "claims"
    };
    format!(
        "<a href=\"{base}/{path}/{target}\"><code>{target}</code></a>",
        target = escape(&named.target())
    )
}

/// Each version that a batch takes, folded: its kind and a link to it,
/// for a revision and an elaboration with its old words and its new.
fn versions_html(conn: &dyn Db, batch: &Batch, base: &str) -> Result<String, Failure> {
    let mut html = format!(
        "<details class=\"takes\"><summary>The {} {}</summary>\n<ul class=\"edges\">\n",
        if batch.takes.versions.len() == 1 {
            "1 version".to_owned()
        } else {
            format!("{} versions", batch.takes.versions.len())
        },
        if batch.remains().is_empty() {
            "that this sign takes"
        } else {
            "that wait together"
        }
    );
    for named in &batch.takes.versions {
        let _ = write!(
            html,
            "<li>{} {}",
            named.kind.as_str(),
            read_link(base, named)
        );
        let before = match (&batch.shape, &named.base) {
            (Shape::Revision | Shape::Elaboration, Some(base_version)) => {
                store::meant(conn, &named.name, base_version)?.map(|(statement, _)| statement)
            }
            _ => None,
        };
        match before {
            Some(before) => {
                let _ = write!(
                    html,
                    "<div class=\"diff\"><p class=\"o\"><del>{}</del></p><p class=\"w\">{}</p></div>",
                    escape(&before),
                    escape(&named.statement)
                );
            }
            None => {
                let _ = write!(html, "<br>{}", escape(&named.statement));
            }
        }
        html.push_str("</li>\n");
    }
    html.push_str("</ul></details>\n");
    Ok(html)
}

/// The narratives of other batches that a send back takes too, since each
/// includes a version that goes back, for the person to read before the key
/// signs (the-book-and-the-drawer-take-notes-and-send-them).
fn goes_back_html(narratives: &[Beside], base: &str) -> String {
    narratives
        .iter()
        .map(|with| {
            format!(
                "<p class=\"unheld\">A send back takes the narrative {} too, as {}.</p>\n",
                read_link(base, &with.named),
                escape(&with.why)
            )
        })
        .collect()
}

/// `notes`, those that a send back of a batch names, as the judge gives
/// them, for the batch's form: each with its claim and version, its
/// paragraph, its person and its words, and the field that names it to the
/// page, which signs no send back with a note that the form did not give
/// (a-note-takes-no-touch-and-the-end-of-a-round-takes-one); nothing where
/// there is none.
fn notes_html(notes: &[Shown]) -> String {
    if notes.is_empty() {
        return String::new();
    }
    let mut html =
        String::from("<p class=\"cmdl\">A send back carries:</p>\n<ul class=\"edges carried\">\n");
    for shown in notes {
        let note = &shown.note;
        let _ = write!(
            html,
            "<li><input type=\"hidden\" name=\"{NOTE}\" value=\"{}\"><code>{}@{}</code> ¶{} · {}",
            escape(&note.name),
            escape(&note.claim),
            escape(&note.version),
            note.paragraph,
            escape(&note.person),
        );
        if let Some(selected) = &note.selected {
            let _ = write!(
                html,
                "<p class=\"quote\">…{}<mark>{}</mark>{}…</p>",
                escape(&selected.before),
                escape(&selected.words),
                escape(&selected.after)
            );
        }
        let _ = writeln!(
            html,
            "<br>{}</li>",
            escape(&note.words).replace('\n', "<br>")
        );
    }
    html.push_str("</ul>\n");
    html
}

/// What the person reads before they accept `batch`, where Boom takes its
/// accept: each version that the accept leaves waiting, with why, and each
/// closed version that one of its versions rests on
/// (the-book-and-the-drawer-take-notes-and-send-them).
fn before_accept_html(conn: &dyn Db, batch: &Batch, base: &str) -> Result<String, Failure> {
    let mut html = String::new();
    if batch.refused() {
        return Ok(html);
    }
    for left in batch.remains() {
        let _ = writeln!(
            html,
            "<p class=\"unheld\">An accept leaves the {} {} waiting, as {}{}.</p>",
            left.named.kind.as_str(),
            read_link(base, &left.named),
            escape(&left.why),
            // Any other version waits for the narrative that brought it.
            if left.named.kind == crate::claim::Kind::Narrative {
                ": send it back or drop it"
            } else {
                ""
            }
        );
    }
    let accepts: Vec<_> = batch
        .takes
        .accepts()
        .into_iter()
        .map(Named::entry)
        .collect();
    for on in batch::rests_on_closed(conn, &accepts)? {
        let _ = writeln!(html, "<p class=\"unheld\">{}.</p>", escape(&on.words()));
    }
    Ok(html)
}

/// The fields that name to the page each version that the act of an
/// elaboration's form takes, and each version that its accept leaves
/// waiting, and, for a batch of any shape, each of `narratives`, those of
/// other batches that its send back takes.
fn versions_fields(batch: &Batch, narratives: &[Beside]) -> String {
    let versions = batch.takes.versions.iter().map(|named| (VERSION, named));
    let remains = batch.remains().iter().map(|left| (REMAINS, &left.named));
    versions
        .chain(remains)
        .filter(|_| batch.elaboration().is_some())
        .chain(narratives.iter().map(|with| (GOES_BACK, &with.named)))
        .map(|(field, named)| {
            format!(
                "<input type=\"hidden\" name=\"{field}\" value=\"{}\">\n",
                escape(&named.target())
            )
        })
        .collect()
}

/// The acts that end the round on `batch`: where `context` signs with
/// the key of Boom's settings, a form that sends `POST` to the page with
/// Accept, where Boom takes the batch, Send back with the count of the
/// notes that it names, and Drop, each of those notes above
/// the buttons ([`notes_html`]), after each narrative of another batch that
/// the send back takes ([`goes_back_html`]), and the page that it is on. It follows the
/// box of an act on the batch whose key waits, or that was not written, and
/// its reason holds the words that the person had given it where the page
/// keeps them (no-page-loses-what-a-person-has-typed). Otherwise the
/// commands of a send back and a drop, each naming each proposed version of
/// the batch
/// (boom-page-signs-the-acts-that-end-a-round-with-the-key-of-booms-settings,
/// booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch).
pub fn acts_html(batch: &Batch, waiting: &Waiting, context: &Context) -> String {
    let versions = batch.proposed();
    let (narratives, notes) = waiting.sent_back_with(batch);
    let goes_back = goes_back_html(&narratives, &context.base);
    match &context.signing {
        Signing::Settings { .. } => {
            let open = notes.len();
            let accept = if batch.refused() {
                ""
            } else {
                "<button name=\"act\" value=\"accept\">Accept</button>\n"
            };
            let at = anchor(batch);
            format!(
                "{asking}<form class=\"round\" method=\"post\" action=\"{base}/{ACT}\" data-at=\"{batch}\">\n<input type=\"hidden\" name=\"batch\" value=\"{batch}\">\n<input type=\"hidden\" name=\"back\" value=\"{back}\">\n<label>Why, for a send back with no open note or a drop <textarea name=\"reason\">{reason}</textarea></label>\n{versions}{goes_back}{carried}{accept}<button name=\"act\" value=\"send-back\">Send back, {open} open {notes}</button>\n<button name=\"act\" value=\"drop\">Drop</button>\n<span class=\"hint touch\">Your security key will ask for a touch.</span>\n</form>\n",
                asking = context.asking_at(&at),
                versions = versions_fields(batch, &narratives),
                carried = notes_html(&notes),
                base = context.base,
                batch = escape(&at),
                back = escape(&context.back),
                reason = escape(context.filled_at(&at).map_or("", |filled| filled.words.as_str())),
                notes = if open == 1 { "note" } else { "notes" },
            )
        }
        Signing::Given => {
            let targets = versions
                .iter()
                .map(|named| format!("{}@{}", named.name, named.version))
                .collect::<Vec<_>>()
                .join(" ");
            let key = context.signing.key_words();
            format!(
                "{goes_back}<p class=\"cmdl\">To send it back with its open notes, or to drop it:</p>\n<pre class=\"command\">{}</pre>\n<pre class=\"command\">{}</pre>\n",
                escape(&format!("boom reject {targets} --send-back{key}")),
                escape(&format!("boom reject {targets} --drop{key}")),
            )
        }
    }
}

/// What the page of each version of a context that the accept of `batch`
/// takes says of the paths that get a lighter tier by its accept, each after a link to
/// the version; nothing for a batch that takes no context.
pub fn lighter_tiers_html(conn: &dyn Db, batch: &Batch, base: &str) -> Result<String, Failure> {
    let mut html = String::new();
    for named in batch
        .takes
        .accepts()
        .into_iter()
        .filter(|named| named.kind == crate::claim::Kind::Context)
    {
        let state = store::load_state_for(conn, &Scope::names([named.name.as_str()]))?;
        let tiers = state
            .holding(&named.name, &named.version)
            .and_then(|claim| Tiers::of(claim, claim.version(&named.version)?))
            .ok_or_else(|| {
                Failure::not_run(format!("the tables hold no context {}", named.target()))
            })?;
        let _ = write!(
            html,
            "<div class=\"tiers\"><p class=\"read\">The context {}:</p>\n{}</div>\n",
            read_link(base, named),
            lighter_html(&tiers.lighter)
        );
    }
    Ok(html)
}

/// One batch on the page, with the acts that end its round and, on the view
/// "Waiting on you", its box, checked where `picked` says so; no box where
/// `picked` is none.
pub fn batch_html(
    conn: &dyn Db,
    batch: &Batch,
    waiting: &Waiting,
    context: &Context,
    picked: Option<bool>,
) -> Result<String, Failure> {
    let base = &context.base;
    let shape = batch.shape.as_str();
    let binds = crate::context::binds_words(&batch.repositories, &[]);
    let mut html = format!(
        "<section class=\"wait {shape}\" id=\"{id}\">\n<p class=\"hd\"><span class=\"shape\">{shape}</span> proposed by {by} · binds {binds}</p>\n<h3>{title}</h3>\n",
        id = escape(&anchor(batch)),
        by = escape(&actor_words(&batch.proposer)),
        binds = escape(&binds),
        title = escape(&batch.title),
    );
    let why = match batch.shape {
        Shape::Elaboration => format!(
            "Each proposed version of <a href=\"{base}{}\">one elaboration</a>, <code>{}</code>, and each proposed claim that a narrative among them includes.",
            made_in::path(batch.elaboration().unwrap_or_default()),
            escape(batch.elaboration().unwrap_or_default())
        ),
        Shape::Narrative => format!(
            "The narrative {}, with each proposed claim it includes, each at its paragraph.",
            read_link(base, &batch.head)
        ),
        Shape::Revision => format!(
            "Each proposed version whose cause is {}, and the cause{}.",
            read_link(base, &batch.head),
            if batch.head.status == crate::judge::Status::Proposed {
                ""
            } else {
                ", accepted already"
            }
        ),
        Shape::Ruling => format!(
            "One {} that no waiting narrative includes and that names no cause: {}.",
            batch.head.kind.as_str(),
            read_link(base, &batch.head)
        ),
    };
    let _ = writeln!(
        html,
        "<p class=\"counts\">{}</p>\n<p class=\"read\">{why}</p>",
        escape(&batch.counts())
    );
    html.push_str(&versions_html(conn, batch, base)?);
    html.push_str(&before_accept_html(conn, batch, base)?);
    html.push_str(&leaving_html(
        &batch.leaves_force,
        &takes_words(batch.leaves_force.len()),
        batch.takes.accepts().len() == 1,
        base,
    ));
    // Before the batch's acts, so that no person accepts a lighter tier
    // unseen.
    html.push_str(&lighter_tiers_html(conn, batch, base)?);
    match batch::command(batch, &context.signing) {
        Some(command) => {
            let _ = writeln!(
                html,
                "<p class=\"cmdl\">In your terminal, with your key: Boom lists each version before the key signs.</p>\n<pre class=\"command\">{}</pre>",
                escape(&command)
            );
            if let Some(picked) = picked {
                let _ = writeln!(
                    html,
                    "<label class=\"pick\"><input type=\"checkbox\" form=\"{PICK}\" name=\"{PICK}\" value=\"{}\"{}> Pick this batch</label>",
                    escape(&anchor(batch)),
                    if picked { " checked" } else { "" }
                );
            }
        }
        None => {
            let _ = writeln!(
                html,
                "<p class=\"unheld\">Boom refuses this accept: {}.</p>",
                escape(batch.refusal.as_deref().unwrap_or_default())
            );
        }
    }
    html.push_str(&acts_html(batch, waiting, context));
    html.push_str("</section>\n");
    Ok(html)
}

/// Each batch that Boom takes alone and that one command leaves out, as
/// the judge refuses it with the batches before it; a batch that Boom
/// refuses alone says so in its own section.
fn left_out_html(left_out: &[(&Batch, String)]) -> String {
    let mut html = String::new();
    for (batch, why) in left_out.iter().filter(|(batch, _)| !batch.refused()) {
        let _ = write!(
            html,
            "<p class=\"unheld\">Left out of this sign: the {} <code>{}</code>, as Boom refuses it with the batches before it: {}. Accept it in a sign of its own.</p>",
            batch.shape.as_str(),
            escape(&batch.name()),
            escape(why)
        );
    }
    html
}

/// The sidebar: each batch, with the number of versions it takes.
fn side(batches: &[Batch]) -> String {
    let mut html = String::from("<p class=\"part\">Waiting on you</p>\n<ul>\n");
    for batch in batches {
        let _ = writeln!(
            html,
            "<li><a href=\"#{}\">{}<span class=\"n\">{}</span></a></li>",
            segment(&anchor(batch)),
            escape(&batch.head.name),
            batch.takes.versions.len()
        );
    }
    html.push_str("</ul>\n");
    html
}

/// How the page says the key is named: from Boom's settings, or with
/// `--key`, and the one line of the settings that names it.
fn signing_html(context: &Context) -> String {
    let file = context.settings.as_ref().map_or_else(
        || "Boom's settings".to_owned(),
        |file| format!("<code>{}</code>", escape(&file.display().to_string())),
    );
    match &context.signing {
        Signing::Settings { person } => format!(
            "<p class=\"hint\">Each command signs with the key of {} that {file} names: it takes no <code>--key</code>.</p>\n",
            escape(person)
        ),
        Signing::Given => format!(
            "<p class=\"hint\">Each command takes your key with <code>--key</code>. One line in {file} names your key, and the program that gives its passphrase where it has one, and then no command takes <code>--key</code>:</p>\n<pre class=\"command\">key = {{ path = \"~/.ssh/&lt;your key&gt;\", askpass = \"&lt;program&gt;\" }}</pre>\n"
        ),
    }
}

/// The page `<base>/waiting`, with the batches that `fields` pick.
pub fn waiting_page(
    conn: &dyn Db,
    fields: &[(String, String)],
    context: &Context,
) -> Result<String, Failure> {
    let waiting = batch::waiting(conn, context.signing.person())?;
    let batches = &waiting.batches;
    let wanted: Vec<&str> = fields
        .iter()
        .filter(|(name, _)| name == PICK)
        .map(|(_, value)| value.as_str())
        .collect();
    let picked: Vec<&Batch> = batches
        .iter()
        .filter(|batch| !batch.refused() && wanted.contains(&anchor(batch).as_str()))
        .collect();
    let together = waiting.together(picked.iter().copied());
    let every = waiting.together(batches);
    let (entry, _) = store::head_entry(conn)?;
    let base = &context.base;
    let mut main = String::from("<h1>Waiting on you</h1>\n");
    if batches.is_empty() {
        main.push_str("<p>Nothing waits on you: no version is proposed.</p>\n");
    } else {
        let versions = every.versions();
        let _ = writeln!(
            main,
            "<p class=\"hint\">{} {}, {} {}. Each batch is one command, which your key signs one time. Nothing here binds work until you accept it.</p>",
            batches.len(),
            if batches.len() == 1 { "batch" } else { "batches" },
            versions.len(),
            if versions.len() == 1 { "version" } else { "versions" },
        );
        main.push_str("<div class=\"how\"><p>Boom computes each batch from the log's links, and no agent makes one:</p><ul><li>an elaboration: the proposed versions of one correlation id, two or more, and the proposed versions that a narrative among them includes</li><li>a narrative: it and the proposed versions it includes</li><li>a revision: the proposed versions that name one cause, and the cause</li><li>a ruling: one proposed version that no waiting narrative includes and that names no cause</li></ul></div>\n");
        main.push_str(&signing_html(context));
        if let Some(command) =
            batch::accept_command(together.taken.iter().copied(), &context.signing)
        {
            let _ = writeln!(
                main,
                "<div class=\"total yours\" id=\"picked\"><p>The {} you picked, in one sign:</p><pre class=\"command\">{}</pre>{}</div>",
                if together.taken.len() == 1 {
                    "1 batch".to_owned()
                } else {
                    format!("{} batches", together.taken.len())
                },
                escape(&command),
                left_out_html(&together.left_out)
            );
        }
        if let Some(command) = batch::accept_command(every.taken.iter().copied(), &context.signing)
            .filter(|_| batches.len() > 1)
        {
            let _ = writeln!(
                main,
                "<div class=\"total\"><p>Each batch that Boom does not refuse, the {}, in one sign:</p><pre class=\"command\">{}</pre>{}<p>Boom lists each version before the key signs, and <code>boom accept --waiting</code> lists the batches.</p></div>",
                if versions.len() == 1 {
                    "1 version".to_owned()
                } else {
                    format!("{} versions", versions.len())
                },
                escape(&command),
                left_out_html(&every.left_out)
            );
        }
        let _ = writeln!(
            main,
            "<form id=\"{PICK}\" class=\"pick\" method=\"get\" action=\"{base}/waiting#picked\"><p>Pick the batches to accept below, then <button type=\"submit\">Give one command for the batches I pick</button></p></form>"
        );
        for batch in batches {
            let picked = picked.iter().any(|one| std::ptr::eq(*one, batch));
            main.push_str(&batch_html(conn, batch, &waiting, context, Some(picked))?);
        }
        let _ = writeln!(
            main,
            "<p class=\"pick\"><button type=\"submit\" form=\"{PICK}\">Give one command for the batches I pick</button></p>"
        );
    }
    // The box that the page script shows at a batch's form that it sends.
    if !batches.is_empty() && matches!(context.signing, Signing::Settings { .. }) {
        main.push_str(&context.asking_template());
    }
    let page = Shell {
        title: "Waiting on you",
        entry,
        base,
        view: Some(WAITING),
        side: (!batches.is_empty()).then(|| side(batches)),
        query: "",
        waiting: batches.len(),
        // It holds the page while an act's key waits
        // (boom-pages-own-script-runs-on-a-narratives-page-a-claims-page-and-waiting-on-you).
        script: true,
        unsent: context.unsent,
        stopped: context.stopped.as_ref(),
        back: &context.back,
    };
    Ok(shell(&page, &main))
}
