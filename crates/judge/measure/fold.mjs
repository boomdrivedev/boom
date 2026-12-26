// The time of a fold of a store's log by two builds of boom's judge as
// WebAssembly, the module before a change and the module after it, in one
// run (a-change-times-its-gain-in-speed-before-and-after-in-one-run).
// Each event is given to the module's materializer, and its statements
// run on bun's SQLite in memory before the next, as the page's first
// visit folds the log; the page's fetch, LiveStore's own work for each
// statement and the drawing are not in it, so it counts the reads and the
// statements, for each of which LiveStore charges. No check runs it
// (a-gate-test-asserts-no-real-time-bound):
//
//   sluice exec main -- moon run judge:measure-fold -- <module before> <module after> <eventlog.db>
//
// Each module is the folder that crates/judge/build-wasm.sh writes. The
// log is a copy of a store's eventlog.db, which it opens read only. It
// folds the log's first sixth and the whole log, five times with each
// module in turns, prints figures alone, no name and no word of the log,
// and exits 1 where the module after is slower than the module before by
// more than the runs of one module differ among themselves.

import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { loadavg } from "node:os";
import { join, resolve } from "node:path";

const RUNS = 5;

const given = process.argv.slice(2);
if (given.length !== 3) {
  console.error("usage: fold.mjs <module before> <module after> <eventlog.db>");
  process.exit(2);
}
const [before, after, log] = given.map((path) => resolve(path));

/** The module of the folder `folder`, with its tables and its sizes. */
async function module(name, folder) {
  const judge = await import(join(folder, "boom_judge.js"));
  const bytes = readFileSync(join(folder, "boom_judge_bg.wasm"));
  judge.initSync({ module: bytes });
  const tables = JSON.parse(judge.tables());
  return { name, judge, tables, bytes: bytes.length, gzip: Bun.gzipSync(bytes).length };
}

/** The events of the log, each as the JSON text that the module takes. */
function events() {
  const db = new Database(log, { readonly: true });
  const rows = db
    .query(
      "SELECT seqNumGlobal, parentSeqNumGlobal, name, argsJson, clientId, sessionId FROM eventlog ORDER BY seqNumGlobal",
    )
    .values();
  db.close();
  return rows.map(([number, parent, name, args, client, session]) =>
    JSON.stringify({ number, parent, name, client, session, args: JSON.parse(args) }),
  );
}

/** Folds `texts` onto empty tables with `module`: its time and its counts. */
function fold({ judge, tables }, texts) {
  const db = new Database(":memory:");
  for (const table of tables) {
    for (const statement of table.create) {
      db.run(statement);
    }
  }
  let reads = 0;
  let rows = 0;
  let statements = 0;
  const read = (sql, binds) => {
    const found = db.query(sql).values(...JSON.parse(binds)) ?? [];
    reads += 1;
    rows += found.length;
    return JSON.stringify(found);
  };
  Bun.gc(true);
  const load = loadavg()[0];
  const start = performance.now();
  for (const text of texts) {
    for (const { sql, bindValues } of JSON.parse(judge.materialize(text, read))) {
      db.query(sql).run(...bindValues);
      statements += 1;
    }
  }
  const time = performance.now() - start;
  db.close();
  return { time, load, reads, rows, statements };
}

const seconds = (time) => `${(time / 1000).toFixed(2)} s`;

/** The median, the lowest and the highest time of `runs`. */
function spread(runs) {
  const times = runs.map(({ time }) => time).sort((a, b) => a - b);
  return { median: times[Math.floor(times.length / 2)], low: times[0], high: times.at(-1) };
}

const modules = [await module("before", before), await module("after", after)];
for (const { name, bytes, gzip } of modules) {
  console.log(`module ${name}: ${bytes} bytes, ${gzip} with gzip`);
}

const texts = events();
let slower = false;
for (const count of [Math.floor(texts.length / 6), texts.length]) {
  console.log(`\n${count} events`);
  const part = texts.slice(0, count);
  const runs = modules.map(() => []);
  for (let run = 0; run < RUNS; run++) {
    // Each module goes first in turn, so that a load that grows or falls
    // weighs on both.
    for (const at of run % 2 === 0 ? [0, 1] : [1, 0]) {
      const made = fold(modules[at], part);
      runs[at].push(made);
      console.log(
        `  run ${run + 1}, ${modules[at].name}: ${seconds(made.time)}, load ${made.load.toFixed(1)}`,
      );
    }
  }
  const spreads = runs.map(spread);
  for (const [at, { median, low, high }] of spreads.entries()) {
    const { reads, rows, statements } = runs[at][0];
    console.log(
      `${modules[at].name}: median ${seconds(median)}, ${seconds(low)} to ${seconds(high)}; ${reads} reads, ${rows} rows read, ${statements} statements`,
    );
  }
  const more = spreads[1].median - spreads[0].median;
  const differ = Math.max(...spreads.map(({ low, high }) => high - low));
  const worse = more > differ;
  slower ||= worse;
  console.log(
    `the median after is ${seconds(Math.abs(more))} ${more > 0 ? "more" : "less"}, and the runs of one module differ by up to ${seconds(differ)}: ${worse ? "slower" : "not slower"}`,
  );
}
process.exit(slower ? 1 : 0);
