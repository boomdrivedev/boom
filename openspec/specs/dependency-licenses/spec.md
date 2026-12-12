# dependency-licenses Specification

## Purpose
The gate's read of the license of each crate that boom's build takes, so that no dependency binds boom's own license, MIT OR Apache-2.0.

## Requirements

### Requirement: The gate fails a crate whose license would bind boom's

`boom:lint` and `judge:lint` SHALL read, with cargo-deny and no network, the license of each crate that the build of boom and of `boom-judge` resolves, for every target and every feature. Each SHALL fail where a crate has no license, or only licenses that `deny.toml` does not list. `deny.toml` SHALL list only licenses that leave boom free to be MIT OR Apache-2.0, and SHALL name each crate whose license it clarifies and the file it reads the license from.

#### Scenario: Each crate's license is on the list

- **WHEN** `boom:lint` and `judge:lint` run cargo-deny with `deny.toml` over boom's crates and the judge's
- **THEN** every crate has a license on the list, or an OR of licenses with one on it, and both tasks pass

#### Scenario: A crate with a license off the list

- **WHEN** a crate that boom's build resolves has no license, or only a license that `deny.toml` does not list, such as GPL-3.0
- **THEN** cargo-deny names the crate and `boom:lint` fails
