# boom-host Specification

## Purpose
boom's resident, `boom host`: the one process on a host that leads
boom's store for each drive that a command asks of it and syncs it with
the drive's object, how a command reaches it or opens a store alone, and
when it starts and ends.

## Requirements

### Requirement: boom host leads boom's stores

`boom host` SHALL open the boom store of each drive that an ask names, through `weir-resident`, and hold it while it runs. Where an account's `host.toml` names the drive, the store SHALL sync with the drive's object. The store of a drive that no account holds, whatever its id, one that the host's own `host.toml` lists among them, and that of the drive `local` SHALL have no backend.

#### Scenario: A drive that host.toml names

- **WHEN** `boom host` opens the store of a drive that an account's `host.toml` names
- **THEN** the store's backend is the cloud's `/sync` at that file's `cloud_origin`

#### Scenario: A drive that no account holds

- **WHEN** an account's `host.toml` names the drive `d-1` alone, and `boom host` opens the store of the drive `d-2`
- **THEN** the store of `d-2` has no backend and opens no connection, and its folder is `stores/boom_d-2/`

#### Scenario: A drive of the host's own host.toml

- **WHEN** the host's own `host.toml`, at the top of flume's configuration folder, names the drive `d-2` and a `cloud_origin`, no account's `host.toml` names `d-2`, and `boom host` opens its store
- **THEN** the store of `d-2` has no backend and opens no connection

#### Scenario: The drive local

- **WHEN** `boom host` opens the store of the drive `local`
- **THEN** the store has no backend and opens no connection

### Requirement: One boom host runs for each folder

One `boom host` SHALL run for each folder that `--store` names, and hold the folder's lock while it runs. A `boom host` that starts with no `--managed` and finds the lock held SHALL ask for it again for up to 1 second, since a command that looks whether the folder is free holds the lock for an instant. Where the lock is held still, it SHALL exit 3 and say that one runs.

#### Scenario: A second boom host

- **WHEN** `boom host --store <folder>` runs, and a second `boom host --store <folder>` starts
- **THEN** the second exits 3 and says that a `boom host` runs for that folder, and the first runs on

#### Scenario: A boom host that starts while a command looks

- **WHEN** a command holds the folder's lock for an instant to look whether the folder is free, and `boom host --store <folder>` starts in that instant
- **THEN** `boom host` takes the lock once the command lets it go, and answers on `host.sock`

### Requirement: A command asks boom host where it answers

Each command SHALL first ask `boom host` on the socket `host.sock` in the folder that `--store` names. The asks and answers SHALL be JSON lines, a `hello` first, each naming boom's version, empty where there is none, its revision, the tree id of the files that it was built from, and its build. Where `boom host` answers, the command SHALL read the store's tables and commit its events through it, unless the command is newer and has it take over.

#### Scenario: A read through boom host

- **WHEN** `boom host` runs and holds the store, and `boom query --repository shop --json` runs
- **THEN** the query answers from the store's tables through `boom host`, and does not open the store

#### Scenario: The hello

- **WHEN** a command of the version `0.44.0` asks a `hello` of `boom host`
- **THEN** the ask names `0.44.0`, the command's revision and its build, and the answer names the version, the revision and the build of `boom host`

#### Scenario: The hello of a prerelease

- **WHEN** a command of the version `0.45.3-pre.2` asks a `hello` of a `boom host` of the version `0.45.3-pre.2`
- **THEN** the ask and the answer each name `0.45.3-pre.2`

#### Scenario: A boom host of another version

- **WHEN** a `boom host` of the version `0.43.0` answers, and a boom of the version `0.44.0` runs `boom propose`
- **THEN** that `boom host` is asked to take over and ends, and the proposal is committed to the store

#### Scenario: A newer boom host

- **WHEN** a `boom host` of the version `0.44.0` answers, and a boom of the version `0.43.0` runs `boom propose`
- **THEN** `boom host` is not asked to end or to take over and runs on, and the proposal is committed through it

#### Scenario: A command of no version

- **WHEN** a `boom host` of the version `0.43.0`, or of no version, answers, and a boom of no version runs `boom propose`
- **THEN** `boom host` is not asked to end or to take over and runs on, and the proposal is committed through it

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

### Requirement: boom host takes no commit for a drive whose rules are signed elsewhere

`boom host` SHALL read the file `signed-elsewhere/<drive>` at each `commit` and each `look`, and refuse both while the file stands, with the words that a command gives, whatever version asks. So a file laid down, changed or taken away while it holds the store SHALL count at the next ask. It SHALL say each change of the file, its loss among them, in one line of its log.

#### Scenario: A file laid down while boom host runs

- **WHEN** `boom host` holds the store of a drive, the drive's file is then laid down, and a command commits a proposal through `boom host`
- **THEN** `boom host` refuses with the place's name, and the log holds the same events as before

#### Scenario: A file that is gone

- **WHEN** `boom host` holds the store of a drive whose file stood, and the file is gone
- **THEN** `boom host` writes one line that names the drive and says that its store takes entries from this computer

### Requirement: boom host says whether a store takes an act

`boom host` SHALL answer the ask `look`, which gives a drive and events, with whether the drive's store takes each event at a commit, as the cloud speaks the store. It SHALL commit nothing. Where the store does not take one, it SHALL refuse with the words of the commit's refusal and what to do. A command that reads through `boom host` SHALL ask it before a person's key signs. Where a `boom host` does not know the ask, the command SHALL hold the events to what its own boom offers.

#### Scenario: A boom host whose store does not take the event

- **WHEN** a `boom host` leads the store and does not offer `v2.KeyAdded`, and a command whose boom offers it runs `boom key add`
- **THEN** the command exits 2 with the words of `boom host`, no key is asked for a touch, and nothing is appended

