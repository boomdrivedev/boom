// boom's judge as WebAssembly, built for size with no custom section
// (booms-webassembly-judge-is-built-for-size), held to the example ledgers
// in bun: each
// example's events given to the module's materializer, each event's
// statements run on bun's SQLite in memory before the next event, and the
// module's read of each table, of the batches that wait and of the batches
// that each accept or reject closed compared with the example's rows, its
// `waiting` and its `closed`
// (booms-webassembly-judge-is-held-to-the-examples-by-bun;
// boom-publishes-example-ledgers-that-its-tests-replay). boom's own test
// holds the machine's build to the same rows and batches
// (tests::examples).
// crates/judge/test-wasm.sh builds the module and names its folder in
// BOOM_JUDGE_WASM.

import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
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

/**
 * What the module makes of `events`: each table's rows, by the table's
 * name, the batches that wait, judged as the accept of `accepter`, and
 * the batches that each accept or reject closed.
 */
function replay(events, accepter) {
  const db = store();
  const read = reader(db);
  for (const event of events) {
    run(db, judge.materialize(JSON.stringify(event), read));
  }
  const made = {
    tables: Object.fromEntries(
      tables.map((table) => [table.name, JSON.parse(judge.rows(table.name, read))]),
    ),
    waiting: JSON.parse(judge.waiting(accepter, read)),
    closed: JSON.parse(judge.closed(read)),
  };
  db.close();
  return made;
}

/**
 * Where what the module made differs from the example, the example and
 * the first difference: of each table's rows, naming the table and the
 * row, then of the batches that wait, naming `waiting` and the batch,
 * then of the closed batches, naming `closed` and the batch; else null.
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
  return null;
}

describe("the WebAssembly judge", () => {
  test("gives each table with its columns, its key and its statements, and exports the materializer, the read of rows, the batches that wait and the closed batches", () => {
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
    test(`makes the rows of each table, the batches that wait and the closed batches of the example ${example.name}`, () => {
      expect(
        difference(example.name, example, replay(example.events, example.accepter)),
      ).toBeNull();
    });
  }

  test("names the example, the table and the row where a row is not the judge's", () => {
    const example = examples.find((one) => one.name === "claims");
    const altered = structuredClone(example);
    const row = altered.tables.claims.find((claim) => claim.standing !== null);
    row.standing = "000000000000";
    const found = difference(example.name, altered, replay(example.events, example.accepter));
    expect(found).toStartWith("claims: the table claims differs at its row ");
    expect(found).toContain(JSON.stringify(row));
  });

  test("names the example, waiting and the batch where a batch is not the judge's", () => {
    const example = examples.find((one) => one.name === "claims");
    const altered = structuredClone(example);
    const batch = altered.waiting[0];
    batch.counts = "2 assumptions";
    const found = difference(example.name, altered, replay(example.events, example.accepter));
    expect(found).toStartWith("claims: waiting differs at its batch 0: ");
    expect(found).toContain(JSON.stringify(batch));
  });

  test("names the example, closed and the batch where a closed batch is not the judge's", () => {
    const example = examples.find((one) => one.name === "claims");
    const altered = structuredClone(example);
    const batch = altered.closed[0];
    batch.person = "bo";
    const found = difference(example.name, altered, replay(example.events, example.accepter));
    expect(found).toStartWith("claims: closed differs at its batch 0: ");
    expect(found).toContain(JSON.stringify(batch));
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
