// boom's judge as WebAssembly, built for size with no custom section
// (booms-webassembly-judge-is-built-for-size), held to the example ledgers
// in bun: each
// example's events given to the module's materializer, each event's
// statements run on bun's SQLite in memory before the next event, and the
// module's read of each table, of the batches that wait, each with its
// open notes, of the batches that each accept or reject closed, of the
// page of each version of a narrative and of each version of another
// claim that a note is on, each with its notes, of the notes of the
// example's accepter not yet sent, of the sends after entry 0, of the
// design book, of the levels and of the act of each `asked` of the
// example's acts, with the authors of its signed part, compared with the
// example's rows, the intents' and the context map's among them, its `waiting`, its `closed`,
// its `pages`, its `unsent`, its `sends`, its `book`, its `levels` and its
// `acts`, and the module's authors of a person's act and its signed part of
// a person's note held to the judge's words. SQL over the tables alone
// gives the batches, the levels and the page of each version too, but for
// a paragraph's words, held to the module's answers
// (a-stores-materializers-write-what-a-view-reads;
// booms-webassembly-judge-is-held-to-the-examples-by-bun;
// boom-publishes-example-ledgers-that-its-tests-replay;
// booms-judge-crate-gives-a-narratives-page;
// booms-judge-crate-computes-the-notes-not-yet-sent-and-the-sends;
// booms-judge-crate-gives-the-book-and-the-notes-of-each-page-and-batch;
// booms-judge-crate-gives-each-level-with-the-claims-that-bind-it;
// booms-judge-crate-writes-the-signed-part-of-a-persons-act-on-a-batch;
// a-note-takes-no-touch-and-the-end-of-a-round-takes-one).
// The module's answers in answers/module/ are held to the module too, byte
// for byte.
// boom's own test holds the machine's build to the same rows, batches,
// pages, notes, sends, book, levels and acts (tests::examples).
// crates/judge/test-wasm.sh builds the module and names its folder in
// BOOM_JUDGE_WASM.

import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const folder = process.env.BOOM_JUDGE_WASM;
if (!folder) {
  throw new Error("BOOM_JUDGE_WASM names no module: run crates/judge/test-wasm.sh");
}
const judge = await import(join(folder, "boom_judge.js"));
const bytes = readFileSync(join(folder, "boom_judge_bg.wasm"));
judge.initSync({ module: bytes });

const tables = JSON.parse(judge.tables());

const examplesFolder = join(import.meta.dir, "../../../../examples");
const examples = readdirSync(examplesFolder)
  .filter((file) => file.endsWith(".json"))
  .sort()
  .map((file) => ({
    name: file.replace(/\.json$/, ""),
    ...JSON.parse(readFileSync(join(examplesFolder, file), "utf8")),
  }));

/**
 * The name of each custom section of the module `bytes`, in order: each
 * section is its id, a byte, and its size, an unsigned LEB128, and a
 * custom section, of id 0, begins with its name.
 */
function customSections(bytes) {
  let at = 8;
  const number = () => {
    let value = 0;
    let shift = 0;
    let byte;
    do {
      byte = bytes[at++];
      value += (byte & 0x7f) * 2 ** shift;
      shift += 7;
    } while (byte & 0x80);
    return value;
  };
  const names = [];
  while (at < bytes.length) {
    const id = bytes[at++];
    const size = number();
    const end = at + size;
    if (id === 0) {
      const length = number();
      names.push(new TextDecoder().decode(bytes.subarray(at, at + length)));
    }
    at = end;
  }
  return names;
}

/** The image address of an example's pages: each image as its body names it. */
const address = "blob:sha256-";

/** A database in memory holding the module's tables, empty. */
function store() {
  const db = new Database(":memory:");
  for (const table of tables) {
    for (const statement of table.create) {
      db.run(statement);
    }
  }
  return db;
}

/** The host's read of `db`: a statement's SQL and its binds as JSON text, its rows as JSON text. */
function reader(db) {
  return (sql, binds) => JSON.stringify(db.query(sql).values(...JSON.parse(binds)) ?? []);
}

/** Runs each statement that the module gave, as JSON text, on `db`. */
function run(db, statements) {
  for (const { sql, bindValues } of JSON.parse(statements)) {
    db.query(sql).run(...bindValues);
  }
}

/** A database in memory holding the tables that the module makes of `events`. */
function loaded(events) {
  const db = store();
  const read = reader(db);
  for (const event of events) {
    run(db, judge.materialize(JSON.stringify(event), read));
  }
  return db;
}

/**
 * Each version that gets a page in `made`, by the entry that proposed it:
 * each row of `versions` whose claim's `kind` in `claims` is `narrative`,
 * and each row of another claim whose version a row of `notes` names, as
 * its `claim` and its `version`, as boom's own test pages them.
 */
function pagedVersions(made) {
  const narratives = made.claims
    .filter((claim) => claim.kind === "narrative")
    .map((claim) => `${claim.name}\u0000${claim.term}`);
  const noted = made.notes.map((note) => `${note.claim}\u0000${note.version}`);
  return made.versions
    .filter(
      (version) =>
        narratives.includes(`${version.name}\u0000${version.term}`) ||
        noted.includes(`${version.name}\u0000${version.version}`),
    )
    .sort((a, b) => a.proposed_in - b.proposed_in)
    .map((version) => ({ claim: version.name, version: version.version }));
}

/**
 * What the module makes of `events`: each table's rows, by the table's
 * name, the batches that wait, judged as the accept of `accepter`, the
 * batches that each accept or reject closed, the page of each version
 * that `pages` names, at the image address `blob:sha256-`, each version
 * that gets a page by its tables `claims`, `versions` and `notes`, the
 * notes of `accepter` not yet sent, the sends after entry 0, the design
 * book, the levels, and the act of each `asked` of `acts`, with its
 * `signed`, its `signed_data` and, for an act on a batch, the module's
 * `authors` of its `signed`.
 */
function replay(events, accepter, pages, acts) {
  const db = loaded(events);
  const read = reader(db);
  const rows = Object.fromEntries(
    tables.map((table) => [table.name, JSON.parse(judge.rows(table.name, read))]),
  );
  const made = {
    tables: rows,
    waiting: JSON.parse(judge.waiting(accepter, read)),
    closed: JSON.parse(judge.closed(read)),
    pages: pages.map((page) =>
      JSON.parse(judge.narrative(page.claim, page.version, address, read)),
    ),
    paged: pagedVersions(rows),
    unsent: JSON.parse(judge.unsent(accepter, read)),
    sends: JSON.parse(judge.sends(0, read)),
    book: JSON.parse(judge.book("", read)),
    levels: JSON.parse(judge.levels(read)),
    acts: acts.map(({ asked }) => {
      // An example gives what a person signs, and none of what they read
      // before it.
      const { signed, signed_data } = JSON.parse(judge.act(JSON.stringify(asked), read));
      const given = { signed, signed_data };
      // The judge gives the authors of an act on claims alone.
      if ("intent" in asked) return { asked, ...given };
      return { asked, ...given, authors: JSON.parse(judge.authors(given.signed, read)) };
    }),
  };
  db.close();
  return made;
}

/** The claims that the version `?@?` supersedes, in the order of its list. */
const leaves = `SELECT held.target_name AS claim, held.target_version AS version, claims.kind, gone.statement,
  coalesce(json_extract(own.proposal, '$.supersedes[' || held.position || '].reason'),
    json_extract(own.proposal, '$.supersedes.reason')) AS reason
  FROM edges AS held
  JOIN versions AS own ON own.name = held.name AND own.version = held.version
  JOIN versions AS gone ON gone.name = held.target_name AND gone.version = held.target_version
  JOIN claims ON claims.name = gone.name AND claims.term = gone.term
  WHERE held.edge = 'supersedes' AND held.name = ? AND held.version = ?
  ORDER BY held.position`;

/**
 * The batches that the rows of `db` give, by SQL alone, as a page reads
 * them: those that wait, each in the form of an example's `waiting`, and
 * those that each act closed, in the form of its `closed`.
 */