#### Scenario: A boom host that does not know the look

- **WHEN** a `boom host` of a boom before the ask `look` answers a command's `look` with a refusal of an ask that it does not know
- **THEN** the command goes on, holding the events to what its own boom offers

### Requirement: A command opens the store alone where no boom host answers

Where no `boom host` answers, a command SHALL open the drive's store itself, with no backend, for its own length, and shut it before it exits. Where another process holds the store, a command SHALL ask it if it is `boom host`. A read SHALL then ask it on `reads.sock`, and read through it where it answers with the command's own version and revision. Otherwise a command SHALL wait for the store, and after 30 seconds exit 3 and name the store.

#### Scenario: A read with no boom host

- **WHEN** no `boom host` runs, and `boom show <name> --json` runs
- **THEN** it answers from the store's tables, starts no process, opens no connection, and the store is free when it exits

#### Scenario: A store held past the limit

- **WHEN** another process holds the store for more than 30 seconds, it is not `boom host`, and `boom propose` runs
- **THEN** boom exits 3, names the store, and commits nothing

#### Scenario: A read while a command holds the store

- **WHEN** another boom command holds the store alone, and `boom show <name> --json` runs
- **THEN** it exits 0 and answers from the store's tables through that command, while that command still holds the store

### Requirement: Only a write to a drive that host.toml names starts boom host

Where no `boom host` answers, a command that writes to a drive whose store syncs SHALL start `boom host`, and commit through it, unless the command is older than the newest version that has run as `boom host` or may start none. A read SHALL start none, except in place of an older one that it had end, or where it waits for the Boom of a drive that the computer joined. A write to a drive that no account holds, or to the drive `local`, SHALL start none.

#### Scenario: A write to a drive of the cloud

- **WHEN** no `boom host` runs, an account's `host.toml` names the drive `<id>`, and `boom propose --drive <id>` runs
- **THEN** boom starts `boom host`, which holds the store of `<id>`, and the proposal is committed through it

#### Scenario: A write from a boom older than the newest boom host

- **WHEN** no `boom host` runs, `resident/newest` names `0.45.0`, an account's `host.toml` names the drive `<id>`, and a boom of the version `0.44.0`, or of no version, runs `boom propose --drive <id>`
- **THEN** it starts no `boom host`, says on its standard error that it starts none, naming `0.45.0` and `resident/newest`, and the proposal is committed to the store of `<id>` opened alone

#### Scenario: A read starts none

- **WHEN** no `boom host` runs, an account's `host.toml` names the drive `<id>`, whose store here is whole, and `boom query --drive <id> --repository shop` runs
- **THEN** no `boom host` runs after it

#### Scenario: A read in place of an older boom host

- **WHEN** a `boom host` of `0.44.0` that a command started runs, an account's `host.toml` names the drive `<id>`, and a boom of `0.45.0` runs `boom log --drive <id>`
- **THEN** the older one ends, and a `boom host` of `0.45.0` answers after the read

#### Scenario: A write to the drive local

- **WHEN** no `boom host` runs, and `boom propose` runs for the drive `local`
- **THEN** the proposal is committed with the store opened alone, and no `boom host` runs after it

#### Scenario: A write to a drive that no account holds

- **WHEN** no `boom host` runs, an account's `host.toml` names the drive `d-1` alone, and `boom propose --drive d-2` runs
- **THEN** the proposal is committed to the store of `d-2` opened alone, and no `boom host` runs after it

### Requirement: The boom host that a command wakes belongs to the computer

A command SHALL wake `boom host` by weir-resident's wake alone, by which the user's service manager starts it. It SHALL go on when what ran the command ends. Where the user has no service manager, the command SHALL say so and that the next write wakes it again. A `boom host` whose folder lies in the temporary folder of the command that wakes it SHALL belong to that run and end with it, unless that temporary folder holds the home folder of the user's account.

#### Scenario: An agent whose command woke it

- **WHEN** an agent's `boom propose` wakes `boom host`, and every process that the agent started is ended
- **THEN** `boom host` runs on and answers the next command

#### Scenario: A test's own folder

- **WHEN** a test whose folder of boom's stores lies in its temporary folder wakes `boom host`
- **THEN** no service manager is asked, and `boom host` is a process of the test's run

#### Scenario: A temporary folder above the home folder

- **WHEN** `TMPDIR` names the home folder, or a folder above it, and a command wakes `boom host` for a folder in the home folder
- **THEN** it belongs to the computer

### Requirement: A command says that the keychain may not open

Where launchd starts the `boom host` that a command wakes in the user's domain, since nobody is signed in at the screen, the command SHALL say in one line that the keychain may not open there, so that nothing may be sent, and how to end that `boom host` once the person is signed in.

#### Scenario: A write over SSH

- **WHEN** launchd starts `boom host` as `user/501/<label>`
- **THEN** the command's line names the keychain and `launchctl bootout user/501/<label>`

### Requirement: boom host reads the accounts that its waker reads

A command that wakes `boom host` SHALL give it its folder as `--store` and the accounts folder that the command reads as `--accounts`, each by its whole path. `boom host`, with `--managed` or not, SHALL read which drives sync, with which cloud and key, from the `host.toml` files of the folder that `--accounts` names, else of `flume/accounts/` in the configuration folder.

#### Scenario: Accounts in another folder

- **WHEN** `boom host`, or `boom host --managed`, starts with `--accounts <folder>`, whose account's `host.toml` names the drive `d-1`, and its own configuration folder holds no account
- **THEN** it opens the store of `d-1`, synced with the cloud

### Requirement: boom host is given no more of its waker's than it needs

