//! `boom page` through the binary: its line, the page at the URL that
//! the line gives, and the script whose length the response gives; and
//! the page script in a browser, which the pinned Playwright drives. The
//! other tests of the page run in the crate, each request sent to the
//! server's answer, in src/tests/page.rs.

use super::support;

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};

use boom::page::POLICY;
use boom::sign::Keys as _;
use serde_json::Value;
use support::{Place, NARRATIVE};

/// `boom page`'s main path, through the binary: its line, the page at
/// the URL that the line gives, and the script whose length the
/// response gives, never in chunks.
#[test]
fn the_page_served() {
    let _slot = super::slot();
    let place = Place::new();
    let v1 = one_narrative(&place, &[]);
    let (_ends, port, line) = served(&place, &[NAME]);
    let prefix = format!("Boom: page of {NAME}@{v1} at http://127.0.0.1:{port}/");
    assert!(line.starts_with(&prefix), "{line:?}");
    let path = &line.trim_end()[prefix.len() - 1..];
    let token = &path[1..path[1..].find('/').unwrap() + 1];
    assert_eq!(token.len(), 32, "{line:?}");
    assert_eq!(&path[token.len() + 1..], format!("/n/{NAME}"), "{line:?}");
    let get = |path: &str| {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).unwrap();
        let split = raw.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let head = String::from_utf8_lossy(&raw[..split]).into_owned();
        (head, raw[split + 4..].to_vec())
    };
    let (head, body) = get(path);
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    assert!(
        head.contains(&format!("Content-Security-Policy: {POLICY}")),
        "{head}"
    );
    assert!(
        head.contains(
            "Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'unsafe-inline'; img-src 'self'; form-action 'self'"
        ),
        "{head}"
    );
    assert!(String::from_utf8_lossy(&body).contains(&format!("{NAME}@{v1}")));
    let (head, body) = get(&format!("/{token}/mermaid-11.17.2.min.js"));
    let script = mermaid_file("mermaid.min.js");
    assert!(
        head.contains(&format!("Content-Length: {}", script.len())),
        "{head}"
    );
    assert!(!head.to_lowercase().contains("chunked"), "{head}");
    assert!(body == script);
}

/// The child `boom page`, which ends when the test ends, passed or
/// failed.
struct Ends(Child);

