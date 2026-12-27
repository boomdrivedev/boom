# Spec Delta

## MODIFIED Requirements

### Requirement: A commit through boom host holds at the base it read

`boom host` SHALL commit a command's events only where the store's last event, right before the write and after each send, is still the one that the command read before it judged them. Otherwise it SHALL answer that the store moved, and commit nothing. The command SHALL then read and judge again, up to 32 times, and exit 3 after the last.

#### Scenario: Two proposals at once

- **WHEN** `boom host` runs, and two processes each propose a different claim at the same moment
- **THEN** both exit 0, and the log holds both entries, one after the other, each counted

#### Scenario: A store that moves during a send

- **WHEN** a commit through `boom host` waits on the send of its file, and another commit to the same drive lands meanwhile
- **THEN** `boom host` answers the first that the store moved, with the number of the last event, and the log holds the second commit's event alone

#### Scenario: A store that stops during a send

- **WHEN** a commit through `boom host` waits on the send of its file, and an event that stops the tables lands meanwhile
- **THEN** `boom host` refuses the commit, naming that event, and commits nothing of it

## ADDED Requirements

### Requirement: A file's send holds up no other ask

While `boom host` sends the files of a commit to the cloud, it SHALL answer each other ask, a read or a commit, of the same drive and of each other drive, with no wait for the send. It SHALL count the commit as an ask in hand, so it does not end as idle before it has answered the commit.

#### Scenario: A read during a slow send

- **WHEN** a commit to the drive A waits on a cloud that does not answer, and a command reads the drive A and another reads the drive B
- **THEN** both reads are answered before the send ends

#### Scenario: A commit during a slow send

- **WHEN** a commit to the drive A waits on a cloud that does not answer, and a commit that lists no file comes for the drive A and one for the drive B
- **THEN** both are committed and answered before the send ends

#### Scenario: A send longer than the idle time

- **WHEN** a commit waits on a send for longer than the time after which `boom host` ends as idle, and no other ask comes
- **THEN** `boom host` answers the commit before it ends
