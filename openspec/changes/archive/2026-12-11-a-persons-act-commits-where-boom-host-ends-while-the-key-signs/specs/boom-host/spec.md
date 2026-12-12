## ADDED Requirements

### Requirement: A command holds no connection to boom host while a person's key signs

Before a person's key signs an act, a command SHALL close its connection to `boom host`, or to the command that holds the store alone. Once the key has signed, the command SHALL open the store again as a write opens it, and commit the act at the base that it then reads. A command that holds the store alone SHALL hold it while the key signs.

#### Scenario: A command of another version ends boom host while the key signs

- **WHEN** `boom accept` reads through `boom host`, and a command of another version asks `boom host` to end while the person's key signs
- **THEN** `boom host` ends while the key signs, the accept exits 0, and its entry counts

#### Scenario: boom host ends idle while the key signs

- **WHEN** `boom accept` reads through `boom host`, and the person's key signs after the idle time of `boom host` has passed
- **THEN** `boom host` ends while the key signs, the accept exits 0, and its entry counts

#### Scenario: A note and a reject while boom host ends

- **WHEN** `boom note` or `boom reject` reads through `boom host`, and `boom host` ends while the person's key signs
- **THEN** the act exits 0, and its entry counts