impl Drop for Ends {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// `boom page <args> --no-open` on a free port of `127.0.0.1`, on the
/// place's store: the child, its port and the line that it printed.
fn served(place: &Place, args: &[&str]) -> (Ends, u16, String) {
    served_with_env(place, args, &[])
}

/// [`served`], with `vars` in the environment of `boom page`.
fn served_with_env(place: &Place, args: &[&str], vars: &[(&str, &str)]) -> (Ends, u16, String) {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut child = Command::new(env!("CARGO_BIN_EXE_boom"))
        .arg("page")
        .args(args)
        .args(["--no-open", "--port", &port.to_string()])
        .args(["--store", &place.store_arg()])
        .current_dir(place.dir.path())
        .env_remove("BOOM_REPOSITORY")
        .env("XDG_CONFIG_HOME", place.dir.path().join("config"))
        .envs(vars.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let ends = Ends(child);
    let mut line = String::new();
    BufReader::new(stdout).read_line(&mut line).unwrap();
    (ends, port, line)
}

/// What boom's page script does in a browser, the viewer of the figures
/// and the keys of the page: `boom page` through the binary, on the book
/// that [`figures_book`] makes, and
/// `crates/boom/tests/browser/figures.spec.cjs`, each case a test of its
/// own, run by the Playwright of devenv.nix in its Chromium. It
/// fails with Playwright's output where Playwright fails or is missing,
/// and it never skips.
#[test]
fn the_figures_in_a_browser() {
    let _slot = super::slot();
    let place = Place::new();
    figures_book(&place);
    let (_ends, port, line) = served(&place, &[]);
    let prefix = format!(" at http://127.0.0.1:{port}/");
    let at = line.find(&prefix).unwrap_or_else(|| panic!("{line:?}"));
    let path = &line.trim_end()[at + prefix.len()..];
    let token = path.split('/').next().unwrap();
    assert_eq!(token.len(), 32, "{line:?}");
    playwright(
        &place,
        "figures.spec.cjs",
        &[("BOOM_PAGE_BASE", format!("http://127.0.0.1:{port}/{token}"))],
    );
}

/// Runs the Playwright tests of `spec`, a file of
/// `crates/boom/tests/browser/`, with `vars`, and fails with Playwright's
/// output where Playwright fails or is missing.
fn playwright(place: &Place, spec: &str, vars: &[(&str, String)]) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ran = Command::new("playwright")
        .args([
            "test",
            "--config",
            "crates/boom/tests/browser/playwright.config.cjs",
            spec,
        ])
        .current_dir(&root)
        .envs(vars.iter().map(|(name, value)| (*name, value.as_str())))
        .env("BOOM_PAGE_RESULTS", place.dir.path().join("playwright"))
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|error| {
            panic!("Playwright did not run: {error}; the devenv shell gives it, `devenv shell -- cargo test -p boom-program`")
        });
    assert!(
        ran.status.success(),
        "Playwright failed, {}:\n{}\n{}",
        ran.status,
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
}

/// The stand-in of the person's `ssh-keygen` with a security key, which
/// `boom page` finds first on its `PATH`. As `ssh-sk-helper` does, it
/// holds the key while it runs: a second one while it runs ends with
/// "Couldn't sign message: device not found". It writes the act to `<pid>.act` and waits until the test
/// has written its signature to `<pid>.sig` and the person has touched
/// the key, the file `touched`, which it takes.
const STAND_IN: &str = r#"#!/bin/sh
dir="$BOOM_TEST_KEY"
if [ -e "$dir/held" ] && kill -0 "$(cat "$dir/held")" 2>/dev/null; then
  cat > /dev/null
  echo "Couldn't sign message: device not found" >&2
  exit 255
fi
echo $$ > "$dir/held"
cat > "$dir/$$.part" && mv "$dir/$$.part" "$dir/$$.act"
echo "Confirm user presence for key ED25519-SK" >&2
while [ ! -s "$dir/$$.sig" ] || ! mv "$dir/touched" "$dir/$$.touched" 2>/dev/null; do
  sleep 0.05
done
cat "$dir/$$.sig"
rm -f "$dir/held"
"#;

/// The body of the narrative of the browser test of the note form.
const NOTED: &str = "Paragraph one says what a drive is.\n\nParagraph two says who keeps the log of a drive.\n\nParagraph three says that a record never holds its status.\n\nParagraph four says what an agent proposes.\n\nParagraph five says what a person accepts.\n";

/// What a person does with the note form in a browser, which asks for no
/// key, and what the page does while the key of a drop waits for a touch:
/// `boom page --touch-for 6`
/// through the binary, whose key's program is [`STAND_IN`], and
/// `crates/boom/tests/browser/notes.spec.cjs`, each case a test of its
/// own, run by the Playwright of devenv.nix in its Chromium. The test
/// signs each act that the stand-in writes with chuck's key, and the
/// spec touches the key
/// (a-note-takes-no-touch-and-the-end-of-a-round-takes-one,
/// what-a-person-does-on-a-page-is-proved-in-a-browser,
/// an-act-a-page-lets-go-leaves-nothing-running).
#[test]
fn the_note_form_in_a_browser() {
    use std::os::unix::fs::PermissionsExt as _;
    let _slot = super::slot();
    let place = Place::new();
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    let story = version(&place.narrative(NAME, TITLE, NOTED, &["--repository", "boom"]));
    let bin = place.dir.path().join("bin");
    let key = place.dir.path().join("key");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&key).unwrap();
    let program = bin.join("ssh-keygen");
    std::fs::write(&program, STAND_IN).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();

