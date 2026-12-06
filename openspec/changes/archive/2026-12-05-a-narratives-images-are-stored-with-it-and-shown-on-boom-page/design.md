## Context

A narrative's body is UTF-8 Markdown that boom keeps as a blob, by its
fingerprint, and a version names the body by that fingerprint
(`narratives`). Each entry is one event of the drive's `boom` store.
Its arguments hold the signed part as one string, the signature, and
each blob that the entry names and that no event before it carries
(`booms-event-holds-the-signed-part-as-written-and-its-new-blobs`,
`ledger-events`). `Entry::blobs_named` gives the blobs that an entry
names: a proposal's body and the files of its origin, and the files of
a change record. The store counts for nothing an entry that names a
blob that no event carries.

The page writes each paragraph with `html_of`, which gives a body's raw
HTML as text and each image as its words, `[image: <words>]`, with no
address. The policy of each response is `default-src 'none';
script-src 'self'; style-src 'unsafe-inline'; form-action 'self'`, so
a browser loads no image at all.

LiveStore's sync to Boomdrive Cloud, `livestore-sync-cf` at the
revision that weir's resident takes, splits a push into requests of
900 000 bytes at most (`MAX_TRANSPORT_PAYLOAD_BYTES`), and fails where
one event alone is larger. Boom writes a blob into its event in base64,
which is one third larger than the bytes. One image of 1 MiB is
1 398 104 bytes in its event, so no copy of the store but the first
would hold it.

No other tool of the family keeps an image in its store. Boomdrive
Cloud's page of the drive's `boom` store reads the same events, so it
gets the same blobs with no change to an entry. timber keeps images of
containers, which are another thing, and no claim of timber binds boom.

This design keeps these claims of the store:

- `a-narratives-images-are-blobs-signed-with-its-body`: the decision
  that this change builds, each point of its outcome as written.
- `a-narrative-shows-its-design-with-diagrams-and-examples`: an image
  is a diagram that a narrative shows.
- `booms-event-holds-the-signed-part-as-written-and-its-new-blobs`: an
  image is carried by the event of the entry that names it first, and
  `schema/v1/` does not change.
- `an-entry-is-judged-by-the-rules-it-was-written-under`: the rule that
  only a narrative names images comes with rule set 3.
- `events-are-appended-never-changed` and `views-computed-from-the-ledger`:
  the page finds an image in the `versions` table, which the store's
  materializers compute from the log. No new table holds images.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`:
  `livestore-sync-cf` comes at the source and revision of the LiveStore
  crates that boom takes.
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive`: each
  store can sync later, so the limit of an event holds for each store.
- `wrong-input-is-one-table-of-cases-for-each-input` and
  `a-rule-over-every-input-is-one-property-test`: the refusals of an
  image are one table of cases, and the rewrite of a body is one
  property test.
- `no-task-reads-markdown`: no test reads the skill or the pages that
  this change edits.
- `boom-page-shows-each-figure-full-screen-and-steps-through-them`: an
  image of this change is a figure that the viewer of that decision
  shows. Its change builds the viewer.

The design makes two decisions, which this change proposes to Boom:
`a-narratives-version-names-its-images` and
`boom-commits-no-event-larger-than-one-push-of-the-sync`.

## Goals / Non-Goals

**Goals:**

- An agent puts an image file beside a narrative's body, and one
  `boom propose` keeps it, signed with the version.
- Each copy of the drive's store holds each image that a version
  names.
- `boom page` shows each image of a version, and no script inside an
  SVG runs.

**Non-Goals:**

- The viewer of a figure over the whole window, and its keys. The
  change of `boom-page-shows-each-figure-full-screen-and-steps-through-them`
  builds it.
- An image in a body of another kind than a narrative.
- `boom show --artifact` for an image. The body names each image by its
  fingerprint, and the page serves it.
- Boomdrive Cloud's page. It reads the same blobs in its own code.

## Decisions

### The version names its images in `images`

`Proposal` gets `images: Vec<String>`, each fingerprint 64 lowercase
hexadecimal characters, in the order of the body, each one time. It is
written only where it holds one, so each version of today keeps its
JSON and its fingerprint. `Proposal::fingerprint` puts `images` in the
content, so the version and the signature cover it, beside the body's
fingerprint, whose bytes name each image again. `Entry::blobs_named`
gives the images after the body and the files of the origin, so the
store carries each image in the event of the entry that names it first,
and counts for nothing an entry whose image no event carries.