Of its waker's variables, boom SHALL name for `boom host` `XDG_CONFIG_HOME` alone, beyond those that weir gives each resident. The calls of `boom host` SHALL take no proxy and trust the roots built into boom.

#### Scenario: A waker with a token

- **WHEN** a command whose environment holds an agent's token, `BOOM_DRIVE` and `BOOM_CORRELATION` wakes `boom host` for the computer
- **THEN** `boom host` holds none of the three, and the line `woken by` of its log names none of them

### Requirement: A command starts no boom host where it may not

Where the service manager refuses or fails to start `boom host`, or the command may not open the socket `host.sock`, the command SHALL start none itself. It SHALL say why in one line on its standard error, and, where none runs, that the drive sends and receives nothing meanwhile. A write, and a read that had an older one end, SHALL then go on with the store opened alone. A command that waits for a drive's Boom SHALL exit 3 with that line.

#### Scenario: A write that the service manager refuses

- **WHEN** no `boom host` runs, an account's `host.toml` names the drive `<id>`, and `boom propose --drive <id>` runs in a sandbox whose service manager refuses
- **THEN** no `boom host` runs after it, its line names the service manager's words and `boom host`, and the proposal is committed to the store opened alone

#### Scenario: A socket that a sandbox shuts off

- **WHEN** `boom propose --drive <id>` runs where the system does not let it open `host.sock`
- **THEN** it wakes no `boom host`, names the socket and says to run the command outside of the sandbox, and goes on with the store opened alone

#### Scenario: A read whose new boom host is refused

- **WHEN** `boom log --drive <id>` has an older `boom host` end, and the service manager refuses to start the new one
- **THEN** it exits 0 with the log, and its one line names the refusal and that the drive sends and receives nothing

#### Scenario: A first command in a sandbox

- **WHEN** the computer has no store of the drive `d-1`, which an account's `host.toml` names, and `boom log --drive d-1` runs where the service manager refuses
- **THEN** it exits 3 with one line that names `d-1` and why, and makes no store

### Requirement: A store held out of reach is named at once

Where a command finds a store held while a `boom host` runs for its folder, and the system does not let the command open `host.sock`, the command SHALL wait for nothing, exit 3, and name the store, the socket and the way on.

#### Scenario: A read in a sandbox

- **WHEN** `boom host` holds the store of `<id>`, and `boom log --drive <id>` runs where the system does not let it open `host.sock`
- **THEN** it exits 3 at once, names the socket and says to run the command outside of the sandbox

### Requirement: A boom host that ends as it starts is named at once

Where the `boom host` that a command woke has ended before it answered, and no other holds the folder's lock, the command SHALL wait no longer. It SHALL say so in one line, with the last line of `host.log`, and go on as where none may be started.

#### Scenario: A boom host that cannot start

- **WHEN** a command wakes `boom host`, which writes why it cannot start and exits 3
- **THEN** the command's line gives those words, and the command does not wait 30 seconds

### Requirement: A wake waits for a boom host that ends

`boom host` SHALL name its process as one that ends, by weir-resident's call, before it takes no more asks, whatever its end. A command that wakes `boom host` while that process still runs SHALL wait for its end and then have the next one started, and SHALL NOT take the one that ends for its answer. Where that one has not ended after 30 seconds, the command SHALL go on as where none may be started.

#### Scenario: A write while boom host finishes its work

- **WHEN** a `boom host` that was asked to end still sends a commit's file, and `boom propose` for a drive that syncs runs
- **THEN** `resident/ending` names the first one's process, the proposal is committed one time, and no `boom host` starts before the first has ended

### Requirement: A computer that joins a drive gets its Boom by itself

Where an account's `host.toml` names the drive, and its store here is not made, holds no event or does not hold the whole log yet, a command SHALL open it through `boom host`, which it starts where none answers. `boom host` SHALL make the store with the cloud as its backend, pull the log, and write no first entry. The command SHALL wait up to 10 seconds for the whole log, and then answer.

#### Scenario: The first command

- **WHEN** an account's `host.toml` names the drive `d-1`, whose log in the cloud holds 3 entries, the computer has no store of `d-1`, no `boom host` runs, and `boom log --drive d-1 --json` runs
- **THEN** it starts `boom host`, which makes the store and pulls the log, and it exits 0 with the 3 entries

#### Scenario: A write first

- **WHEN** the first command on that computer is `boom propose --drive d-1`
- **THEN** the proposal is entry 4, after the 3 entries of the cloud

#### Scenario: An empty log laid by hand

- **WHEN** the folder `stores/boom_d-1/` holds an `eventlog.db` with no event, and `boom log --drive d-1` runs
- **THEN** boom brings the Boom of `d-1` into that store, and answers from the whole log

#### Scenario: The drive's store put aside

- **WHEN** the folder `stores/boom_d-1/` is moved away while no `boom host` runs, an account's `host.toml` still names `d-1`, and `boom log --drive d-1` runs
- **THEN** boom makes the store again and brings the cloud's whole log into it

### Requirement: A store that is not whole yet has a mark

`boom host` SHALL mark a store with the file `arriving` in the store's folder before its first pull, and take the mark away once the store holds an entry and every event that the cloud held. A `boom host` that ends in the middle SHALL leave the mark, and the next command SHALL go on with the pull. No command SHALL name a marked store among the stores of its folder.

#### Scenario: A whole store

- **WHEN** the first command on a computer that joined the drive `d-1` answers
- **THEN** the folder of the store of `d-1` holds no `arriving`

### Requirement: No command answers from a part of a log

