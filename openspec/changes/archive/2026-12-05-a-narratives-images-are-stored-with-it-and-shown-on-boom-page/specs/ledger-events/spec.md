## ADDED Requirements

### Requirement: An event fits one push of the sync

Boom SHALL refuse to commit an event, alone or through `boom host`, whose arguments, written as JSON, are more than 883 616 bytes: the 900 000 bytes that LiveStore's sync to Boomdrive Cloud takes in one push, less 16 KiB for the envelope of the push. Boom SHALL name the event's size and the limit, and the store SHALL NOT change.

#### Scenario: Three images that do not fit one event

- **WHEN** an agent proposes a narrative whose body names three PNG images of 400 000 bytes each
- **THEN** boom exits 2, names the size of the event and the limit of 883 616 bytes, and boom appends nothing

#### Scenario: An image of less than 1 MiB that does not fit

- **WHEN** an agent proposes a narrative whose body names one PNG of 700 000 bytes, which is more than 883 616 bytes in base64
- **THEN** boom exits 2, names the size of the event and the limit, and boom appends nothing

#### Scenario: An image that fits

- **WHEN** an agent proposes a narrative whose body names one PNG of 600 000 bytes
- **THEN** boom exits 0, and the event of the proposal carries the image

#### Scenario: An event too large through boom host

- **WHEN** boom is to commit through `boom host` an event whose arguments, written as JSON, are 883 617 bytes
- **THEN** `boom host` refuses it, names its size and the limit, and the store does not change
