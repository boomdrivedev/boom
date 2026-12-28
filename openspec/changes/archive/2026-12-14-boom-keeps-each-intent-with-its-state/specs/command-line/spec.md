# Spec Delta

## ADDED Requirements

### Requirement: The commands of an intent

Besides the commands that the command line lists, Boom SHALL offer `intent propose`, `intent yes`, `intent drop`, `intent split`, `intent done`, `intent reopen` and `intent cancel`, which write an intent's version or an act on one, `intent show`, which gives one intent, `intent acts`, which reads the intent acts after a position, and `intents`, which lists the intents. Each SHALL take `--json`, and each SHALL be a thin command line over the library's engine.

#### Scenario: An intent's version answered as JSON

- **WHEN** `boom intent propose checkout-in-under-a-minute "<subject>" --provenance run-1 --store <path> --json` runs
- **THEN** standard output is one JSON object whose format is `boom-intent-act/1`, with the version under `version`, and boom exits 0

#### Scenario: The intents answered as JSON

- **WHEN** `boom intents --store <path> --json` runs
- **THEN** standard output is one JSON object whose format is `boom-intents/1`, with `intents`, and boom exits 0

#### Scenario: One intent answered as JSON

- **WHEN** `boom intent show checkout-in-under-a-minute --store <path> --json` runs on a store that holds that intent
- **THEN** standard output is one JSON object whose format is `boom-intent/1`, with `state`, `versions`, `acts` and `claims`, and boom exits 0

#### Scenario: The intent acts answered as JSON

- **WHEN** `boom intent acts --after 0 --store <path> --json` runs
- **THEN** standard output is one JSON object whose format is `boom-intent-acts/1`, with `acts` and `head`, and boom exits 0
