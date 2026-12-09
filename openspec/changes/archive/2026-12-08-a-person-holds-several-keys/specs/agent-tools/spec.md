## MODIFIED Requirements

### Requirement: No tool does what only a person may do

No tool SHALL accept, reject, register a person, add or remove a person's key, make a store or sign. `boom mcp` SHALL serve no `init`, `register`, `key add`, `key remove`, `accept` or `reject`, no tool SHALL take a `key`, and a command the server runs SHALL reach no person's key, so no call sets off a security key's prompt. A call naming a tool boom does not serve SHALL be answered with the JSON-RPC error `-32602`, naming it, running nothing.

#### Scenario: No person's act listed

- **WHEN** a client sends `tools/list`
- **THEN** no tool is named `init`, `register`, `key_add`, `key_remove`, `accept`, `reject` or `mcp`, and no tool takes `key`

#### Scenario: An accept asked of the server

- **WHEN** an agent calls `accept` with the target of a proposed version
- **THEN** boom answers with the JSON-RPC error `-32602` naming `accept`, and the version stays proposed

#### Scenario: A key given to propose

- **WHEN** an agent calls `propose` with every argument a proposal needs and `key` naming a security key registered to `ada`
- **THEN** the result is marked an error naming `key`, the key signs nothing, and the log is as it was

#### Scenario: The server holds no key

- **WHEN** a command the server runs asks for the signer of any key
- **THEN** it is refused, saying `boom mcp` signs nothing, and no key's program runs

#### Scenario: A key's add asked of the server

- **WHEN** an agent calls `key_add` with a person and a public key file
- **THEN** boom answers with the JSON-RPC error `-32602` naming `key_add` and saying that adding a key to a person is an owner's act, and the log is as it was
