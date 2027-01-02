//! The tests of boom's logic, in its own process: each command runs
//! through `cli::run` on a store in a scratch folder, signing with keys
//! made in software, and starts no process and no git
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). The one
//! network that they touch is `cloud`, a stand-in of the cloud on
//! 127.0.0.1 that runs on threads of the test. The tests that run the
//! built binary, git or a shell are in `tests/`, and take the same
//! support by its path.

mod adr_cases;
mod cloud;
mod support;

mod acts;
mod acts_of_notes;
mod approvals;
mod arrival;
mod attachments;
mod authors;
mod batches;
mod book_rows;
mod changes;
mod claims;
mod command_line;
mod context_map;
mod context_terms;
mod contexts;
mod correlations;
mod decisions;
mod deprecate;
mod edges;
mod elsewhere;
mod events;
mod examples;
mod fetch;
mod fetches;
mod fit;
mod fit_bodies;
mod fit_signed;
mod fold;
mod hooks;
mod hooks_store;
mod host;
mod host_log;
mod images;
mod import;
mod import_ledger;
mod intent_acts;
mod intents;
mod judge_levels;
mod judge_notes;
mod keys;
mod layouts;
mod ledger;
mod lineage;
mod links;
mod log;
mod looks;
mod managed;
mod mcp;
mod member_acts;
mod narratives;
mod never_asked;
mod note_sends;
mod notes;
mod origin_acts;
mod page;
mod page_acts;
mod page_sends;
mod page_touch;
mod parts;
mod persons;
mod pins;
mod plan_words;
mod published;
mod query;
mod relationships;
mod repositories;
mod resident;
mod rounds;
mod rule_words;
mod rules;
mod rules_text;
mod scale;
mod search;
mod send;
mod sends;
mod settled;
mod signatures;
mod slow_sends;
mod stopped;
mod store;
mod supersede;
mod sync;
mod tables;
mod terms;
mod tree;
mod verify;
mod views;
mod wait;
mod wakes;
mod withdraw;
