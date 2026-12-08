# Tasks

Each scenario of the delta spec `persons-acts` is proved by the moon
task that its task names, run as written.

## 1. The accept by cause

- [x] 1.1 `crates/boom/src/tests/batches.rs` gives the test `an_accepted_version_that_names_the_cause_is_left_as_it_is`: `money-has-currency@<v1>` names the cause and is accepted, `money-has-currency@<v2>` amends it with the same cause, `boom accept --waiting` gives the cause's batch as `money-has-currency@<v2>` alone, and `boom accept --cause` accepts it alone. On main the accept refuses: "boom accept names each claim one time: it names money-has-currency twice"
- [x] 1.2 `accept_takes` in `crates/boom/src/cli.rs` puts in the entry of an accept by cause the proposed versions of the cause's batch, then the cause where it is accepted already and no version of its claim is among them (design, decisions 1 and 2). `devenv shell -- moon run boom:test` proves the scenarios "A cause and its two versions", "A superseded draft is left out", "A cause that no version names" and "An accepted version that names the cause"

## 2. The checks

- [x] 2.1 Run `boom:format`, `boom:lint`, `boom:typecheck`, `boom:test`, `root:format`, `root:specs`, `root:changes` and `root:terms` through `sluice exec main`