    // The test signs each act that the stand-in writes, as the key would.
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let signs = {
        let (stop, key, keys) = (
            std::sync::Arc::clone(&stop),
            key.clone(),
            place.keys.clone(),
        );
        let chuck = boom::sign::Key::at(&chuck);
        std::thread::spawn(move || {
            while !stop.load(std::sync::atomic::Ordering::SeqCst) {
                for entry in std::fs::read_dir(&key).unwrap().flatten() {
                    let path = entry.path();
                    if path.extension().is_some_and(|extension| extension == "act")
                        && !path.with_extension("sig").exists()
                    {
                        let act = std::fs::read(&path).unwrap();
                        let signature = keys
                            .signer(&chuck)
                            .unwrap()
                            .sign(boom::sign::NAMESPACE, &act)
                            .unwrap();
                        std::fs::write(path.with_extension("part-sig"), signature).unwrap();
                        std::fs::rename(
                            path.with_extension("part-sig"),
                            path.with_extension("sig"),
                        )
                        .unwrap();
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        })
    };

    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let (_ends, port, line) = served_with_env(
        &place,
        &[NAME, "--touch-for", "6"],
        &[
            ("PATH", path.as_str()),
            ("BOOM_TEST_KEY", &key.display().to_string()),
        ],
    );
    let prefix = format!(" at http://127.0.0.1:{port}/");
    let at = line.find(&prefix).unwrap_or_else(|| panic!("{line:?}"));
    let token = line.trim_end()[at + prefix.len()..]
        .split('/')
        .next()
        .unwrap()
        .to_owned();
    playwright(
        &place,
        "notes.spec.cjs",
        &[
            ("BOOM_PAGE_BASE", format!("http://127.0.0.1:{port}/{token}")),
            ("BOOM_PAGE_TARGET", format!("{NAME}@{story}")),
            ("BOOM_TEST_KEY", key.display().to_string()),
        ],
    );
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    signs.join().unwrap();
}

/// The claim of the browser's test of the forms: a proposed assumption
/// whose body has three paragraphs, which waits as a ruling.
const FORMS: &str = "a-page-keeps-what-a-person-typed";

/// Its body.
const FORMS_BODY: &str = "Paragraph one says what a page is.\n\nParagraph two says what a form holds.\n\nParagraph three says what a key signs.\n";

/// What a person does with the forms of a claim's page and of the view
/// "Waiting on you" in a browser, while the key waits, at its bound and
/// when it fails, at the width `width`, `phone` or `desktop`: `boom page
/// --touch-for 4` through the binary, which signs each act through `boom
/// sign` in a process group of its own with
/// `crates/boom/tests/browser/key.mjs`, run by bun, in the place of
/// `ssh-keygen`: a key that signs with chuck's soft key once the spec
/// touches it, and starts a program of its own as `ssh-keygen` starts
/// `ssh-sk-helper`; and `crates/boom/tests/browser/forms.spec.cjs`, each
/// case a test of its own, run by the Playwright of devenv.nix in its
/// Chromium
/// (boom-pages-own-script-runs-on-a-narratives-page-a-claims-page-and-waiting-on-you,
/// what-a-person-does-on-a-page-is-proved-in-a-browser,
/// an-act-a-page-lets-go-leaves-nothing-running).
fn the_forms_in_a_browser(width: &str) {
    use std::os::unix::fs::PermissionsExt as _;
    let _slot = super::slot();
    let place = Place::new();
    let chuck = place.made_by("chuck");
    place.settings_key(&chuck);
    place.keys.write_seed(std::path::Path::new(&chuck));
    let body = place.file("forms.md", FORMS_BODY);
    let claim = place.json(&[
        "propose",
        "assumption",
        FORMS,
        "A page keeps what a person typed.",
        "--body",
        &body,
        "--provenance",
        "run-1",
    ]);
    let target = format!("{FORMS}@{}", version(&claim));
    for ruling in [
        "accepts-while-the-key-waits",
        "accepts-while-a-note-is-sent",
        "accepts-after-a-timeout",
        "accepts-with-no-script",
        "holds-the-key",
        "takes-the-free-key",
        "times-out-before-a-note",
        "accepts-after-a-note",
        "leaves-nothing-running",
        "drops-with-no-key",
    ] {
        place.proposed(
            &format!("the-{width}-{ruling}"),
            "A person ends its round on the page.",
        );
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let bin = place.dir.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let program = bin.join("ssh-keygen");
    std::fs::write(
        &program,
        format!(
            "#!/bin/sh\nexec bun '{}' \"$@\"\n",
            root.join("crates/boom/tests/browser/key.mjs").display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let (_ends, port, line) =
        served_with_env(&place, &["--touch-for", "4"], &[("PATH", path.as_str())]);
    let prefix = format!(" at http://127.0.0.1:{port}/");
    let at = line.find(&prefix).unwrap_or_else(|| panic!("{line:?}"));
    let token = line.trim_end()[at + prefix.len()..]
        .split('/')
        .next()
        .unwrap()
        .to_owned();
    playwright(
        &place,
        "forms.spec.cjs",
        &[
            ("BOOM_PAGE_BASE", format!("http://127.0.0.1:{port}/{token}")),
            ("BOOM_PAGE_CLAIM", target),
            ("BOOM_PAGE_KEY", chuck),
            ("BOOM_PAGE_WIDTH", width.to_owned()),
        ],
    );
}

// A test for each width, since each waits for keys that time out, and the
// two wait side by side.
#[test]
fn the_forms_in_a_browser_at_a_phones_width() {
    the_forms_in_a_browser("phone");
}

#[test]
fn the_forms_in_a_browser_at_a_desktops_width() {
    the_forms_in_a_browser("desktop");
}

/// The paragraph `n` of [`figures_book`]'s narrative, long enough that a
/// few of them fill a window.
fn long_paragraph(n: usize) -> String {
    format!("Paragraph {n}. ")
        + &"A reader reads this paragraph to come to the next picture of the page. ".repeat(10)
}

/// The book of the browser test: `the-drives-log` binds the whole system,
/// and `boom-end-to-end` and `change-records` bind `boom`, so the book
/// gives the three in that order with no outline. `boom-end-to-end` holds
/// three diagrams, `one --> two`, `three --> four` and
/// `five --> six --> seven`, each between paragraphs long enough to
/// scroll.
fn figures_book(place: &Place) {
    place.made_by("chuck");
    place.narrative(LOG, "The drive's log", "One log.\n", &["--system"]);
    let diagrams = [
        "flowchart LR\n  one --> two",
        "flowchart TD\n  three --> four",
        "flowchart LR\n  five --> six --> seven",
    ];
    let mut body = String::new();
    let mut n = 0;
    for diagram in diagrams {
        for _ in 0..4 {
            n += 1;
            body.push_str(&long_paragraph(n));
            body.push_str("\n\n");
        }
        body.push_str(&format!("```mermaid\n{diagram}\n```\n\n"));
    }
    for _ in 0..4 {
        n += 1;
        body.push_str(&long_paragraph(n));
        body.push_str("\n\n");
    }
    place.narrative(NAME, TITLE, &body, &["--repository", "boom"]);
    place.narrative(
        RECORDS,
        "Boom's change record",
        "A record.\n",
        &["--repository", "boom"],
    );
}

const LOG: &str = "the-drives-log";

const RECORDS: &str = "change-records";

const NAME: &str = "boom-end-to-end";

const TITLE: &str = "Boom, end to end";

const STATUS: &str = "status-read-from-events";

fn version(answer: &Value) -> String {
    answer["version"].as_str().unwrap().to_owned()
}

/// A store whose one person is chuck, with `status-read-from-events`
/// accepted and the narrative proposed including it, giving the
/// narrative's version.
fn one_narrative(place: &Place, extra: &[&str]) -> String {
    let chuck = place.made_by("chuck");
    let status = place.proposed(STATUS, "A record never holds its status.");
    place.accepted(STATUS, &status, &chuck);
    let mut args = vec!["--includes", STATUS, "--repository", "boom"];
    args.extend(extra);
    version(&place.narrative(NAME, TITLE, NARRATIVE, &args))
}

/// The bytes of a file of Mermaid's in the crate.
fn mermaid_file(name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../boom/assets/mermaid")
            .join(name),
    )
    .unwrap()
}