While a store has its mark, each command SHALL exit 3 once its wait ends, with one line that says that the drive's Boom is still arriving, and how many of its entries came. `boom host` SHALL run no `read`, `commit` or `look` on such a store, whatever the version of the command that asks. Where the store holds a part of its log and no account's `host.toml` names the drive any more, a command SHALL exit 3 and say so.

#### Scenario: A command while the first pull runs

- **WHEN** 2 of the 3 entries of the drive `d-1` came to the computer, and `boom query --drive d-1 --repository shop` runs
- **THEN** it exits 3, gives no claim, and its one line on standard error says that the Boom of `d-1` is still arriving, 2 of 3 entries so far

#### Scenario: A boom host that ends in the middle

- **WHEN** the `boom host` that brought those 2 entries ends, and `boom log --drive d-1` runs while the cloud answers
- **THEN** boom starts another `boom host`, which brings the third entry, and the command gives all 3

### Requirement: A Boom that cannot come says why in one line

Where the cloud cannot be reached, refuses the computer's key, or says that the account does not hold the drive, a command that waits for the drive's Boom SHALL exit 3 with one line that names the cause and the way on, and SHALL NOT name `boom init`. The store that is left SHALL keep its mark, so no later command takes it for a drive with no rules. Once the drive's attachment is another, `boom host` SHALL open the store with it at the next ask, with no wait for the hour of a refusal.

#### Scenario: The cloud away

- **WHEN** the computer has no store of the drive `d-1`, which an account's `host.toml` names, the cloud refuses each connection, and `boom query --drive d-1 --repository shop` runs
- **THEN** it exits 3 with one line that names the cloud's address and says that this computer has not reached it, and to run the command again once it can

#### Scenario: The cloud away from a computer that has its Boom

- **WHEN** the computer's store of `d-1` holds the whole log, the cloud refuses each connection, and `boom propose --drive d-1` and then `boom log --drive d-1` run
- **THEN** both exit 0, the log gives the proposal, and its event waits to be sent

#### Scenario: A refused key

- **WHEN** the cloud refuses the computer's key, and `boom query --drive d-1 --repository shop` runs
- **THEN** it exits 3 with one line that says so and names `flume host attach`

#### Scenario: Attached again

- **WHEN** the computer is then attached again with a key that the cloud takes, and `boom log --drive d-1` runs while the same `boom host` runs
- **THEN** it gives the whole log

#### Scenario: A drive that the account does not hold any more

- **WHEN** the cloud answers the ask for the sync token of the store of `d-1` that the account holds no such drive
- **THEN** the command exits 3 with one line that says so, and names `flume host attach` and `--drive`

### Requirement: boom host ends when idle

A `boom host` that no service manager started SHALL end once no ask has come for 10 minutes, none of its stores holds an event that waits to sync, and none that is connected to the cloud still pulls its first log. Any `boom host` SHALL end when an ask to end or to take over passes, and when it is stopped, and SHALL shut each store before it exits.

#### Scenario: Idle

- **WHEN** `boom host` holds the store of the drive `local` and no ask comes for 10 minutes
- **THEN** it shuts the store and exits 0, the store is free, and the last line of its log is `ends: idle for 600s` after its time and `boom host: `

#### Scenario: Events that wait to sync

- **WHEN** `boom host` holds the store of a drive that `host.toml` names, with an event that the object has not taken, and no ask comes for 10 minutes
- **THEN** it runs on until the object takes the event, and then ends

#### Scenario: Idle under a service manager

- **WHEN** `boom host --managed` leads the folder and no ask comes for 30 minutes
- **THEN** it runs on

### Requirement: A managed boom host takes the place of one that a command started

`boom host --managed`, which a service manager starts, SHALL ask the `boom host` that holds the folder's lock one time to end, where that one is not newer and a command started it, and take its place once it has ended. It SHALL ask one that a service manager started only where that one is older. Its `hello` SHALL say `managed`. The one that ends SHALL first answer each ask that it has begun.

#### Scenario: An act in hand

- **WHEN** a `boom host` that a command started sends the file of a commit, and `boom host --managed` of the same version starts
- **THEN** the first answers the commit and ends with `ends: asked to end by <version>, pid <pid>`, the second leads the folder, and the log holds the commit one time

#### Scenario: Two at once

- **WHEN** two `boom host --managed` of one version start for one folder
- **THEN** one leads the folder, the other asks it nothing that ends it, and leads once it has ended

#### Scenario: A newer managed boom host

- **WHEN** `boom host --managed` of `0.44.0` leads the folder, and one of `0.45.0` starts
- **THEN** the first ends with `ends: 0.45.0 takes over`, and the second leads

### Requirement: A managed boom host waits for one that does not end

Where the `boom host` that holds the folder's lock has not ended 30 seconds after `boom host --managed` found it, the managed one SHALL say one time which process it waits for, by its process id, and its version where it gave one. It SHALL then look every 5 seconds until it leads, and never end the other by a signal.

#### Scenario: One that does not answer

- **WHEN** a `boom host` takes the connection of `boom host --managed` and answers no ask
- **THEN** the managed one says `waits for process <pid> to end`, asks it nothing more, runs on, and leads once that process has ended

### Requirement: A managed boom host leaves a newer one alone

Where a newer version runs or has run as `boom host` in the folder, `boom host --managed` SHALL ask it nothing that ends it, say on its log both versions and to update the service, and exit 0. It SHALL exit 75 after each run that ended, whatever the cause, and with another code than 0 where it could not start, so that a service that starts again only what failed starts it again in each case but the first.

#### Scenario: An older service

- **WHEN** a `boom host` of `0.46.0` runs, and `boom host --managed` of `0.45.0` starts
- **THEN** the second names `0.46.0` and `0.45.0`, says to update the service and exits 0, and the first runs on

