# Spec Delta

## ADDED Requirements

### Requirement: The view "Waiting on you" gives an elaboration as one batch

The view SHALL give an elaboration's batch with its title, its counts, a link to the page of its correlation id, and one form of its acts, or its commands where the page cannot sign. `elaboration-<id>` SHALL name the batch in the box `pick`, in the field `batch` and in the batch's place. The view SHALL write the id as text, and never as HTML.

#### Scenario: An elaboration of three versions

- **WHEN** the settings name ada's key, three versions of the id `run-a` wait, and `<base>/waiting` is asked for
- **THEN** the view gives one batch, whose form has `batch` `elaboration-run-a` and Accept, Send back and Drop

#### Scenario: An accept of the whole elaboration

- **WHEN** that form sends `act=accept`
- **THEN** ada's key signs one time, and the log gets one `accepted` entry that names the three versions

### Requirement: The page signs no act on a version that its form did not give

The form of an elaboration's batch SHALL give each version that its act takes, as a field `version`. Where the act would take a version that the form did not give, Boom SHALL ask no key and append nothing. It SHALL answer 303 to the batch's place, which SHALL say once that the batch's versions changed, and give the form as it now stands, with the reason that the person typed.

#### Scenario: A version proposed after the page was drawn

- **WHEN** the form of an elaboration's batch gives two versions, its agent then proposes a third, and the form sends `act=accept`
- **THEN** no key is asked, nothing is appended, and the batch says that its versions changed and gives a form with three

### Requirement: The page of a correlation id gives its batch

The page that lists the versions of a correlation id SHALL give, where they wait as an elaboration's batch, the acts of that batch as the view "Waiting on you" gives them. The page of a version in that batch SHALL link there. `boom page --correlation <id>` SHALL open it, SHALL take no claim and no `--view`, and SHALL exit 2 where no version carries the id.

#### Scenario: The page of an elaboration that waits

- **WHEN** an elaboration has an accepted version and two that wait, and ada runs `boom page --correlation <id>`
- **THEN** the page lists the three, each with its status and its link, and gives one form that accepts the two

#### Scenario: An id that no version carries

- **WHEN** ada runs `boom page --correlation run-z`, and no version carries `run-z`
- **THEN** boom exits 2 and names `run-z`

## MODIFIED Requirements

### Requirement: The batches that wait on a person

Boom SHALL compute the batches that wait on a person from the views: an elaboration, two proposed versions or more of one correlation id; a narrative with each proposed version it includes; a revision, a cause with each proposed version that names it and the cause where proposed; or a ruling, each other proposed version alone. Each SHALL have one command. A batch that a closed version refuses SHALL name it and give no command. The oldest SHALL be first.

#### Scenario: The three shapes

- **WHEN** the narrative `boom-end-to-end` includes `status-read-from-events`, proposed, `money-has-currency` names the cause `names-no-plan`, proposed, and `amounts-in-cents` is proposed alone
- **THEN** Boom gives a narrative batch of `boom-end-to-end` and `status-read-from-events`, a revision batch of `names-no-plan` and `money-has-currency`, and a ruling of `amounts-in-cents`

#### Scenario: A version that a narrative includes is no ruling

- **WHEN** `status-read-from-events` is proposed and only the proposed narrative `boom-end-to-end` includes it
- **THEN** Boom gives no ruling of `status-read-from-events`

#### Scenario: An elaboration

- **WHEN** three versions of one correlation id wait, a narrative among them
- **THEN** Boom gives one batch of the three, whose command is `boom accept --correlation <id>`

### Requirement: The view "Waiting on you" gives one command for every batch

Where more than one batch waits, the view SHALL give one command for each batch that Boom does not refuse, in one sign. It SHALL give the heads of the narratives and the rulings in the order of the batches, then `--cause` with the head of each revision, then `--correlation` with the id of each elaboration. It SHALL say that `boom accept --waiting` lists the batches. `boom accept --waiting` SHALL give the same command, as `command`.

#### Scenario: Three batches in one command

- **WHEN** a narrative batch, a revision and a ruling wait, and `<base>/waiting` is asked for
- **THEN** the view gives `boom accept <narrative>@<v> <ruling>@<v> --cause <cause>@<v>`, and `boom accept --waiting --json` gives it as `command`