function batchesBySql(db) {
  const waiting = db
    .query("SELECT * FROM waiting_batches ORDER BY since, batch, shape")
    .all()
    .map((row) => {
      const versions = db
        .query(
          "SELECT claim, version, kind, status FROM waiting_batch_versions WHERE batch = ? AND shape = ? ORDER BY position",
        )
        .all(row.batch, row.shape);
      const notes = db
        .query("SELECT shown FROM waiting_batch_notes WHERE batch = ? AND shape = ? ORDER BY entry")
        .all(row.batch, row.shape);
      return {
        shape: row.shape,
        claim: row.claim,
        version: row.version,
        kind: row.kind,
        title: row.title,
        counts: row.counts,
        proposer: JSON.parse(row.proposer),
        repositories: JSON.parse(row.repositories),
        refused: row.refused,
        correlation: row.correlation,
        versions: versions.filter(({ status }) => status === "proposed"),
        accepted: versions.filter(({ status }) => status === "accepted"),
        closed: versions.filter(({ status }) => !["proposed", "accepted"].includes(status)),
        notes: notes.map(({ shown }) => JSON.parse(shown)),
        // No example's batch leaves a version waiting, so the accept takes
        // each proposed one.
        leaves_force: versions
          .filter(({ status }) => status === "proposed")
          .flatMap(({ claim, version }) =>
            db
              .query(leaves)
              .all(claim, version)
              .map((left) => ({ ...left, by: `${claim}@${version}` })),
          ),
      };
    });
  const closed = db
    .query(
      "SELECT shape, claim, version, kind, title, act, number, person, at, reason, correlation FROM closed_batches ORDER BY number, position",
    )
    .all();
  return { waiting, closed };
}

/**
 * The levels that the rows of `db` give, by SQL alone, as a page reads
 * them, each in the form of an example's `levels`.
 */
function levelsBySql(db) {
  const claims = (level, status) =>
    db
      .query(
        "SELECT claims.name AS claim, claims.kind, versions.version, versions.statement FROM level_claims AS held JOIN versions ON versions.name = held.claim AND versions.version = held.version JOIN claims ON claims.name = versions.name AND claims.term = versions.term WHERE held.level = ? AND versions.status = ? ORDER BY claims.name, claims.term, versions.proposed_in",
      )
      .all(level, status)
      .map((claim) => ({
        ...claim,
        narratives: db
          .query(
            "SELECT DISTINCT book.name FROM page_claims AS held JOIN book ON book.name = held.claim AND book.version = held.version WHERE book.part <> 'outline' AND held.included = ? ORDER BY book.name",
          )
          .all(claim.claim)
          .map(({ name }) => name),
        open_notes: db
          .query("SELECT count(*) AS open FROM page_notes WHERE claim = ? AND open = 1")
          .get(claim.claim).open,
      }));
  return db
    .query("SELECT * FROM levels ORDER BY repository, context")
    .all()
    .map((row) => ({
      level: row.level,
      repository: row.repository,
      context:
        row.context === null
          ? null
          : {
              ...db
                .query(
                  "SELECT name, version, status, statement FROM versions WHERE name = ? AND version = ?",
                )
                .get(row.context, row.context_version),
              globs: db
                .query(
                  "SELECT paths.repository || ':' || paths.pattern AS glob FROM paths JOIN claims ON claims.name = paths.name AND claims.standing = paths.version WHERE paths.name = ? ORDER BY paths.position",
                )
                .all(row.context)
                .map(({ glob }) => glob),
            },
      accepted: claims(row.level, "accepted"),
      proposed: claims(row.level, "proposed"),
    }));
}

/**
 * The page of `claim`@`version` that the rows of `db` give, by SQL alone,
 * in the form of the module's page without the words of a paragraph.
 */
function pageBySql(db, claim, version) {
  const { kind, term, correlation } = db
    .query(
      "SELECT claims.kind, claims.term, versions.correlation FROM versions JOIN claims ON claims.name = versions.name AND claims.term = versions.term WHERE versions.name = ? AND versions.version = ?",
    )
    .get(claim, version);
  const included = db
    .query(
      "SELECT held.paragraph, held.included AS claim, held.included_version AS version, claims.kind, versions.statement, versions.status FROM page_claims AS held JOIN versions ON versions.name = held.included AND versions.version = held.included_version JOIN claims ON claims.name = versions.name AND claims.term = versions.term WHERE held.claim = ? AND held.version = ? ORDER BY held.position",
    )
    .all(claim, version);
  const namedAt = (number) =>
    included
      .filter(({ paragraph }) => paragraph === number)
      .map(({ paragraph: _, ...shown }) => shown);
  // Each note on a version of the claim, and of no term of the same word
  // that binds something else.
  const notes = db
    .query(
      "SELECT held.version, held.paragraph, held.shown FROM page_notes AS held JOIN versions ON versions.name = held.claim AND versions.version = held.version WHERE held.claim = ? AND versions.term = ? ORDER BY held.entry",
    )
    .all(claim, term);
  const related = db
    .query("SELECT relationship, line FROM page_relationships WHERE claim = ? AND version = ?")
    .get(claim, version);
  const tiers = db
    .query(
      "SELECT testing_tier, planning_tier, lighter FROM page_tiers WHERE claim = ? AND version = ?",
    )
    .get(claim, version);
  return {
    claim,
    kind,
    version,
    correlation,
    paragraphs: db
      .query(
        "SELECT number, kind, fingerprint, html FROM page_paragraphs WHERE claim = ? AND version = ? ORDER BY number",
      )
      .all(claim, version)
      .map((paragraph) => ({
        ...paragraph,
        claims: namedAt(paragraph.number),
        notes: notes
          .filter((note) => note.version === version && note.paragraph === paragraph.number)
          .map(({ shown }) => JSON.parse(shown)),
      })),
    unnamed: namedAt(null),
    others: notes.filter((note) => note.version !== version).map(({ shown }) => JSON.parse(shown)),
    ...(related && { relationship: JSON.parse(related.relationship), line: related.line }),
    ...(tiers && { ...tiers, lighter: JSON.parse(tiers.lighter) }),
  };
}

/** The module's page `page` without the words of its paragraphs, which no row holds. */
function withoutWords(page) {
  return {
    ...page,
    paragraphs: page.paragraphs.map(({ words: _, ...paragraph }) => paragraph),
    others: page.others.map(({ paragraph_words: _, ...note }) => note),
  };
}

/**
 * Where what the module made differs from the example, the example and
 * the first difference: of each table's rows, naming the table and the
 * row, then of the batches that wait, naming `waiting` and the batch,
 * then of the closed batches, naming `closed` and the batch, then of the
 * notes not yet sent, naming `unsent` and the note, then of the sends,
 * naming `sends` and the send, then of the pages, naming `pages` and the
 * page, then each version that gets a page whose page `pages` lacks, then
 * of the book, naming `book`, then of the levels, naming `levels` and the
 * level, then of the acts, naming `acts` and the act; else null.
 */
function difference(name, example, made) {
  for (const [table, rows] of Object.entries(example.tables)) {
    const got = made.tables[table] ?? [];
    for (let at = 0; at < Math.max(rows.length, got.length); at++) {
      if (!Bun.deepEquals(rows[at], got[at])) {
        return `${name}: the table ${table} differs at its row ${at}: the example gives ${JSON.stringify(rows[at] ?? null)}, the judge makes ${JSON.stringify(got[at] ?? null)}`;
      }
    }
  }
  for (const list of ["waiting", "closed"]) {
    const batches = example[list];
    const got = made[list];
    for (let at = 0; at < Math.max(batches.length, got.length); at++) {
      if (!Bun.deepEquals(batches[at], got[at])) {
        return `${name}: ${list} differs at its batch ${at}: the example gives ${JSON.stringify(batches[at] ?? null)}, the judge makes ${JSON.stringify(got[at] ?? null)}`;
      }
    }
  }
  for (const [list, item] of [
    ["unsent", "note"],
    ["sends", "send"],
  ]) {
    const items = example[list];
    const got = made[list];
    for (let at = 0; at < Math.max(items.length, got.length); at++) {
      if (!Bun.deepEquals(items[at], got[at])) {
        return `${name}: ${list} differs at its ${item} ${at}: the example gives ${JSON.stringify(items[at] ?? null)}, the judge makes ${JSON.stringify(got[at] ?? null)}`;
      }
    }
  }
  for (let at = 0; at < Math.max(example.pages.length, made.pages.length); at++) {
    if (!Bun.deepEquals(example.pages[at], made.pages[at])) {
      return `${name}: pages differs at its page ${at}: the example gives ${JSON.stringify(example.pages[at] ?? null)}, the judge makes ${JSON.stringify(made.pages[at] ?? null)}`;
    }
  }
  for (const { claim, version } of made.paged) {
    if (!example.pages.some((page) => page.claim === claim && page.version === version)) {
      return `${name}: pages lacks the page of ${claim}@${version}`;
    }
  }
  if (!Bun.deepEquals(example.book, made.book)) {
    return `${name}: book differs: the example gives ${JSON.stringify(example.book)}, the judge makes ${JSON.stringify(made.book)}`;
  }
  for (let at = 0; at < Math.max(example.levels.length, made.levels.length); at++) {
    if (!Bun.deepEquals(example.levels[at], made.levels[at])) {
      return `${name}: levels differs at its level ${at}: the example gives ${JSON.stringify(example.levels[at] ?? null)}, the judge makes ${JSON.stringify(made.levels[at] ?? null)}`;
    }
  }
  for (let at = 0; at < Math.max(example.acts.length, made.acts.length); at++) {
    if (!Bun.deepEquals(example.acts[at], made.acts[at])) {
      return `${name}: acts differs at its act ${at}: the example gives ${JSON.stringify(example.acts[at] ?? null)}, the judge makes ${JSON.stringify(made.acts[at] ?? null)}`;
    }
  }
  return null;
}