#### Scenario: An end that its service follows

- **WHEN** a command's ask to end, or `SIGTERM`, ends `boom host --managed`
- **THEN** it exits 75

### Requirement: A managed boom host leads each store that syncs

`boom host --managed` SHALL open each store of its folder whose drive an account's `host.toml` names when it starts, with no ask, and look again each minute for a store to open and for a store whose attachment changed, which it opens again.

#### Scenario: Events that the one before had not sent

- **WHEN** the store of the drive `d-1` lies in the folder, an account's `host.toml` names `d-1`, and `boom host --managed` starts
- **THEN** it opens the store, synced with the cloud, with no ask of a command

### Requirement: A command goes on through the next boom host

Where a `boom host` closes the connection of a command and another takes its place, the command SHALL ask that one again. It SHALL write a commit again only where the log does not hold its events after the base. It SHALL wait up to 30 seconds while a process holds the folder's lock, and 1 second once none does.

#### Scenario: A hand-over in the middle of a command

- **WHEN** a command has read through a `boom host` that then ends for `boom host --managed`, and the command commits
- **THEN** the commit is written through the managed one

#### Scenario: A lost answer

- **WHEN** a `boom host` writes a commit and ends before its answer reaches the command
- **THEN** the command finds its event in the log through the next `boom host`, and the log holds it one time

### Requirement: A newer command waits for the service's next boom host

Where a command has a `boom host` end that says `managed`, it SHALL wait up to 30 seconds for the next one, use it as it is and start none. Where the next one is older than the command too, whether or not it says `managed`, the command SHALL name both versions and say to update the service. Where none comes, a command for a drive that syncs SHALL say so and open the store alone.

#### Scenario: A service that still starts the older boom

- **WHEN** `boom host --managed` of `0.44.0` leads the folder, a command of `0.45.0` runs, and the service manager starts `0.44.0` again
- **THEN** the command goes on through that one, asks it nothing that ends it, and says to update the service, naming `0.44.0` and `0.45.0`

#### Scenario: A service with no --managed

- **WHEN** a command of `0.45.0` has a `boom host` of `0.44.0` end that does not say `managed`, and one of `0.44.0` answers in its place
- **THEN** the command goes on through that one, and names `0.44.0` and `0.45.0` and says to update the service

### Requirement: boom host sends a commit's files before it commits

Where the drive's store syncs, `boom host` SHALL, before it commits a command's events, ask the cloud for an upload of each file that the events list, on a sync token of the drive's boom store, with at most 64 files in one ask. It SHALL put each file that the cloud does not hold by its upload's URL, with the upload's headers and the bytes that `files.sqlite` keeps, and then commit the events.

#### Scenario: A file that the cloud does not hold

- **WHEN** an account's `host.toml` names the drive `<id>` at a cloud that answers, and `boom propose --drive <id>` proposes a narrative with an image that the cloud does not hold
- **THEN** the cloud gets the image's bytes at its upload's URL, with its size and its SHA-256 in the upload's headers, the event is committed after the put, and boom exits 0

#### Scenario: A file that the cloud holds

- **WHEN** an account's `host.toml` names the drive `<id>`, and a commit through `boom host` lists a file that the cloud answers as held
- **THEN** `boom host` puts nothing, and commits the events

#### Scenario: More files than one ask

- **WHEN** an account's `host.toml` names the drive `<id>`, and a commit through `boom host` lists 65 files
- **THEN** `boom host` asks for the uploads of 64 files and then of 1, and puts each that the cloud does not hold

#### Scenario: A drive with no cloud

- **WHEN** `boom host` runs, and a commit through it lists a file for the drive `local`
- **THEN** `boom host` makes no call to the cloud, and commits the events

### Requirement: The put of an image names its type

The put of an image SHALL carry the image's type as `Content-Type`, by the reading of its bytes that `boom propose` takes an image by, and the put of an SVG SHALL carry `Content-Disposition: attachment` too, since an SVG can hold a script: an image element draws it, and its link downloads it. The put of any other file SHALL carry neither header.

#### Scenario: An SVG that the cloud does not hold

- **WHEN** a commit through `boom host` lists an SVG that the cloud does not hold, for a drive that syncs
- **THEN** the put carries `Content-Type: image/svg+xml` and `Content-Disposition: attachment` beside the upload's headers, which name neither

#### Scenario: A file of words that the cloud does not hold

- **WHEN** a commit through `boom host` lists a Markdown file that the cloud does not hold, for a drive that syncs
- **THEN** the put carries the upload's headers, and no `Content-Type` and no `Content-Disposition`

### Requirement: A commit goes on where its files cannot be sent

Where an ask or a put fails, or the sends of one commit pass 15 seconds, `boom host` SHALL stop them, commit the events, and answer the command as where each file was sent. Where the last send for the drive failed less than a minute before, it SHALL send nothing before the commit.

#### Scenario: A cloud that refuses every connection

- **WHEN** a `host.toml` names the drive `<id>` at an origin that refuses every connection, and `boom propose --drive <id>` proposes a narrative with an image
- **THEN** boom exits 0, and the store holds the proposal, which waits to sync

#### Scenario: A cloud that does not answer

- **WHEN** a `host.toml` names the drive `<id>` at a cloud that never answers an ask for uploads, and a commit through `boom host` lists a file
- **THEN** `boom host` commits the events 15 seconds after the ask, and answers the command

#### Scenario: A commit soon after a failed send

- **WHEN** a send for the drive `<id>` failed, and a commit through `boom host` that lists a file comes less than a minute later
- **THEN** `boom host` makes no call to the cloud before it commits the events

### Requirement: boom host sends the files of each event that waits to push