```mermaid
flowchart LR
  file["narrative.md + parts.svg"] -->|boom propose| body["kept body: blob:sha256-…"]
  body -->|fingerprint| version["version: body, images"]
  version -->|signed part| event["v1.Proposed: signed, signature, blobs"]
  event -->|sync| copies["each copy of the store"]
  copies -->|GET images/sha256-…| page["boom page: img"]
```

The version that this gives, as `boom show <name>@<version> --json`
writes it:

```json
{
  "kind": "narrative",
  "statement": "Boom, end to end",
  "body": "# The parts\n\n![The parts](blob:sha256-9a41c3…)\n\n![The flow](blob:sha256-e07b2d…)\n",
  "images": [
    "9a41c3…",
    "e07b2d…"
  ]
}
```

Alternatives:

- **The judge reads each `blob:` address of the body.** Not taken:
  `blobs_named` and the judge read the signed part alone, and never a
  blob's bytes. A body read in the judge would tie each replay to the
  Markdown parser.
- **Each image as a file of `--origin`.** Not taken: an origin is where
  a version came from, and `boom show` gives it as an edge. An image is
  part of the version.

This is `a-narratives-version-names-its-images`, proposed.

### Rule set 3

`judge::RULES` becomes 3, with `const IMAGES: u32 = 3`. Under rule set 3,
`check_proposal` refuses a version of another kind than `narrative`
with `images`: "only a narrative names images". Under rule set 2 or
earlier, it refuses a version with `images`: "a version names images
from rule set 3". A version of rule set 2 or earlier with no images
counts as before.

Alternative: **no new rule set.** Not taken. An older boom's
`deny_unknown_fields` cannot read a version with `images`, so two copies
would count the entry differently with no reason given. Under rule
set 3, an older boom says that a newer boom judges the entry, and the
rule that only a narrative names images holds only for the entries
after it.

### `boom propose` reads the images and writes the kept body

For a narrative, after it reads the body, `boom propose` parses it with
`pulldown_cmark` and its offsets, as `narrative::paragraphs` does. For
each image and each link reference definition that an image uses, it
takes the destination:

- A relative path: boom joins it to the folder of the body file, takes
  the canonical path, and refuses it where it is not in that folder or
  under it, so `..` and a symbolic link out of the folder are refused.
  It reads the file's bytes.
- `blob:sha256-<hex>`: boom reads the blob from the store. It refuses
  the address where the store holds no such blob.
- Any other address, absolute or with a scheme: refused.

`image::kind(bytes)` gives the type of the bytes or none. Boom refuses
none, and a file of more than 1 048 576 bytes, with the address and the
reason. Boom then writes the kept body: the bytes of the file, with each
destination that was a path replaced by `blob:sha256-<hex>` at its
offsets, and no other byte changed. The kept body's fingerprint is the
version's `body`. The blobs of the entry are the kept body, each image
that a path named, and the files of the origin. The table of refusals is
one test of cases, and the rewrite is one property test: for bodies
made from a seed, with images of each type at each place, the kept body
with each `blob:sha256-<hex>` put back as its path is the file, byte
for byte.

The MCP tool `propose` runs the same command with the same `body`
path, so it reads the images with no change.

Alternative: **write the body again from the parser's events.** Not
taken: it changes the author's bytes, and each paragraph's fingerprint
with them.

### The type of an image comes from its bytes

A new module `crates/boom/src/image.rs` holds `kind(bytes)`, used by
`boom propose` and by the page:

| Type | Bytes | Served as |
|---|---|---|
| PNG | `89 50 4E 47 0D 0A 1A 0A` first | `image/png` |
| JPEG | `FF D8 FF` first | `image/jpeg` |
| WebP | `RIFF` at 0 and `WEBP` at 8 | `image/webp` |
| SVG | UTF-8 whose first element, after a byte order mark, white space, an XML declaration, comments and a `DOCTYPE`, is `svg` | `image/svg+xml` |

It adds no dependency. A file's name never sets a type.

### An event fits one push of the sync