describe("the WebAssembly judge", () => {
  test("gives each table with its columns, its key and its statements, and exports the materializer, the read of rows, the batches that wait, the closed batches, the notes not yet sent, the sends, a version's page, the design book, the levels, a person's act and its authors, a person's note, an event's reading and the stop that an event makes", () => {
    expect(tables.map((table) => table.name)).toEqual(Object.keys(examples[0].tables));
    for (const table of tables) {
      expect(table.columns.length).toBeGreaterThan(0);
      for (const column of table.columns) {
        expect(Object.keys(column).sort()).toEqual(["name", "nullable", "type"]);
      }
      expect(table.primaryKey.length).toBeGreaterThan(0);
      for (const key of table.primaryKey) {
        expect(table.columns.map((column) => column.name)).toContain(key);
      }
      expect(table.create[0]).toStartWith(`create table if not exists "${table.name}"`);
    }
    expect(typeof judge.materialize).toBe("function");
    expect(typeof judge.rows).toBe("function");
    expect(typeof judge.waiting).toBe("function");
    expect(typeof judge.closed).toBe("function");
    expect(typeof judge.narrative).toBe("function");
    expect(typeof judge.unsent).toBe("function");
    expect(typeof judge.sends).toBe("function");
    expect(typeof judge.book).toBe("function");
    expect(typeof judge.levels).toBe("function");
    expect(typeof judge.act).toBe("function");
    expect(typeof judge.authors).toBe("function");
    expect(typeof judge.note).toBe("function");
    expect(typeof judge.reading).toBe("function");
    expect(typeof judge.stopped).toBe("function");
  });

  test("holds no custom section: no debug data, no names, no producers and no target features", () => {
    expect(customSections(bytes)).toEqual([]);
  });

  test("finds the custom section of a module that holds one", () => {
    const header = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    const types = [0x01, 0x01, 0x00];
    const name = [0x00, 0x05, 0x04, ...new TextEncoder().encode("name")];
    expect(customSections(Uint8Array.from([...header, ...types, ...name]))).toEqual(["name"]);
  });

  test("gives the statements of an example's first event, which bun's SQLite runs", () => {
    const db = store();
    const statements = JSON.parse(
      judge.materialize(JSON.stringify(examples[0].events[0]), reader(db)),
    );
    expect(statements.length).toBeGreaterThan(0);
    for (const statement of statements) {
      expect(Object.keys(statement).sort()).toEqual(["bindValues", "sql"]);
      expect(typeof statement.sql).toBe("string");
      expect(Array.isArray(statement.bindValues)).toBe(true);
      db.query(statement.sql).run(...statement.bindValues);
    }
    db.close();
  });

  for (const example of examples) {
    test(`makes the rows of each table, the batches that wait with their notes, the closed batches, the notes not yet sent, the sends, the pages with their notes, the book, the levels and the acts of the example ${example.name}`, () => {
      expect(
        difference(
          example.name,
          example,
          replay(example.events, example.accepter, example.pages, example.acts),
        ),
      ).toBeNull();
    });
  }

  for (const [name, event, rules] of [
    ["stopped", "v6.IntentAnswered", null],
    ["stopped-by-rule-set", "v1.Proposed", 99],
  ]) {
    test(`gives the stop of the example ${name}, and no statement for it nor for an event after it`, () => {
      const { events } = examples.find((one) => one.name === name);
      const stops = events.map((one) => judge.stopped(JSON.stringify(one)));
      const at = stops.findIndex((stop) => stop !== undefined);
      expect(at).toBeGreaterThan(0);
      expect(at).toBeLessThan(events.length - 1);
      const { words, ...stop } = JSON.parse(stops[at]);
      expect(stop).toEqual({ number: at + 1, event, rules });
      expect(words).toContain(`they stop before entry ${at + 1}, ${event},`);
      expect(words).toContain("a newer boom");
      const db = store();
      const read = reader(db);
      for (const [place, one] of events.entries()) {
        const statements = judge.materialize(JSON.stringify(one), read);
        if (place < at) {
          expect(JSON.parse(statements).length).toBeGreaterThan(0);
        } else {
          expect(JSON.parse(statements)).toEqual([]);
        }
        run(db, statements);
      }
      db.close();
    });
  }

  test("throws where the text whose stop is asked is no event", () => {
    expect(() => judge.stopped("{}")).toThrow("the event has no number");
  });

  test("gives the reading of an event by its name", () => {
    const names = ["v1.Proposed", "v6.IntentAnswered", "v99.Example"];
    expect(names.map((name) => judge.reading(name))).toEqual(["read", "stop", "stop"]);
  });

  test("gives the batches from the rows alone", () => {
    const held = { waiting: 0, closed: 0 };
    for (const example of examples) {
      const db = loaded(example.events);
      const read = reader(db);
      const batches = batchesBySql(db);
      expect(batches, example.name).toEqual({
        waiting: JSON.parse(judge.waiting("", read)),
        closed: JSON.parse(judge.closed(read)),
      });
      held.waiting += batches.waiting.length;
      held.closed += batches.closed.length;
      db.close();
    }
    expect(held.waiting).toBeGreaterThan(0);
    expect(held.closed).toBeGreaterThan(0);
  });

  test("gives the levels and the pages from the rows alone", () => {
    const held = { claims: 0, included: 0, unnamed: 0, notes: 0, others: 0, related: 0 };
    for (const example of examples) {
      const db = loaded(example.events);
      const read = reader(db);
      const levels = levelsBySql(db);
      expect(levels, example.name).toEqual(JSON.parse(judge.levels(read)));
      held.claims += levels.flatMap(({ accepted, proposed }) => [...accepted, ...proposed]).length;
      for (const { name, version } of db.query("SELECT name, version FROM versions").all()) {
        const page = pageBySql(db, name, version);
        expect(page, `${example.name}: ${name}@${version}`).toEqual(
          withoutWords(JSON.parse(judge.narrative(name, version, address, read))),
        );
        held.included += page.paragraphs.flatMap(({ claims }) => claims).length;
        held.unnamed += page.unnamed.length;
        held.notes += page.paragraphs.flatMap(({ notes }) => notes).length;
        held.others += page.others.length;
        held.related += page.relationship ? 1 : 0;
      }
      db.close();
    }
    for (const [what, count] of Object.entries(held)) {
      expect(count, what).toBeGreaterThan(0);
    }
  });

  test("makes the rows of intents, intent_versions and claim_intents of the example intents", () => {
    const example = examples.find((one) => one.name === "intents");
    const made = replay(example.events, example.accepter, example.pages, example.acts);
    for (const table of ["intents", "intent_versions", "claim_intents"]) {
      expect(example.tables[table].length).toBeGreaterThan(0);
      expect(made.tables[table]).toEqual(example.tables[table]);
    }
  });

  test("gives the page of the relationship that a note is on, with its line", () => {
    const example = examples.find((one) => one.name === "relationships");
    const page = example.pages.find((one) => one.claim === "shipping-is-a-customer-of-checkout");
    expect(page.relationship.pattern).toBe("customer_supplier");
    expect(page.line).toBe("checkout -> shipping: customer and supplier");
    const db = loaded(example.events);
    expect(JSON.parse(judge.narrative(page.claim, page.version, address, reader(db)))).toEqual(
      page,
    );
    db.close();
  });

  test("names the example, the table and the row where a row is not the judge's", () => {
    const example = examples.find((one) => one.name === "claims");
    const altered = structuredClone(example);
    const row = altered.tables.claims.find((claim) => claim.standing !== null);
    row.standing = "000000000000";
    const found = difference(
      example.name,
      altered,
      replay(example.events, example.accepter, example.pages, example.acts),
    );
    expect(found).toStartWith("claims: the table claims differs at its row ");
    expect(found).toContain(JSON.stringify(row));
  });

  test("names the example, waiting and the batch where a batch is not the judge's", () => {
    const example = examples.find((one) => one.name === "claims");
    const altered = structuredClone(example);
    const batch = altered.waiting[0];
    batch.counts = "2 assumptions";
    const found = difference(
      example.name,
      altered,
      replay(example.events, example.accepter, example.pages, example.acts),
    );
    expect(found).toStartWith("claims: waiting differs at its batch 0: ");
    expect(found).toContain(JSON.stringify(batch));
  });

  test("names the example, closed and the batch where a closed batch is not the judge's", () => {
    const example = examples.find((one) => one.name === "claims");
    const altered = structuredClone(example);
    const batch = altered.closed[0];
    batch.person = "bo";
    const found = difference(
      example.name,
      altered,
      replay(example.events, example.accepter, example.pages, example.acts),
    );
    expect(found).toStartWith("claims: closed differs at its batch 0: ");
    expect(found).toContain(JSON.stringify(batch));
  });

  test("names the example, sends and the send where a send is not the judge's", () => {
    const example = examples.find((one) => one.name === "sends");
    const altered = structuredClone(example);
    const send = altered.sends[0];
    send.notes[0].note = "000000000000";
    const found = difference(
      example.name,
      altered,
      replay(example.events, example.accepter, example.pages, example.acts),
    );
    expect(found).toStartWith("sends: sends differs at its send 0: ");
    expect(found).toContain(JSON.stringify(send));
  });

  test("names the example, unsent and the note where a note not yet sent is not the judge's", () => {
    const example = examples.find((one) => one.name === "sends");
    const altered = structuredClone(example);
    const note = altered.unsent[0];
    note.words = "Say which other amounts.";
    const found = difference(
      example.name,
      altered,
      replay(example.events, example.accepter, example.pages, example.acts),
    );
    expect(found).toStartWith("sends: unsent differs at its note 0: ");
    expect(found).toContain(JSON.stringify(note));
  });

  test("names the example, acts and the act where an act's authors are not the judge's", () => {
    const example = examples.find((one) => one.name === "claims");
    const altered = structuredClone(example);
    const act = altered.acts[0];
    expect(act.authors.by_author).toBe(false);
    act.authors.by_author = true;
    const found = difference(
      example.name,
      altered,
      replay(example.events, example.accepter, example.pages, example.acts),
    );
    expect(found).toStartWith("claims: acts differs at its act 0: ");
    expect(found).toContain(JSON.stringify(act));
  });

  test("names the example, acts and the act where an act is not the judge's", () => {
    const example = examples.find((one) => one.name === "claims");
    const altered = structuredClone(example);
    const act = altered.acts[0];
    act.signed = act.signed.replace(/"rules":(\d+)/, (_, rules) => `"rules":${Number(rules) - 1}`);
    expect(act.signed).not.toBe(example.acts[0].signed);
    const found = difference(
      example.name,
      altered,
      replay(example.events, example.accepter, example.pages, example.acts),
    );
    expect(found).toStartWith("claims: acts differs at its act 0: ");
    expect(found).toContain(JSON.stringify(act));
  });

  test("refuses a position that is not a whole number, saying why", () => {
    const db = store();
    expect(() => judge.sends(-1, reader(db))).toThrow(
      "after is the number of an entry, a whole number of 0 or more: -1 is not",
    );
    expect(() => judge.sends(1.5, reader(db))).toThrow("1.5 is not");
    db.close();
  });

  test("names the example, pages and the page where a page is not the judge's", () => {
    const example = examples.find((one) => one.name === "narratives");
    const altered = structuredClone(example);
    const page = altered.pages[0];
    page.paragraphs[0].html = "<h1>Another title</h1>\n";
    const found = difference(
      example.name,
      altered,
      replay(example.events, example.accepter, example.pages, example.acts),
    );
    expect(found).toStartWith("narratives: pages differs at its page 0: ");
    expect(found).toContain(JSON.stringify(page));
  });

  test("names the version of a narrative whose page an example lacks", () => {
    const example = examples.find((one) => one.name === "narratives");
    const altered = structuredClone(example);
    const [first] = altered.pages.splice(0, 1);
    const found = difference(
      example.name,
      altered,
      replay(example.events, example.accepter, altered.pages, example.acts),
    );
    expect(found).toBe(`narratives: pages lacks the page of ${first.claim}@${first.version}`);
  });

  test("names the version that a note is on whose page an example lacks", () => {
    const example = examples.find((one) => one.name === "narratives");
    const altered = structuredClone(example);
    const at = altered.pages.findIndex((page) => page.kind !== "narrative");
    const [noted] = altered.pages.splice(at, 1);
    const found = difference(
      example.name,
      altered,
      replay(example.events, example.accepter, altered.pages, example.acts),
    );
    expect(found).toBe(`narratives: pages lacks the page of ${noted.claim}@${noted.version}`);
  });

  test("names the example and book where a book is not the judge's", () => {
    const example = examples.find((one) => one.name === "narratives");
    const altered = structuredClone(example);
    const entry = altered.book.system.narratives[0];
    entry.open_notes += 1;
    const found = difference(
      example.name,
      altered,
      replay(example.events, example.accepter, example.pages, example.acts),
    );
    expect(found).toStartWith("narratives: book differs: ");
    expect(found).toContain(JSON.stringify(altered.book));
  });

  test("names the example, levels and the level where a level is not the judge's", () => {
    const example = examples.find((one) => one.name === "claims-by-level");
    const altered = structuredClone(example);
    const at = altered.levels.findIndex((level) =>
      level.accepted.some((claim) => claim.open_notes > 0),
    );
    const claim = altered.levels[at].accepted.find((one) => one.open_notes > 0);
    claim.open_notes += 1;
    const found = difference(
      example.name,
      altered,
      replay(example.events, example.accepter, example.pages, example.acts),
    );
    expect(found).toStartWith(`claims-by-level: levels differs at its level ${at}: `);
    expect(found).toContain(JSON.stringify(altered.levels[at]));
  });

  test("gives null for the book of an outline that the example does not hold", () => {
    const example = examples.find((one) => one.name === "narratives");
    const db = loaded(example.events);
    expect(JSON.parse(judge.book("no-such-outline", reader(db)))).toBeNull();
    db.close();
  });

  test("gives the page of an invariant's version", () => {
    const example = examples.find((one) => one.name === "narratives");
    const { version } = example.tables.versions.find(
      (row) => row.name === "status-read-from-events",
    );
    const db = loaded(example.events);
    const page = JSON.parse(
      judge.narrative("status-read-from-events", version, address, reader(db)),
    );
    db.close();
    expect(page.kind).toBe("invariant");
    expect(page.paragraphs[0].number).toBe(0);
    expect(page.paragraphs[0].kind).toBe("statement");
    expect(page.unnamed).toEqual([]);
  });

  test("gives both tiers and the lighter tier on the page of the context that waits of the example tiers", () => {
    const example = examples.find((one) => one.name === "tiers");
    const { version } = example.tables.versions.find(
      (row) => row.name === "payments" && row.status === "proposed",
    );
    const db = loaded(example.events);
    const page = JSON.parse(judge.narrative("payments", version, address, reader(db)));
    db.close();
    expect(page.testing_tier).toBe("standard");
    expect(page.planning_tier).toBe("manual");
    expect(page.lighter).toEqual([
      { tier: "testing_tier", glob: "shop:src/payments/**", from: "critical", to: "standard" },
    ]);
    expect(example.pages).toContainEqual(page);
  });

  test("gives null for a version that no claim of the example has", () => {
    const example = examples.find((one) => one.name === "narratives");
    const db = loaded(example.events);
    expect(
      JSON.parse(judge.narrative("status-read-from-events", "000000000000", address, reader(db))),
    ).toBeNull();
    db.close();
  });

  test("gives the bytes that a signature signs over the signed part of an act", () => {
    const example = examples.find((one) => one.name === "claims");
    const last = example.events.at(-1);
    const [batch] = example.waiting;
    const db = loaded(example.events);
    const given = JSON.parse(
      judge.act(
        JSON.stringify({
          act: "accept",
          claim: batch.claim,
          version: batch.version,
          person: example.accepter,
          at: JSON.parse(last.args.signed).at,
          fixed: last.number,
        }),
        reader(db),
      ),
    );
    db.close();
    expect(Object.keys(given).sort()).toEqual([
      "remains",
      "rests_on_closed",
      "signed",
      "signed_data",
      "takes",
    ]);
    expect(given.signed_data).toMatch(/^[A-Za-z0-9_-]+$/);
    const signedData = Buffer.from(given.signed_data, "base64url");
    const hash = createHash("sha512").update(given.signed).digest();
    expect(signedData.subarray(0, 6)).toEqual(Buffer.from("SSHSIG"));
    expect(signedData.subarray(signedData.length - hash.length)).toEqual(hash);
  });

  test("refuses an act that it does not read, or that the judge refuses, saying why", () => {
    const example = examples.find((one) => one.name === "narratives");
    const last = example.events.at(-1);
    const ruling = example.waiting.find((batch) => batch.shape === "ruling");
    const refused = example.waiting.find((batch) => batch.refused !== null);
    const [closed] = example.closed;
    const asked = {
      act: "accept",
      claim: ruling.claim,
      version: ruling.version,
      person: example.accepter,
      at: JSON.parse(last.args.signed).at,
      fixed: last.number,
    };
    const without = (field) => {
      const { [field]: _, ...rest } = asked;
      return JSON.stringify(rest);
    };
    const changed = (fields) => JSON.stringify({ ...asked, ...fields });
    const cases = {
      "not JSON": "an act",
      "not an object": "[]",
      "no act": without("act"),
      "no claim": without("claim"),
      "no version": without("version"),
      "no person": without("person"),
      "no at": without("at"),
      "no fixed": without("fixed"),
      "another act": changed({ act: "reject" }),
      "a time that is not a whole number": changed({ at: 1.5 }),
      "an entry that is not a whole number": changed({ fixed: -1 }),
      "a field of another form": changed({ claim: 3 }),
      "a field that it does not read": changed({ key: "ada" }),
      "a reason with an accept": changed({ reason: "Because." }),
      "a batch that waits no more": changed({ claim: closed.claim, version: closed.version }),
      "the accept of a refused batch": changed({ claim: refused.claim, version: refused.version }),
      "an unregistered person": changed({ person: "zed" }),
      "an entry with no head": changed({ fixed: last.number + 1 }),
    };
    const db = loaded(example.events);
    const answers = Object.fromEntries(
      Object.entries(cases).map(([name, text]) => {
        try {
          judge.act(text, reader(db));
          return [name, "no refusal"];
        } catch (error) {
          return [name, `${error.constructor.name}: ${error.message}`];
        }
      }),
    );
    db.close();
    expect(answers).toMatchInlineSnapshot(`
      {
        "a batch that waits no more": "Error: the batch of prices-are-final@f6f9d030f4ae waits no more",
        "a field of another form": "Error: the act is not as boom reads it: invalid type: integer \`3\`, expected a string",
        "a field that it does not read": "Error: the act is not as boom reads it: unknown field \`key\`, expected one of \`act\`, \`claim\`, \`version\`, \`alone\`, \`correlation\`, \`person\`, \`at\`, \`fixed\`, \`reason\`",
        "a reason with an accept": "Error: an accept gives no reason",
        "a time that is not a whole number": "Error: at is a time in seconds, a whole number of 0 or more: 1.5 is not",
        "an entry that is not a whole number": "Error: fixed is the number of an entry, a whole number of 0 or more: -1 is not",
        "an entry with no head": "Error: the store's tree holds no head at entry 16",
        "an unregistered person": "Error: no person zed is registered",
        "another act": "Error: an act is accept, send_back or drop: reject is not",
        "no act": "Error: the act has no act",
        "no at": "Error: the act has no at",
        "no claim": "Error: the act has no claim",
        "no fixed": "Error: the act has no fixed",
        "no person": "Error: the act has no person",
        "no version": "Error: the act has no version",
        "not JSON": "Error: the act is not JSON: expected value at line 1 column 1",
        "not an object": "Error: the act is not a JSON object: []",
        "the accept of a refused batch": "Error: Boom refuses this accept: prices-are-final@f6f9d030f4ae is rejected; its author proposes a new version that names the current one",
      }
    `);
  });

  test("gives one act for one batch, asked for alone or in a list", () => {
    const example = examples.find((one) => one.name === "claims");
    const [{ asked, signed, signed_data }] = example.acts;
    const { claim, version, ...rest } = asked;
    const db = loaded(example.events);
    const listed = judge.act(
      JSON.stringify({ ...rest, batches: [{ claim, version }] }),
      reader(db),
    );
    db.close();
    expect(JSON.parse(listed)).toMatchObject({ signed, signed_data });
  });

  test("answers two batches in one act: accepted at once, and sent back with a note each", () => {
    const example = examples.find((one) => one.name === "several-batches");
    const last = example.events.at(-1);
    const db = loaded(example.events);
    const act = (ending) => {
      const asked = {
        act: ending,
        batches: example.waiting.map(({ claim, version }) => ({ claim, version })),
        person: example.accepter,
        at: JSON.parse(last.args.signed).at,
        fixed: last.number,
      };
      return JSON.parse(JSON.parse(judge.act(JSON.stringify(asked), reader(db))).signed);
    };
    const [accept, back] = [act("accept"), act("send_back")];
    db.close();
    expect(example.waiting.length).toBe(2);
    const versions = example.waiting.flatMap((batch) =>
      batch.versions.map(({ claim, version }) => ({ name: claim, version })),
    );
    expect(accept).toMatchObject({ act: "accepted", versions });
    const notes = example.waiting.flatMap((batch) => batch.notes.map(({ note }) => note));
    expect(notes.length).toBe(2);
    expect(back).toMatchObject({ act: "rejected", round: "send_back", versions, notes });
  });

  test("gives the correlation id of a version on its page, and null for a version with none", () => {
    const example = examples.find((one) => one.name === "correlation-ids");
    const db = loaded(example.events);
    const pages = example.pages.map((page) => ({
      page,
      given: JSON.parse(judge.narrative(page.claim, page.version, address, reader(db))),
    }));
    const { claim, version } = example.tables.versions
      .map(({ name, version, correlation }) => ({ claim: name, version, correlation }))
      .find(({ correlation }) => correlation === null);
    const none = JSON.parse(judge.narrative(claim, version, address, reader(db)));
    db.close();
    expect(pages.some(({ page }) => typeof page.correlation === "string")).toBe(true);
    for (const { page, given } of pages) {
      expect(given.correlation).toBe(page.correlation);
    }
    expect(none.correlation).toBe(null);
  });

  test("answers an elaboration's batch by its correlation id, alone and in a list, and refuses an id with no such batch", () => {
    const example = examples.find((one) => one.name === "correlation-ids");
    const last = example.events.at(-1);
    const batch = example.waiting.find(({ shape }) => shape === "elaboration");
    const db = loaded(example.events);
    const act = (named) =>
      judge.act(
        JSON.stringify({
          act: "accept",
          person: example.accepter,
          at: JSON.parse(last.args.signed).at,
          fixed: last.number,
          ...named,
        }),
        reader(db),
      );
    const { correlation } = batch;
    const alone = JSON.parse(act({ correlation }));
    const listed = JSON.parse(act({ batches: [{ correlation }] }));
    expect(() => act({ correlation: "run-z" })).toThrow("run-z");
    db.close();
    expect(listed).toEqual(alone);
    expect(batch.versions.length).toBeGreaterThan(1);
    expect(JSON.parse(alone.signed)).toMatchObject({
      act: "accepted",
      versions: batch.versions.map(({ claim, version }) => ({ name: claim, version })),
    });
  });

  test("answers one version of an elaboration's batch alone, and sends back its narrative with it", () => {
    const example = examples.find((one) => one.name === "correlation-ids");
    const last = example.events.at(-1);
    const batch = example.waiting.find(({ shape }) => shape === "elaboration");
    const rule = batch.versions.find(({ kind }) => kind === "invariant");
    const story = batch.versions.find(({ kind }) => kind === "narrative");
    const alone = ({ claim, version }) => ({ claim, version, alone: true });
    const db = loaded(example.events);
    const named = (act, asked) => {
      const given = judge.act(
        JSON.stringify({
          act,
          person: example.accepter,
          at: JSON.parse(last.args.signed).at,
          fixed: last.number,
          ...asked,
        }),
        reader(db),
      );
      const { versions, name, version } = JSON.parse(JSON.parse(given).signed);
      return versions ?? [{ name, version }];
    };
    const of = ({ claim, version }) => ({ name: claim, version });
    const accepted = named("accept", alone(rule));
    const listed = named("accept", { batches: [alone(rule)] });
    const dropped = named("drop", { ...alone(rule), reason: "Not now." });
    const back = named("send_back", alone(rule));
    expect(() => named("accept", { ...alone(rule), correlation: batch.correlation })).toThrow(
      "a version alone",
    );
    db.close();
    expect(accepted).toEqual([of(rule)]);
    expect(listed).toEqual([of(rule)]);
    expect(dropped).toEqual([of(rule)]);
    expect(back).toEqual([of(rule), of(story)]);
  });

  test("says beside the signed part what an act takes with a version, and what goes on waiting", () => {
    const example = examples.find((one) => one.name === "correlation-ids");
    const last = example.events.at(-1);
    const batch = example.waiting.find(({ shape }) => shape === "elaboration");
    const rule = batch.versions.find(({ kind }) => kind === "invariant");
    const story = batch.versions.find(({ kind }) => kind === "narrative");
    const target = ({ claim, version }) => `${claim}@${version}`;
    const waits = ({ claim, version, kind }, why) => ({ claim, version, kind, why });
    const beside = (named, why, notes = []) => ({ ...waits(named, why), notes });
    const db = loaded(example.events);
    const act = (ending, { claim, version }) =>
      JSON.parse(
        judge.act(
          JSON.stringify({
            act: ending,
            claim,
            version,
            alone: true,
            person: example.accepter,
            at: JSON.parse(last.args.signed).at,
            fixed: last.number,
            ...(ending === "accept" ? {} : { reason: "Not now." }),
          }),
          reader(db),
        ),
      );
    const accept = act("accept", story);
    const back = act("send_back", rule);
    const drop = act("drop", rule);
    db.close();
    expect(accept.takes).toEqual([
      beside(story, null),
      beside(rule, `${target(story)} includes it`),
    ]);
    expect(back.takes).toEqual([
      beside(rule, null),
      beside(story, `it includes ${target(rule)}, which is sent back`, batch.notes),
    ]);
    expect(back.remains).toEqual([]);
    expect(drop.takes).toEqual([beside(rule, null)]);
    expect(drop.remains).toEqual([waits(story, `it includes ${target(rule)}`)]);
  });

  test("refuses an act on several batches for one of them, naming it, and gives nothing to sign", () => {
    const example = examples.find((one) => one.name === "narratives");
    const last = example.events.at(-1);
    const head = ({ claim, version }) => ({ claim, version });
    const waits = head(example.waiting.find((batch) => batch.shape === "ruling"));
    const refused = head(example.waiting.find((batch) => batch.refused !== null));
    const closed = head(example.closed[0]);
    const asked = {
      act: "accept",
      person: example.accepter,
      at: JSON.parse(last.args.signed).at,
      fixed: last.number,
    };
    const cases = {
      "one answered already": { batches: [waits, closed] },
      "one that Boom refuses": { batches: [waits, refused] },
      "one named twice": { batches: [waits, waits] },
      "no batch": { batches: [] },
      "another shape": { batches: [{ ...waits, shape: "card" }] },
      "a batch with no version": { batches: [{ claim: waits.claim }] },
      "a head beside the batches": { ...waits, batches: [waits] },
      "a reason with an accept": { batches: [waits], reason: "Because." },
    };
    const db = loaded(example.events);
    const answers = Object.fromEntries(
      Object.entries(cases).map(([name, fields]) => {
        try {
          judge.act(JSON.stringify({ ...asked, ...fields }), reader(db));
          return [name, "no refusal"];
        } catch (error) {
          return [name, error.message];
        }
      }),
    );
    db.close();
    const named = ({ claim, version }) => `the batch of ${claim}@${version}`;
    expect(answers).toEqual({
      "one answered already": `${named(closed)} waits no more: it is rejected`,
      "one that Boom refuses": `${named(refused)}: Boom refuses this accept: ${named(closed).slice("the batch of ".length)} is rejected; its author proposes a new version that names the current one`,
      "one named twice": `${named(waits)} is named twice: an act names each batch one time`,
      "no batch": "an act names a batch: this one names none",
      "another shape": "a batch's shape is elaboration, narrative, revision or ruling: card is not",
      "a batch with no version":
        "a batch is named by its head's claim and version, or by its correlation alone",
      "a head beside the batches":
        "the act is not as boom reads it: unknown field `claim`, expected one of `act`, `batches`, `person`, `at`, `fixed`, `reason`",
      "a reason with an accept": "an accept gives no reason",
    });
  });

  test("refuses an act on an intent that it does not read, or that the judge refuses, saying why", () => {
    const example = examples.find((one) => one.name === "intents");
    const { asked } = example.acts.find((act) => act.asked.intent && act.asked.act === "accept");
    const { intent: _, ...unnamed } = asked;
    const cases = {
      "no intent": unnamed,
      "another act": { ...asked, act: "drop" },
      "intents to make with an accept": {
        ...asked,
        into: [{ name: "one-part", subject: "One part." }],
      },
      "a split that makes no intent": { ...asked, act: "split" },
      "a reason, which no act on an intent takes": { ...asked, reason: "Not now." },
      "a state that does not allow the act": { ...asked, act: "done" },
      "what an accept starts, in no digest": { ...asked, starts: "A faster checkout" },
      "what a reject starts": { ...asked, act: "reject", starts: "9a".repeat(32) },
    };
    const db = loaded(example.events);
    const answers = Object.fromEntries(
      Object.entries(cases).map(([name, given]) => {
        try {
          judge.act(JSON.stringify(given), reader(db));
          return [name, "no refusal"];
        } catch (error) {
          return [name, `${error.constructor.name}: ${error.message}`];
        }
      }),
    );
    db.close();
    expect(answers).toMatchInlineSnapshot(`
      {
        "a reason, which no act on an intent takes": "Error: the act is not as boom reads it: unknown field \`reason\`, expected one of \`act\`, \`intent\`, \`version\`, \`person\`, \`at\`, \`fixed\`, \`into\`, \`starts\`",
        "a split that makes no intent": "Error: a split makes two intents: this one makes 0",
        "a state that does not allow the act": "Error: the intent returns-within-a-month is proposed: only an intent in progress is marked done",
        "another act": "Error: an act on an intent is propose, accept, reject, split, done, reopen or cancel: drop is not",
        "intents to make with an accept": "Error: only a split names the intents it makes: this act is accept",
        "no intent": "Error: the act has no claim",
        "what a reject starts": "Error: only an accept names what it starts: this act is reject",
        "what an accept starts, in no digest": "Error: an accept names what it starts by its digest, 64 lowercase hexadecimal characters: starts is not",
      }
    `);
  });

  test("gives a member's own new intent to sign, or the intent that stands with its words", () => {
    const example = examples.find((one) => one.name === "intents");
    const asked = {
      act: "propose",
      subject: "Each refund reaches its buyer within a day.",
      body: "A buyer waits a day.\n",
      person: example.accepter,
      at: 1763424000,
      fixed: example.events.at(-1).number,
    };
    const db = loaded(example.events);
    const act = (fields) =>
      JSON.parse(judge.act(JSON.stringify({ ...asked, ...fields }), reader(db)));
    const given = act({});
    const stands = act({ subject: "a buyer returns  an order within a month." });
    expect(() => act({ subject: "" })).toThrow("this one is empty");
    expect(() => act({ version: given.version })).toThrow("unknown field `version`");
    db.close();
    const { intent, ...entry } = JSON.parse(given.signed);
    const body = createHash("sha256").update(asked.body).digest("hex");
    expect(entry).toMatchObject({
      act: "intent_proposed",
      at: asked.at,
      actor: { person: asked.person },
    });
    expect(intent).toEqual({
      name: "each-refund-reaches-its-buyer-within-a-day",
      version: given.version,
      base: null,
      subject: asked.subject,
      body,
    });
    expect([given.intent, given.body]).toEqual([intent.name, body]);
    const hash = createHash("sha512").update(given.signed).digest();
    expect(Buffer.from(given.signed_data, "base64url").subarray(-64)).toEqual(hash);
    const { name, version } = example.tables.intent_versions.find(
      (row) => row.name === "returns-within-a-month",
    );
    expect(stands).toEqual({ stands: { intent: name, version, state: "proposed" } });
  });

  test("gives no bytes to sign where its host says that an event stopped the tables", () => {
    const example = examples.find((one) => one.name === "intents");
    const db = loaded(example.events);
    for (const { asked, signed } of example.acts) {
      const going = JSON.parse(judge.act(JSON.stringify({ ...asked, stopped: null }), reader(db)));
      expect(going.signed).toBe(signed);
      const stopped = { number: 16, event: "v7.RepositorySet" };
      expect(() => judge.act(JSON.stringify({ ...asked, stopped }), reader(db))).toThrow(
        "the tables are stale: they stop before entry 16, v7.RepositorySet",
      );
    }
    const { events } = examples.find((one) => one.name === "stopped-by-rule-set");
    const given = events.map((one) => judge.stopped(JSON.stringify(one))).find(Boolean);
    const stopped = JSON.parse(given);
    const [{ asked }] = example.acts;
    expect(() => judge.act(JSON.stringify({ ...asked, stopped }), reader(db))).toThrow(
      stopped.words,
    );
    db.close();
  });

  // The first note of the example `sends`, its place in the events, its
  // signed part, and the note as a host asks for it.
  const firstNote = () => {
    const { events } = examples.find((one) => one.name === "sends");
    const at = events.findIndex((event) => event.name === "v1.Noted");
    const { signature, signed } = events[at].args;
    const entry = JSON.parse(signed);
    const asked = {
      claim: entry.name,
      version: entry.version,
      paragraph: entry.paragraph,
      words: entry.words,
      selected: entry.selected?.words,
      person: entry.actor.person,
      at: entry.at,
    };
    return { events, at, signature, signed, rules: entry.rules, asked };
  };

  test("prepares a person's note: its name and its signed part, with no bytes to sign", () => {
    const { events, at, signature, signed, rules, asked } = firstNote();
    expect(signature).toBeNull();
    const before = loaded(events.slice(0, at));
    const given = JSON.parse(judge.note(JSON.stringify(asked), reader(before)));
    before.close();
    expect(Object.keys(given).sort()).toEqual(["note", "signed"]);
    // The judge writes its newest rule set, and each other byte as the
    // example holds it.
    const written = JSON.parse(given.signed).rules;
    expect(written).toBeGreaterThanOrEqual(rules);
    expect(given.signed).toBe(signed.replace(`"rules":${rules},`, `"rules":${written},`));
    const after = loaded(events.slice(0, at + 1));
    const notes = JSON.parse(judge.rows("notes", reader(after)));
    after.close();
    expect(notes.map((note) => note.name)).toEqual([given.note]);
  });

  test("refuses a note that it does not read, or that the judge refuses, saying why", () => {
    const { events, asked } = firstNote();
    const without = (field) => {
      const { [field]: _, ...rest } = asked;
      return JSON.stringify(rest);
    };
    const changed = (fields) => JSON.stringify({ ...asked, ...fields });
    const cases = {
      "not JSON": "a note",
      "not an object": "[]",
      "no claim": without("claim"),
      "no version": without("version"),
      "no paragraph": without("paragraph"),
      "no words": without("words"),
      "no person": without("person"),
      "no at": without("at"),
      "a field of another form": changed({ claim: 3 }),
      "a field that it does not read": changed({ key: "chuck" }),
      "a paragraph that is not a whole number": changed({ paragraph: -1 }),
      "a time that is not a whole number": changed({ at: 1.5 }),
      "an unregistered person": changed({ person: "zed" }),
      "a claim that the store does not hold": changed({ claim: "no-such-claim" }),
      "a version that the store does not hold": changed({ version: "000000000000" }),
      "a paragraph that the version does not have": changed({ paragraph: 9 }),
      "words that are only spaces": changed({ words: "   " }),
      "a note that the log holds": changed({}),
      "tables that an event stopped": changed({
        stopped: { number: 16, event: "v7.RepositorySet" },
      }),
    };
    const db = loaded(events);
    const answers = Object.fromEntries(
      Object.entries(cases).map(([name, text]) => {
        try {
          judge.note(text, reader(db));
          return [name, "no refusal"];
        } catch (error) {
          return [name, `${error.constructor.name}: ${error.message}`];
        }
      }),
    );
    db.close();
    const { "tables that an event stopped": stopped, ...refusals } = answers;
    expect(stopped).toContain("the tables are stale: they stop before entry 16, v7.RepositorySet");
    expect(refusals).toMatchInlineSnapshot(`
      {
        "a claim that the store does not hold": "Error: the store holds no version no-such-claim@febbd1c3e80e: no claim has the name no-such-claim",
        "a field of another form": "Error: the note is not as boom reads it: invalid type: integer \`3\`, expected a string",
        "a field that it does not read": "Error: the note is not as boom reads it: unknown field \`key\`, expected one of \`claim\`, \`version\`, \`paragraph\`, \`words\`, \`person\`, \`at\`, \`selected\`",
        "a note that the log holds": "Error: the note repeats entry 6, and adds nothing",
        "a paragraph that is not a whole number": "Error: paragraph is the number of a paragraph, a whole number of 0 or more: -1 is not",
        "a paragraph that the version does not have": "Error: status-read-from-events@febbd1c3e80e has its statement, paragraph 0, alone: it has no paragraph 9",
        "a time that is not a whole number": "Error: at is a time in seconds, a whole number of 0 or more: 1.5 is not",
        "a version that the store does not hold": "Error: the store holds no version status-read-from-events@000000000000: the claim status-read-from-events has no version 000000000000",
        "an unregistered person": "Error: no person zed is registered",
        "no at": "Error: the note has no at",
        "no claim": "Error: the note has no claim",
        "no paragraph": "Error: the note has no paragraph",
        "no person": "Error: the note has no person",
        "no version": "Error: the note has no version",
        "no words": "Error: the note has no words",
        "not JSON": "Error: the note is not JSON: expected value at line 1 column 1",
        "not an object": "Error: the note is not a JSON object: []",
        "words that are only spaces": "Error: a note holds words: this one is empty",
      }
    `);
  });

  // Made up, and joined here so that no file of the tree holds a secret's
  // form.
  const token = ["ghp_", "0a1B2c3D4e5F6g7H8i9J", "0k1L2m3N4o5P6q7R"].join("");
  const run40 = ["aB3dE5fG7hJ9kL2mN4pQ", "6rS8tU1vW3xY5zA7bC9d"].join("");
  const line = (word) => `-----${word} PRIVATE ${"KEY"}-----`;
  const privateKey = [line("BEGIN"), "bm90IGEga2V5", "bm9uZQ==", line("END")].join("\n");

  // An act of each form that takes words, and a note, each with the fields
  // that hold them and the example that it is asked of.
  const written = () => {
    const at = { person: "ada", at: 1763424000 };
    const several = examples.find((one) => one.name === "several-batches");
    const batches = several.waiting.map(({ claim, version }) => ({ claim, version }));
    const intents = examples.find((one) => one.name === "intents");
    const split = intents.acts.find(({ asked }) => asked.act === "split").asked;
    const { events, at: place, asked: note } = firstNote();
    const act = (example, asked) => ({ call: "act", events: example.events, asked });
    const propose = { act: "propose", subject: "Refunds are quick.", ...at, fixed: 15 };
    return {
      "a new intent": {
        ...act(intents, { ...propose, intent: "refunds-are-quick", body: "In a day." }),
        fields: ["/subject", "/body", "/intent"],
      },
      "a split": {
        ...act(intents, split),
        fields: ["/into/0/subject", "/into/1/subject", "/into/1/name"],
      },
      "a send back": {
        ...act(several, { act: "send_back", ...batches[0], ...at, fixed: 14, reason: "No." }),
        fields: ["/reason"],
      },
      "a drop of two": {
        ...act(several, { act: "drop", batches, ...at, fixed: 14, reason: "No." }),
        fields: ["/reason"],
      },
      "a note": {
        call: "note",
        events: events.slice(0, place),
        asked: note,
        fields: ["/words", "/selected"],
      },
    };
  };

  /** `asked` with `value` at the JSON Pointer `field`. */
  const having = (asked, field, value) => {
    const changed = structuredClone(asked);
    const steps = field.split("/").slice(1);
    const last = steps.pop();
    steps.reduce((held, step) => held[step], changed)[last] = value;
    return changed;
  };

  const forms = {
    "a token with a known opening": token,
    "a long run of mixed characters": run40,
    "a private key": privateKey,
  };
  for (const [name, { fields }] of Object.entries(written())) {
    for (const field of fields) {
      test(`refuses ${name} that holds a secret in ${field}, naming its place and no part of it`, () => {
        const { call, events, asked } = written()[name];
        const db = loaded(events);
        for (const [form, secret] of Object.entries(forms)) {
          const words = `Für 🛒 on\nline two: ${secret} and more`;
          let refusal;
          try {
            judge[call](JSON.stringify(having(asked, field, words)), reader(db));
          } catch (error) {
            refusal = error;
          }
          expect(refusal).toBeInstanceOf(Error);
          const from = words.indexOf(secret);
          const place = { field, line: 2, from, to: from + secret.length, form };
          expect(refusal.secret).toEqual(place);
          expect(words.slice(refusal.secret.from, refusal.secret.to)).toBe(secret);
          expect(refusal.message).toBe(
            `the ${call} holds a secret in the field \`${field}\`, on line 2: ${form}. Take it out, and replace the secret where it is in use`,
          );
          const given = `${refusal.message} ${refusal.stack} ${JSON.stringify(refusal.secret)}`;
          // A private key's first and last lines are its form, and no secret.
          const kept = secret === privateKey ? "bm90IGEga2V5" : secret;
          for (let at = 0; at + 8 <= kept.length; at++) {
            expect(given).not.toContain(kept.slice(at, at + 8));
          }
        }
        db.close();
      });
    }
  }

  test("takes words with a path, a branch's name, a digest with its label or a shortened token", () => {
    const { call, events, asked } = written()["a new intent"];
    const db = loaded(events);
    const words = [
      "It is in /Users/ada/work/till.rs.",
      "On fix/2026-12-29--Boom-reads-each-page-of-the-book-anew.",
      `SHA256:${run40}abc`,
      `Such as ${token.slice(0, 8)}…`,
    ];
    for (const body of words) {
      const given = JSON.parse(judge[call](JSON.stringify({ ...asked, body }), reader(db)));
      expect(given.body).toBe(createHash("sha256").update(body).digest("hex"));
    }
    db.close();
  });

  test("tells a refusal for a secret from each other refusal, and repeats no value of another form", () => {
    const { call, events, asked } = written()["a send back"];
    const db = loaded(events);
    const refusal = (fields) => {
      try {
        return judge[call](JSON.stringify({ ...asked, ...fields }), reader(db));
      } catch (error) {
        return error;
      }
    };
    expect(refusal({ version: "000000000000" })).not.toHaveProperty("secret");
    expect(refusal({ reason: [token] }).secret.field).toBe("/reason/0");
    // An id names a batch and is in no signed part, so the machine takes it.
    const { claim: _, version: __, ...rest } = asked;
    const byId = JSON.stringify({ ...rest, correlation: run40 });
    expect(() => judge[call](byId, reader(db))).toThrow("does not wait");
    db.close();
  });

  test("gives the authors of an act: its person, each version with its author, and whether the person proposed one", () => {
    const example = examples.find((one) => one.name === "claims");
    const [act] = example.acts;
    const batch = example.waiting.find(
      (one) => one.claim === act.asked.claim && one.version === act.asked.version,
    );
    const db = loaded(example.events);
    const given = JSON.parse(judge.authors(act.signed, reader(db)));
    db.close();
    expect(given).toEqual({
      person: example.accepter,
      versions: [{ claim: batch.claim, version: batch.version, author: batch.proposer }],
      by_author: false,
    });
    expect(batch.proposer.agent).toBeDefined();
  });

  test("gives the authors of an accept with a field that it does not know", () => {
    const example = examples.find((one) => one.name === "claims");
    const [{ signed }] = example.acts;
    const more = JSON.stringify({ ...JSON.parse(signed), seen_on: "a page" });
    const db = loaded(example.events);
    const given = judge.authors(signed, reader(db));
    const givenPast = judge.authors(more, reader(db));
    db.close();
    expect(JSON.parse(signed).act).toBe("accepted");
    expect(more).not.toBe(signed);
    expect(givenPast).toBe(given);
  });

  test("refuses the authors of a signed part that it does not give them for, saying why", () => {
    const example = examples.find((one) => one.name === "claims");
    const [act] = example.acts;
    const note = examples
      .find((one) => one.name === "narratives")
      .events.find((event) => JSON.parse(event.args.signed).act === "noted").args.signed;
    const cases = {
      "text that is not an entry": "an act",
      "a note's signed part": note,
      "a signed part whose actor is an agent": act.signed.replace(
        '"actor":{"person":"ada"}',
        '"actor":{"agent":{"provenance":"run-1"}}',
      ),
      "an accept of a version that the tables do not hold": act.signed.replace(
        `"version":"${act.asked.version}"`,
        '"version":"000000000000"',
      ),
    };
    const db = loaded(example.events);
    const answers = Object.fromEntries(
      Object.entries(cases).map(([name, text]) => {
        try {
          judge.authors(text, reader(db));
          return [name, "no refusal"];
        } catch (error) {
          return [name, `${error.constructor.name}: ${error.message}`];
        }
      }),
    );
    db.close();
    expect(answers).toMatchInlineSnapshot(`
      {
        "a note's signed part": "Error: only an accept or a reject names the versions that it answers: the act noted names none",
        "a signed part whose actor is an agent": "Error: an accept or a reject is a person's act: its actor is an agent",
        "an accept of a version that the tables do not hold": "Error: the log holds no amounts-fit-in-128-bits@000000000000",
        "text that is not an entry": "Error: the signed part is not an entry that boom reads: its signed part is not JSON: expected value at line 1 column 1",
      }
    `);
  });

  test("refuses text that is no event, saying why", () => {
    const event = examples[0].events[0];
    const without = (field) => {
      const { [field]: _, ...rest } = event;
      return JSON.stringify(rest);
    };
    const cases = {
      "not JSON": "an event",
      "not an object": "[]",
      "no number": without("number"),
      "no parent": without("parent"),
      "no name": without("name"),
      "no client": without("client"),
      "no session": without("session"),
      "no args": without("args"),
    };
    const db = store();
    const answers = Object.fromEntries(
      Object.entries(cases).map(([name, text]) => {
        try {
          judge.materialize(text, reader(db));
          return [name, "no refusal"];
        } catch (error) {
          return [name, `${error.constructor.name}: ${error.message}`];
        }
      }),
    );
    db.close();
    expect(answers).toMatchInlineSnapshot(`
      {
        "no args": "Error: the event has no args",
        "no client": "Error: the event has no client",
        "no name": "Error: the event has no name",
        "no number": "Error: the event has no number",
        "no parent": "Error: the event has no parent",
        "no session": "Error: the event has no session",
        "not JSON": "Error: the event is not JSON: expected value at line 1 column 1",
        "not an object": "Error: the event is not a JSON object: []",
      }
    `);
  });
});