While an event of a store that syncs waits to push and lists a file that the cloud has neither answered as held nor taken from `boom host` since it started, `boom host` SHALL send the file with no command, and try again each minute until the cloud holds it.

#### Scenario: A send that failed at the commit

- **WHEN** the cloud failed the ask for uploads at a commit through `boom host`, and answers from then on, while the event waits to push
- **THEN** `boom host` puts the event's file within a minute, with no command

#### Scenario: An event that waited while boom host was down

- **WHEN** the store of the drive `<id>` holds an event that waits to push and lists a file that the cloud does not hold, and `boom host` starts and opens the store
- **THEN** `boom host` puts the file, with no commit

#### Scenario: A file sent once

- **WHEN** `boom host` has put a file of an event that waits to push, and the event still waits a minute later
- **THEN** `boom host` makes no ask for that file again

### Requirement: A refused token holds the sends of its drive for an hour

Where the cloud refuses the ask for a sync token for the sends of a drive, `boom host` SHALL ask the cloud nothing for that drive's sends for an hour. Each commit in that hour SHALL go on with no send.

#### Scenario: A refused token

- **WHEN** the cloud refuses the ask for a sync token of the drive `<id>`'s store, and commits through `boom host` that list files come over the next hour
- **THEN** `boom host` makes no call to the cloud for that drive's sends in that hour, commits each command's events, and asks again after the hour

### Requirement: boom host fetches each file that a drive lacks

Where a store that `boom host` holds syncs with the cloud, and the store's table `files` lists a file that `files.sqlite` does not keep, `boom host` SHALL, with no command, ask the cloud for a download of the file, on a sync token of the drive's store, with at most 64 files in one ask, and get each file that the cloud holds by its download's URL. A drive whose store has no backend SHALL fetch nothing.

#### Scenario: A file that another machine made

- **WHEN** a `host.toml` names the drive `<id>` at a cloud that answers, `boom host` holds its store, and the store holds an event, made on another machine, that lists an image that `files.sqlite` does not keep and the cloud holds
- **THEN** `boom host` gets the image's bytes by its download's URL and keeps them in `files.sqlite`, with no command

#### Scenario: A file that the machine keeps

- **WHEN** a `host.toml` names the drive `<id>`, and each file that its store lists is one that `files.sqlite` keeps
- **THEN** `boom host` makes no ask for downloads

#### Scenario: A file fetched once

- **WHEN** `boom host` has kept a file that it fetched for the drive `<id>`, and a later event of the store lists the same file
- **THEN** `boom host` makes no ask for that file again

#### Scenario: More files than one ask for downloads

- **WHEN** a `host.toml` names the drive `<id>`, and its store lists 65 files that `files.sqlite` does not keep and the cloud holds
- **THEN** `boom host` asks for the downloads of 64 files and then of 1, and keeps each of the 65

#### Scenario: A drive with no cloud fetches nothing

- **WHEN** `boom host` holds the store of the drive `local`, whose table `files` lists a file that `files.sqlite` does not keep
- **THEN** `boom host` makes no call to the cloud

### Requirement: boom host keeps a fetched file only once its bytes match

`boom host` SHALL keep a fetched file in `files.sqlite` only where its bytes are the size that the store lists and their SHA-256 is its fingerprint. It SHALL stop reading a download once it passes that size, and SHALL keep nothing of a file whose bytes do not match.

#### Scenario: Bytes that do not hash to the fingerprint

- **WHEN** a download's URL answers bytes of the file's size whose SHA-256 is not the file's fingerprint
- **THEN** `files.sqlite` keeps nothing under the fingerprint, and nothing under the bytes' own SHA-256

#### Scenario: More bytes than the file's size

- **WHEN** a download's URL answers 10 MiB for a file whose listed size is 5 bytes
- **THEN** `files.sqlite` keeps nothing under the fingerprint

### Requirement: A fetch that leaves a file lacking waits a minute

Where a drive's fetch ends with a file that it did not keep, because the cloud does not hold it, an ask or a get failed, or its bytes did not match, `boom host` SHALL ask the cloud for no download for that drive for a minute, and SHALL ask again after it.

#### Scenario: A file that the cloud does not hold

- **WHEN** the store of the drive `<id>` lists a file that `files.sqlite` does not keep, and the cloud answers it as not held
- **THEN** `boom host` gets nothing for it, makes no ask for downloads of the drive for a minute, and asks again after it

#### Scenario: A cloud that refuses every fetch

- **WHEN** a `host.toml` names the drive `<id>` at an origin that refuses every connection, and its store lists a file that `files.sqlite` does not keep
- **THEN** `boom host` asks for the file's download again a minute after each failure, and no sooner

### Requirement: A fetch spends no command's time

`boom host` SHALL run each fetch apart from the commands that ask it: while a fetch of a drive waits on the cloud, `boom host` SHALL answer each read and commit of that drive as where no fetch runs.

#### Scenario: A read while a fetch waits

- **WHEN** a fetch of the drive `<id>` waits on a download's URL that never answers, and `boom query --drive <id> --repository shop` runs
- **THEN** the query answers while the fetch still waits

### Requirement: A refused token holds the fetches of its drive for an hour

Where the cloud refuses the ask for a sync token of a drive's store, for a send or for a fetch, `boom host` SHALL ask the cloud for no download for that drive for an hour, and SHALL ask again after the hour.

#### Scenario: A refused token holds the fetches

- **WHEN** the cloud refuses the ask for a sync token of the drive `<id>`'s store, and the store lists a file that `files.sqlite` does not keep, over the next hour
- **THEN** `boom host` makes no ask for downloads of that drive in that hour, and asks again after the hour

### Requirement: A command that holds the store alone answers its reads

