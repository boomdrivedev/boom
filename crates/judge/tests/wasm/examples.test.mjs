// boom's judge as WebAssembly, held to the example ledgers in bun: each
// example's events given to the module's materializer, each event's
// statements run on bun's SQLite in memory before the next event, and the
// module's read of each table compared with the example's rows
// (booms-webassembly-judge-is-held-to-the-examples-by-bun;
// boom-publishes-example-ledgers-that-its-tests-replay). boom's own test
// holds the machine's build to the same rows (tests::examples).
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
judge.initSync({ module: readFileSync(join(folder, "boom_judge_bg.wasm")) });

const tables = JSON.parse(judge.tables());

const examplesFolder = join(import.meta.dir, "../../../../examples");
const examples = readdirSync(examplesFolder)
  .filter((file) => file.endsWith(".json"))
  .sort()
  .map((file) => ({
    name: file.replace(/\.json$/, ""),
    ...JSON.parse(readFileSync(join(examplesFolder, file), "utf8")),
  }));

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

/** Each table's rows that the module makes of `events`, by the table's name. */
function replay(events) {
  const db = store();
  const read = reader(db);
  for (const event of events) {
    run(db, judge.materialize(JSON.stringify(event), read));
  }
  const made = Object.fromEntries(
    tables.map((table) => [table.name, JSON.parse(judge.rows(table.name, read))]),
  );
  db.close();
  return made;
}

/**
 * Where the rows that the module made differ from the example's, the
 * example, the table and the first row that differs; else null.
 */
function difference(name, example, made) {
  for (const [table, rows] of Object.entries(example.tables)) {
    const got = made[table] ?? [];
    for (let at = 0; at < Math.max(rows.length, got.length); at++) {
      if (!Bun.deepEquals(rows[at], got[at])) {
        return `${name}: the table ${table} differs at its row ${at}: the example gives ${JSON.stringify(rows[at] ?? null)}, the judge makes ${JSON.stringify(got[at] ?? null)}`;
      }
    }
  }
  return null;
}

describe("the WebAssembly judge", () => {
  test("gives each table with its columns, its key and its statements, and exports the materializer and the read of rows", () => {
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
    test(`makes the rows of each table of the example ${example.name}`, () => {
      expect(difference(example.name, example, replay(example.events))).toBeNull();
    });
  }

  test("names the example, the table and the row where a row is not the judge's", () => {
    const example = examples.find((one) => one.name === "claims");
    const altered = structuredClone(example);
    const row = altered.tables.claims.find((claim) => claim.standing !== null);
    row.standing = "000000000000";
    const found = difference(example.name, altered, replay(example.events));
    expect(found).toStartWith("claims: the table claims differs at its row ");
    expect(found).toContain(JSON.stringify(row));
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
