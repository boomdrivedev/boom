# Spec Delta

## MODIFIED Requirements

### Requirement: The tables stop before an entry of a rule set that boom does not know

The tables SHALL stop before an entry whose rule set is later than the newest that boom knows, whatever other fields it holds, as before an event that boom does not read. Boom SHALL give no judgment of it or of any entry after it. Each requirement of a stopped store SHALL hold, and where boom names the event that stopped the tables, it SHALL name the entry's rule set too and say that a newer boom judges it.

#### Scenario: An entry of a later rule set between good entries

- **WHEN** a store holds two entries, and the sync brings an agent's `v1.Proposed` of rule set 17 and then an agent's `v1.Proposed` of rule set 10
- **THEN** every table is as it was at entry 2, `boom log --json` gives two entries and gives `stopped` as `{"number": 3, "event": "v1.Proposed", "rules": 17}`, and the store's log holds four events

#### Scenario: A relationship and a term of a context of a later rule set

- **WHEN** the sync brings an agent's `v8.Proposed` of a relationship of rule set 17 to one store, and an agent's `v1.Proposed` of a term that binds a context of rule set 17 to another
- **THEN** `boom log --json` gives each store's entries before it alone, and `stopped` gives its number, its event and `"rules": 17`

#### Scenario: One log under two judges

- **WHEN** a judge that knows rule set 10 at most and a judge that knows rule set 11 each materialize one log of three entries, of rule sets 10, 11 and 10
- **THEN** the tables of the first stand as at entry 1, the second counts all three entries, and the first store's tables, filled on by the second judge, are the second's

#### Scenario: A ledger file with an entry of a later rule set

- **WHEN** `boom import ledger` reads a file whose entry 4 is of rule set 17
- **THEN** it exits 3, naming entry 4 and rule set 17, and commits nothing