While a command holds a drive's store alone, it SHALL answer on `reads.sock` in the store's folder as `boom host` answers: a `hello` with boom's version, its revision and its build, and each `read` from the store's tables. It SHALL refuse every other ask. It SHALL remove the socket before it lets the store go. A command SHALL NOT read through a holder of another version or another revision, and SHALL ask it nothing more.

#### Scenario: A holder refuses a commit

- **WHEN** a command holds the store alone, and a `commit` is asked on its `reads.sock`
- **THEN** the answer is refused, and the store's log holds the same events

#### Scenario: The socket goes with the store

- **WHEN** a command that held the store alone lets the store go
- **THEN** the store's folder holds no `reads.sock`

#### Scenario: A holder of another version

- **WHEN** the process that holds the store answers on `reads.sock` with a `hello` of another version, and `boom show <name> --json` runs
- **THEN** boom asks that process nothing more, waits for the store, and answers once the store is free

#### Scenario: A holder of another revision

- **WHEN** the process that holds the store answers on `reads.sock` with a `hello` of the command's version and another revision, and `boom show <name> --json` runs
- **THEN** boom asks that process nothing more, waits for the store, and answers once the store is free

### Requirement: A command holds no connection to boom host while a person's key signs

Before a person's key signs an act, a command SHALL close its connection to `boom host`, or to the command that holds the store alone, and SHALL let go of a store that it holds alone where no other opening of its thread shares it. Once the key has signed, the command SHALL open the store again as a write opens it, and commit the act at the base that it then reads.

#### Scenario: A command of another version ends boom host while the key signs

- **WHEN** `boom accept` reads through `boom host`, and a command of a newer version asks `boom host` to end while the person's key signs
- **THEN** `boom host` ends while the key signs, the accept exits 0, and its entry counts

#### Scenario: boom host ends idle while the key signs

- **WHEN** `boom accept` reads through `boom host`, and the person's key signs after the idle time of `boom host` has passed
- **THEN** `boom host` ends while the key signs, the accept exits 0, and its entry counts

#### Scenario: A note and a reject while boom host ends

- **WHEN** `boom reject` reads through `boom host`, `boom host` ends while the person's key signs, and `boom note` runs meanwhile
- **THEN** each exits 0, and its entry counts

#### Scenario: A command that holds the store alone lets it go while the key signs

- **WHEN** `boom accept` holds the store alone, with no `boom host`, and another command proposes a claim while the person's key signs
- **THEN** the proposal exits 0 and its entry counts, and the accept exits 0 and its entry counts after it

### Requirement: The files of a drive that no account holds stay on the machine

For a drive that no account holds, whatever its id, `boom host` SHALL send no file of the drive and fetch none, and SHALL make no call to the cloud for it. It SHALL commit the drive's events with no wait on the cloud, each file that they list kept in the drive's own `files.sqlite`.

#### Scenario: A commit to a drive that no account holds

- **WHEN** an account's `host.toml` names the drive `d-1` alone at a cloud that answers, and a commit through `boom host` lists a file for the drive `d-2`
- **THEN** `boom host` makes no call to the cloud, commits the events, and `stores/boom_d-2/files.sqlite` keeps the file

#### Scenario: A drive that no account holds fetches nothing

- **WHEN** an account's `host.toml` names the drive `d-1` alone at a cloud that holds a file, and `boom host` holds the store of the drive `d-2`, whose table `files` lists that file and whose `files.sqlite` does not keep it
- **THEN** `boom host` makes no call to the cloud, and `stores/boom_d-2/files.sqlite` keeps nothing under the file's fingerprint

#### Scenario: A commit to a drive of the host's own host.toml

- **WHEN** the host's own `host.toml` names the drive `d-2` and the origin of a cloud that answers, no account's `host.toml` names `d-2`, and a commit through `boom host` lists a file for `d-2`
- **THEN** `boom host` makes no call to the cloud, and commits the events

### Requirement: Each store lies in the folder that --store names

boom SHALL open the store of each drive in `stores/boom_<drive>/` of the folder that `--store` names, whatever its backend, and a store that an earlier boom made there SHALL open where it lies, with each of its events.

#### Scenario: A store of a drive of the cloud

- **WHEN** an account's `host.toml` names the drive `d-1`, the folder's `stores/` holds no store of `d-1`, and `boom host` opens the store of `d-1`
- **THEN** the store's folder is `stores/boom_d-1/` of the folder that `--store` names, and its backend is the cloud's `/sync`

#### Scenario: A store that an earlier boom made

- **WHEN** `stores/boom_d-1/` of the folder holds a store of 3 entries, and `boom log --drive d-1 --json` runs
- **THEN** it gives the 3 entries, and the folder holds no other store of `d-1`

### Requirement: boom host keeps the newest version that has run

`boom host` SHALL raise the record of the newest version that has run as `boom host`, `resident/newest` in the folder that `--store` names, to its own version when it starts, and never lower it. A `boom host` older than the record, or of no version where a record is there, SHALL start none: it SHALL write why to its log, say it, naming the newer version and the record's file, and exit 3.

#### Scenario: The record rises

- **WHEN** a `boom host` of the version `0.44.0` runs and ends, and then one of the version `0.45.0` starts in the same folder
- **THEN** `resident/newest` names `0.45.0`

#### Scenario: An older boom host starts none

- **WHEN** `resident/newest` names `0.45.0`, and a `boom host` of the version `0.44.0` starts
- **THEN** it exits 3, says that `0.44.0` is older than `0.45.0` and names `resident/newest`, binds no socket, and the record still names `0.45.0`

#### Scenario: A boom host of no version

