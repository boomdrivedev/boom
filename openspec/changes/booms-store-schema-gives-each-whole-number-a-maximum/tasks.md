## 1. The maximum

- [ ] 1.1 Each `integer` of `schema/v1/shared.schema.json` gives the `maximum` 9007199254740991, and the Rust that weir writes from the schema does not change. `devenv shell -- moon run boom:test` proves the scenarios "Each whole number's maximum", "A file's size past the maximum" and "The Rust held to the schema"
- [ ] 1.2 The README's paragraph on the schema names the maximum. `devenv shell -- moon run root:format` proves its form

## 2. The checks

- [ ] 2.1 Run `boom:format`, `boom:lint`, `boom:typecheck`, `boom:test`, `judge:test`, `root:format`, `root:specs`, `root:changes` and `root:terms` through `sluice exec main`
