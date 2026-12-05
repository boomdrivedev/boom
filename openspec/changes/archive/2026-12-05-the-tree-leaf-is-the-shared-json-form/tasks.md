## 1. The leaf

- [x] 1.1 The leaf's data is the RFC 8785 object of `args`, `client`, `name`, `number`, `parent` and `session`, and each event the store materializes, `boom verify` reads and the move replays holds its client id and its session id. `devenv shell -- moon run boom:test` proves the scenarios "A leaf computed" and "An argument changed"
- [x] 1.2 Boom computes the leaf of the claim's example. `devenv shell -- moon run boom:test` proves the scenario "The claim's example"

## 2. The checks

- [x] 2.1 Run `boom:format`, `boom:lint`, `boom:typecheck`, `boom:test`, `root:specs`, `root:changes` and `root:terms` through `sluice exec main`
