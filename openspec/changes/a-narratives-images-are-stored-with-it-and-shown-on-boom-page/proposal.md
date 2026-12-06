## Why

A narrative shows its design with diagrams and examples
(`a-narrative-shows-its-design-with-diagrams-and-examples`). A Mermaid
block is text in the body, and boom keeps it and draws it already. A
drawn diagram, a screenshot or a mockup is an image, and boom keeps no
image of a narrative: `boom page` gives an image as its words alone.
The person ruled that a narrative's images are blobs of its entry,
named by their fingerprint, so the person's signature covers them and
every copy of the drive's store holds them
(`a-narratives-images-are-blobs-signed-with-its-body`).

## What Changes

- **An image beside the body.** `boom propose narrative --body <file>`
  reads each image that the body names by a relative path in the folder
  of the file. Boom keeps each image as a blob, by the SHA-256 of its
  bytes, and writes its address as `blob:sha256-<hex>` in the body that
  it keeps. The file on the disk does not change.
- **The four types.** An image is SVG, PNG, JPEG or WebP, of 1 MiB or
  less, by its bytes. Boom refuses another type, a larger file, a file
  that it cannot read, a path that leaves the folder of the body, and an
  address of another host, and names each one.
- **A kept image named again.** A body that names `blob:sha256-<hex>`,
  such as the body that `boom show` gives, names an image that the
  store holds. Boom refuses a `blob:` address of a blob that the store
  does not hold.
- **The version names its images.** A narrative's version names the
  fingerprint of each image of its body in `images`, in the order of the
  body, each one time. `images` is part of the version's content, so the
  version and the person's signature cover it. The event of the entry
  carries each image that no event before it carries, so each copy of
  the store holds it, and an image that two versions name is stored one
  time.
- **Rule set 3.** Boom writes each new entry under rule set 3, which
  brings one rule: only a narrative's version names images. A version of
  rule set 2 or earlier that names images counts for nothing.
- **An event fits the sync.** Boom refuses to commit an event, alone or
  through `boom host`, that LiveStore's sync to Boomdrive Cloud cannot
  carry in one push, and names its size. Base64 makes an image one third
  larger in its event, so an image of 1 MiB does not fit, and the
  images of one version share the limit.
- **An image is one paragraph.** A paragraph whose content is one
  image alone is a paragraph of the kind `image`.
- **The page shows the image.** `boom page` gives each image that the
  version names as `<img>` with its words as `alt`, and serves its bytes
  under the token at `<base>/images/sha256-<hex>`, with the type that
  its bytes give. A response of an image has a policy under which a
  script inside an SVG never runs. The page's policy allows an image of
  the page's own origin, and the page still loads nothing from another
  host.
- **BREAKING:** an older boom judges no entry of rule set 3: it says
  that a newer boom judges it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `narratives`: a narrative's images are read beside its body, kept as
  blobs and named in its version; an image alone is a paragraph of the
  kind `image`.
- `narrative-page`: the page shows each image of a version, boom serves
  an image under the token with a policy of its own, and the page's
  policy allows an image of its own origin.
- `ledger-events`: boom commits no event that LiveStore's sync cannot
  carry in one push.
- `record-log`: boom writes rule set 3, which brings the rule that only
  a narrative's version names images.
- `claim-versions`: a narrative's images are part of its version's
  content.

## Impact

- `crates/boom`: `claim.rs` (the field `images` of a version and its
  fingerprint), `entry.rs` (the blobs that an entry names), `judge.rs`
  (rule set 3), a new `image.rs` (the type of an image by its bytes),
  `cli.rs` (`boom propose` reads, checks and names the images, and
  `boom show --json` gives `images`), `narrative.rs` (the kind `image`),
  `store.rs` and `host.rs` (the limit of an event), `page.rs` (the
  `<img>`, the route, the policies), and the tests in
  `crates/boom/src/tests/`.
- `Cargo.toml` of the crate: `livestore-sync-cf`, at the source and
  revision of LiveStore's crates that boom takes already, for its limit
  of a push. Weir's resident builds it already, so `Cargo.lock` gains no
  package.
- The schema in `schema/v1/` does not change: an image is a blob, and
  the signed part is one string.
- `plugins/claude-code/skills/writing-narratives/SKILL.md`: an agent
  puts an image beside the body and names it by its path.
- `README.md` and `CLAUDE.md`: a narrative's images.
- Boomdrive Cloud's page of the drive's `boom` store reads the same
  blobs from the same events. This change makes no change there.