`crates/boom/Cargo.toml` takes `livestore-sync-cf`, at the source and
revision of `livestore`, and boom names
`EVENT_LIMIT = MAX_TRANSPORT_PAYLOAD_BYTES - 16 * 1024`, 883 616 bytes.
The 16 KiB holds the push's envelope: the store's id, the sync's token,
the backend's id, the event's name, numbers, client id and session id.
Boom checks the length of an event's arguments, written as JSON, where
it checks the event against its schema, before each commit alone and in
`boom host`. A refusal names the size and the limit. `boom propose`
makes the same check before a key signs, with room for the signature,
so the person never signs an entry that boom then refuses.

```console
$ boom propose narrative boom-end-to-end "Boom, end to end" --body narrative.md --provenance run-1
boom: refused: the event of this entry is 1 066 214 bytes, and one push of the sync takes 883 616 at most: its images are parts.svg (412 003 bytes) and flow.png (388 120 bytes)
```

Alternatives:

- **The decision's 1 MiB alone.** Not taken: an image of more than
  about 660 000 bytes, or several smaller ones, would stay in the first
  copy, against "every copy of the store holds them".
- **A blob in an event of its own.** Not taken by
  `booms-event-holds-the-signed-part-as-written-and-its-new-blobs`: it
  gives each later entry a new number.
- **A larger push in LiveStore's sync.** Not boom's to change: the
  limit comes from the requests that Boomdrive Cloud takes.

The limit of 1 MiB of an image stays as the decision gives it. The
limit of an event is lower than one image of 1 MiB in base64, so the
largest image that one version carries is about 660 000 bytes, less its
body and its other images. This is
`boom-commits-no-event-larger-than-one-push-of-the-sync`, proposed.

### An image alone is a paragraph of the kind `image`

`narrative::kind` stays as it is. Where a paragraph of the kind `text`
closes, `narrative::paragraphs` gives it the kind `image` when its
events are one image and white space alone. Its number and its
fingerprint do not change, so each note still names its paragraph.

### The page shows an image and serves it

`html_of` takes the images of the version. An image whose destination
is `blob:sha256-<hex>`, with `<hex>` in the images, becomes
`<img src="<base>/images/sha256-<hex>" alt="<words>">`. Each other image
stays `[image: <words>]`. A claim's body on the page and on the claims
view has no images, so each of its images stays words.

`Server::answer` serves `GET` and `HEAD` of `images/sha256-<hex>`.
It reads the blob only where a version of a narrative names it:

```sql
SELECT 1 FROM versions v, json_each(v.proposal, '$.images') i
WHERE i.value = ? LIMIT 1
```

It answers 404 where none does, or where `image::kind` gives none or the
blob is larger than 1 MiB. A `Reply` gets its own policy, so an image
has `default-src 'none'; style-src 'unsafe-inline'; sandbox`: an SVG
opened alone in the browser runs no script, and an SVG in `<img>` runs
none in any browser. The page's policy gains `img-src 'self'`.

```text
Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; img-src 'self'; form-action 'self'
```

## Risks / Trade-offs

- [An older boom judges no entry of rule set 3] → Each machine takes
  boom and its plugin at one version from boom's flake
  (`a-boom-release-is-a-tag-on-a-release-commit-and-its-flake-gives-boom-and-its-plugin-at-one-version`),
  and an older boom names the reason for each entry that it leaves out.
- [The limit of an event is lower than the decision's 1 MiB] → The
  refusal names each image and its size, and the skill
  `writing-narratives` tells an agent to keep an image small: SVG for a
  diagram, and a cut PNG or WebP for a screenshot.
- [The limit refuses a change record or an origin file that it took
  before] → Such an event cannot sync, and the refusal names its size.
  `boom import ledger` commits through the same check, so it refuses
  an old entry of that size too.
- [The figure viewer's change modifies the same requirement, "The page
  runs nothing from a body or another host"] → Both changes land in one
  bolt. The second one to archive carries both: `img-src 'self'` and
  the viewer's script.
- [An SVG can be large text with no picture] → The 1 MiB limit and the
  limit of an event hold it, and the page serves it as an image alone.

## Migration Plan

Each version of today names no image, so its JSON, its fingerprint and
its judgment do not change, and the store needs no step. A release of
boom with rule set 3 writes each new entry under it.