- **WHEN** `resident/newest` names `0.45.0`, and a `boom host` of no version starts
- **THEN** it exits 3, says that it gives no version and is older than `0.45.0`, and binds no socket

#### Scenario: A boom host of no version where no record is there

- **WHEN** the folder holds no `resident/newest`, and a `boom host` of no version starts
- **THEN** it runs, and the folder holds no `resident/newest`

#### Scenario: A record that a person removes

- **WHEN** `resident/newest` names `0.45.0`, a person removes it, and a `boom host` of the version `0.44.0` starts
- **THEN** it runs, and `resident/newest` names `0.44.0`

### Requirement: A newer command has boom host take over, and an older one uses it as it is

Where `boom host` answers with a version older than the command's, and the command is not older than the newest version that has run, the command SHALL ask it one time to take over, and once it has ended start the new one where the drive syncs. A command older than `boom host`, or of no version, SHALL use it as it is, and ask it nothing that ends it.

#### Scenario: A bolt's prerelease

- **WHEN** a `boom host` of the version `0.45.2` answers, and a boom of the version `0.45.3-pre.2` runs `boom propose`
- **THEN** that `boom host` is asked to take over and ends, and the proposal is committed to the store

#### Scenario: A boom host of no version

- **WHEN** the folder holds no `resident/newest`, a `boom host` of no version answers, and a boom of the version `0.44.0` runs `boom propose`
- **THEN** that `boom host` is asked to take over and ends, and the proposal is committed to the store

#### Scenario: A boom host of the same version and another revision

- **WHEN** a `boom host` of the version `0.44.0` and another revision answers, and a boom of the version `0.44.0` runs `boom propose`
- **THEN** `boom host` is not asked to end or to take over and runs on, and the proposal is committed through it

### Requirement: boom host refuses an ask to end from an older command

`boom host` SHALL refuse an ask to end from a command older than the newest version that has run as it, or of no version, and an ask to take over from a command that is not newer than that version, answering why, and SHALL run on. An ask that names no version SHALL be judged by the version that the `hello` of its connection named.

#### Scenario: An older command asks boom host to end

- **WHEN** a `boom host` of the version `0.45.0` runs, and a command of the version `0.44.0` asks it to end
- **THEN** the answer refuses, naming `0.44.0` and `0.45.0`, and `boom host` runs on

#### Scenario: A command of no version asks boom host to end

- **WHEN** a `boom host` of the version `0.45.0`, or of no version, runs, and a command of no version asks it to end
- **THEN** the answer refuses, saying that a command of no version ends no `boom host`, and `boom host` runs on

#### Scenario: An ask to end that names no version

- **WHEN** a `boom host` of the version `0.45.0` runs, and a command whose `hello` named `0.44.0` asks it to end with an ask that names no version
- **THEN** the answer refuses, naming `0.44.0` and `0.45.0`, and `boom host` runs on

#### Scenario: A take-over by a command of the same version

- **WHEN** a `boom host` of the version `0.45.0` runs, and a command of the version `0.45.0` asks it to take over
- **THEN** the answer refuses, saying that `0.45.0` is not newer than `0.45.0`, and `boom host` runs on

#### Scenario: An older boom's verify

- **WHEN** a `boom host` of the version `0.45.0` holds the store, and `boom verify` of the version `0.44.0` runs
- **THEN** it exits 3 with the words of `boom host`'s refusal, and `boom host` runs on

### Requirement: boom host writes why it ends

Before it exits, `boom host` SHALL write one line to its log naming why it ends: idle for its limit, a take-over with the version that takes over, a command's ask to end with its version and process id, a signal, or an error with its words. A `boom host` that starts where the last run left no such line SHALL write that the last run ended with no line, with its version, its process id and its start.

#### Scenario: A take-over

- **WHEN** a `boom host` of the version `0.44.0` runs, and a command of the version `0.45.0` has it take over
- **THEN** the last line of its log is `ends: 0.45.0 takes over` after its time and `boom host: `

#### Scenario: A command's ask to end

- **WHEN** a `boom host` of the version `0.45.0` runs, and `boom verify` of the version `0.45.0` asks it to end
- **THEN** the last line of its log is `ends: asked to end by 0.45.0, pid <pid>` after its time and `boom host: `, `<pid>` the process id of `boom verify`

#### Scenario: A signal

- **WHEN** `boom host` runs and is sent `SIGTERM`
- **THEN** it exits 0, and the last line of its log is `ends: signal SIGTERM` after its time and `boom host: `

#### Scenario: A run that left no line

- **WHEN** a `boom host` of the version `0.45.0` is killed with `SIGKILL`, and a command starts another in the same folder
- **THEN** the log of the second says that the last run, of `0.45.0`, with the first one's process id and its start, ended with no line

### Requirement: boom host leads a stopped store

Where the tables of a store that `boom host` leads stopped, it SHALL go on with the store's sync, SHALL give with each read the event that stopped them, and SHALL refuse each commit, naming that event. It SHALL write one line to its standard error when a store stops, which names the drive, the entry and the event.

#### Scenario: A read of a stopped store through boom host

- **WHEN** `boom host` leads a store that stopped at entry 3, and `boom query --json` runs
- **THEN** the answer gives `stopped` with entry 3 and its event, as a command that opens the store itself gives it

#### Scenario: A commit to a stopped store through boom host

- **WHEN** `boom host` leads a store that stopped at entry 3, and a program asks it to commit a `v1.Proposed` event
- **THEN** `boom host` refuses, naming entry 3 and its event, and the log holds the same events as before

#### Scenario: One line for one stop

- **WHEN** a store stopped at entry 3, and the sync brings three events more
- **THEN** `boom host` has written one line of the stop, which names the drive, entry 3 and its event, and the log holds the three events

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