/**
 * The calls of the module whose answers answers/module/ holds, each its
 * file, the example whose events the tables hold, the function and its
 * arguments, `with`, or the number of the event that is its argument, which
 * the tables then hold each event before. `joined` gives fields of its first
 * argument in parts, joined here so that no file of the tree holds a secret's
 * form. boom's program that makes the files reads the same list (crates/boom/examples/answers/main.rs).
 */
const calls = JSON.parse(readFileSync(join(import.meta.dir, "../../answers.json"), "utf8"));
const answersFolder = join(import.meta.dir, "../../../../answers/module");

/**
 * What the module gives for a call of `calls`, or the words of the error that
 * it throws, as `text`, and the error's `secret`, where it has one, as JSON
 * text.
 */
function answered({ example: name, call, with: given = [], joined = {}, event }) {
  const { events } = examples.find((example) => example.name === name);
  const held = event === undefined ? events : events.filter(({ number }) => number < event);
  const values = event === undefined ? structuredClone(given) : [events[held.length]];
  for (const [field, parts] of Object.entries(joined)) {
    values[0][field] = parts.join("");
  }
  const args = values.map((value) => (typeof value === "string" ? value : JSON.stringify(value)));
  const db = loaded(held);
  try {
    // Of the functions listed, these two read no table.
    const reads = call === "tables" || call === "stopped" ? [] : [reader(db)];
    return { text: judge[call](...args, ...reads) };
  } catch (error) {
    return { text: error.message, secret: error.secret && JSON.stringify(error.secret) };
  } finally {
    db.close();
  }
}

describe("the module's answers that Boom keeps", () => {
  for (const call of calls) {
    test(`gives answers/module/${call.file}`, () => {
      const { text, secret } = answered(call);
      expect(text).toBe(readFileSync(join(answersFolder, call.file), "utf8"));
      const place = join(answersFolder, call.file.replace(/\.thrown\.txt$/, ".thrown.json"));
      const kept = call.file.endsWith(".thrown.txt") && existsSync(place);
      expect(secret).toBe(kept ? readFileSync(place, "utf8") : undefined);
    });
  }
});
