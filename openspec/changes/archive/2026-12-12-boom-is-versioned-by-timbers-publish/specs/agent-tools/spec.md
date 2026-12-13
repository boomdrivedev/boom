## MODIFIED Requirements

### Requirement: boom mcp speaks the protocol on standard input and output

`boom mcp` SHALL read one JSON-RPC 2.0 message a line on standard input and write each answer as one line on standard output, writing nothing else there, answering each line before it reads the next, until its input ends, then exit 0. It SHALL answer `initialize` with the protocol version the client names, or `2025-06-18` where it names none, the `tools` capability and `serverInfo` naming `boom` and its version; `ping` with an empty result; and a notification with nothing.

#### Scenario: Initialized

- **WHEN** a client sends `initialize` naming the protocol version `2025-06-18`, then the notification `notifications/initialized`, then `ping`
- **THEN** boom answers the first with the protocol version `2025-06-18`, the `tools` capability and `serverInfo` naming `boom` and boom's version, the empty string for a boom of no version, answers nothing to the second, and answers the third with an empty result

#### Scenario: One answer before the next request

- **WHEN** `boom mcp --store <path>` runs as a program and is sent `initialize`, then `tools/list` once the first is answered, and then its input is closed
- **THEN** it writes each answer as one line of standard output before it is sent the next request, and exits 0

#### Scenario: A line that is not JSON

- **WHEN** a client sends a line that is not JSON, then `ping`
- **THEN** boom answers the first with the JSON-RPC error `-32700` and a null id, and answers the second

#### Scenario: A method it does not serve

- **WHEN** a client sends `resources/list`
- **THEN** boom answers with the JSON-RPC error `-32601` naming `resources/list`

#### Scenario: Asked for one JSON object

- **WHEN** `boom mcp --json` runs
- **THEN** it exits 2 with a `boom-refused/1` object saying `boom mcp` answers in the protocol's messages, and serves nothing

