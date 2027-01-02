//! `boom mcp`: boom's commands served to an agent's program as tools
//! over the Model Context Protocol, none of them a person's act
//! (boom-mcp-serves-an-agent-the-commands-it-may-run-and-none-a-person-must-sign).

use super::support;

use serde_json::{json, Value};
use support::{initialize, request, text, Place};

#[test]
fn initialized() {
    let place = Place::new();
    let answers = place.mcp(&[
        initialize(1),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        request(2, "ping", json!({})),
    ]);
    assert_eq!(answers.len(), 2, "{answers:?}");
    let first = &answers[0];
    assert_eq!(first["jsonrpc"], "2.0");
    assert_eq!(first["id"], 1);
    assert_eq!(first["result"]["protocolVersion"], "2025-06-18");
    assert_eq!(first["result"]["capabilities"]["tools"], json!({}));
    assert_eq!(first["result"]["serverInfo"]["name"], "boom");
    assert_eq!(
        first["result"]["serverInfo"]["version"],
        boom::version::word()
    );
    assert_eq!(answers[1]["id"], 2);
    assert_eq!(answers[1]["result"], json!({}));
}

#[test]
fn a_line_that_is_not_json() {
    let place = Place::new();
    let answers = place.mcp_lines(
        place.dir.path(),
        &[
            "this is not json".to_owned(),
            request(1, "ping", json!({})).to_string(),
        ],
    );
    assert_eq!(answers.len(), 2, "{answers:?}");
    assert_eq!(answers[0]["error"]["code"], -32700, "{answers:?}");
    assert_eq!(answers[0]["id"], Value::Null, "{answers:?}");
    assert_eq!(answers[1]["id"], 1);
    assert_eq!(answers[1]["result"], json!({}));
}

#[test]
fn a_method_it_does_not_serve() {
    let place = Place::new();
    let answers = place.mcp(&[request(1, "resources/list", json!({}))]);
    assert_eq!(answers.len(), 1, "{answers:?}");
    assert_eq!(answers[0]["id"], 1);
    assert_eq!(answers[0]["error"]["code"], -32601, "{answers:?}");
    let message = answers[0]["error"]["message"].as_str().unwrap();
    assert!(message.contains("resources/list"), "{message}");
}

#[test]
fn asked_for_one_json_object() {
    let place = Place::new();
    let outcome = place.run(&["mcp", "--json"]);
    assert_eq!(outcome.code, 2, "{outcome:?}");
    assert_eq!(outcome.stdout.lines().count(), 1, "{outcome:?}");
    let answer: Value = serde_json::from_str(&outcome.stdout).unwrap();
    assert_eq!(answer["format"], "boom-refused/1");
    let reason = answer["refused"]["reason"].as_str().unwrap();
    assert!(
        reason.contains("boom mcp answers in the protocol's messages"),
        "{reason}"
    );
}

/// The tools `tools/list` gives.
fn tools(place: &Place) -> Vec<Value> {
    let answers = place.mcp(&[initialize(1), request(2, "tools/list", json!({}))]);
    answers[1]["result"]["tools"].as_array().unwrap().clone()
}

/// The tool `name` among `tools`.
fn tool<'a>(tools: &'a [Value], name: &str) -> &'a Value {
    tools
        .iter()
        .find(|tool| tool["name"] == name)
        .unwrap_or_else(|| panic!("no tool {name}"))
}

/// A tool's arguments, sorted, and the ones it requires, sorted.
fn arguments(tool: &Value) -> (Vec<String>, Vec<String>) {
    let mut taken: Vec<String> = tool["inputSchema"]["properties"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    taken.sort();
    let mut required: Vec<String> = tool["inputSchema"]["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap().to_owned())
        .collect();
    required.sort();
    (taken, required)
}

fn properties_of(tool: &Value) -> &Value {
    &tool["inputSchema"]["properties"]
}

fn names(names: &[&str]) -> Vec<String> {
    let mut names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
    names.sort();
    names
}

#[test]
fn the_tools_listed() {
    let place = Place::new();
    let tools = tools(&place);
    let mut listed: Vec<&str> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    listed.sort_unstable();
    assert_eq!(
        listed,
        [
            "import_adr",
            "import_rules",
            "intent_propose",
            "intent_show",
            "intents",
            "lineage",
            "log",
            "outline",
            "propose",
            "query",
            "record_change",
            "rules",
            "search",
            "show"
        ]
    );
    for tool in &tools {
        assert!(!tool["description"].as_str().unwrap().is_empty(), "{tool}");
        assert_eq!(tool["inputSchema"]["type"], "object", "{tool}");
        assert_eq!(tool["inputSchema"]["additionalProperties"], false, "{tool}");
    }
}

/// No tool is a person's act: none is named for one, and none takes a
/// `key`.
#[test]
fn no_persons_act_listed() {
    let place = Place::new();
    for tool in tools(&place) {
        let name = tool["name"].as_str().unwrap();
        assert!(
            ![
                "init",
                "register",
                "key_add",
                "key_remove",
                "accept",
                "reject",
                "deprecate",
                "mcp"
            ]
            .contains(&name),
            "{name}"
        );
        assert!(
            tool["inputSchema"]["properties"].get("key").is_none(),
            "{tool}"
        );
    }
}

#[test]
fn a_tools_arguments_are_its_commands() {
    let place = Place::new();
    let tools = tools(&place);
    let propose = tool(&tools, "propose");
    assert_eq!(
        arguments(propose),
        (
            names(&[
                "kind",
                "name",
                "statement",
                "amends",
                "body",
                "provenance",
                "repositories",
                "contexts",
                "system",
                "replaces",
                "source",
                "changes",
                "origin",
                "paths",
                "testing_tier",
                "planning_tier",
                "includes",
                "answers",
                "view",
                "narratives",
                "cause",
                "intents",
                "no_intent",
                "pattern",
                "between",
                "upstream",
                "downstream",
                "upstream_roles",
                "downstream_roles",
                "terms",
                "supersedes"
            ]),
            names(&["kind", "name", "statement"])
        )
    );
    for edge in [
        "source",
        "changes",
        "origin",
        "contexts",
        "paths",
        "includes",
        "answers",
        "narratives",
        "intents",
        "between",
        "upstream_roles",
        "downstream_roles",
        "terms",
        "supersedes",
    ] {
        assert_eq!(properties_of(propose)[edge]["type"], "array", "{edge}");
        assert_eq!(
            properties_of(propose)[edge]["items"]["type"],
            "string",
            "{edge}"
        );
    }
    let properties = &propose["inputSchema"]["properties"];
    assert_eq!(
        properties["kind"]["enum"],
        json!([
            "invariant",
            "decision",
            "assumption",
            "term",
            "context",
            "narrative",
            "outline",
            "relationship"
        ])
    );
    assert_eq!(
        properties["testing_tier"]["enum"],
        json!(["low", "standard", "critical"])
    );
    assert_eq!(
        properties["planning_tier"]["enum"],
        json!(["none", "auto", "manual"])
    );
    assert_eq!(properties["replaces"]["type"], "array");
    assert_eq!(properties["replaces"]["items"]["type"], "string");
    assert_eq!(properties["repositories"]["type"], "array");
    assert_eq!(properties["repositories"]["items"]["type"], "string");
    assert_eq!(
        properties.get("scenarios"),
        None,
        "a claim takes no scenarios"
    );
    assert_eq!(properties["system"]["type"], "boolean");
    assert_eq!(properties["no_intent"]["type"], "boolean");
    assert_eq!(properties["statement"]["type"], "string");
    assert_eq!(
        arguments(tool(&tools, "show")),
        (
            names(&["target", "repository", "artifact", "paragraphs"]),
            vec![]
        )
    );
    assert_eq!(arguments(tool(&tools, "log")), (vec![], vec![]));
    let query = tool(&tools, "query");
    assert_eq!(
        arguments(query),
        (
            names(&[
                "repository",
                "if_declared",
                "paths",
                "elaboration",
                "correlation",
                "after"
            ]),
            vec![]
        )
    );
    assert_eq!(
        query["inputSchema"]["properties"]["elaboration"]["type"],
        "string"
    );
    for argument in ["correlation", "after"] {
        assert_eq!(
            query["inputSchema"]["properties"][argument]["type"], "string",
            "{argument}"
        );
    }
    assert_eq!(query["inputSchema"]["properties"]["paths"]["type"], "array");
    assert_eq!(
        query["inputSchema"]["properties"]["paths"]["items"]["type"],
        "string"
    );
    assert_eq!(
        query["inputSchema"]["properties"]["if_declared"]["type"],
        "boolean"
    );
    assert_eq!(
        arguments(tool(&tools, "rules")),
        (names(&["repository"]), vec![])
    );
    assert_eq!(
        arguments(tool(&tools, "outline")),
        (names(&["repository"]), vec![])
    );
    let search = tool(&tools, "search");
    assert_eq!(
        arguments(search),
        (
            names(&["words", "proposed", "repository", "all", "limit"]),
            names(&[])
        )
    );
    let properties = &search["inputSchema"]["properties"];
    assert_eq!(properties["words"]["type"], "array");
    assert_eq!(properties["words"]["items"]["type"], "string");
    assert_eq!(properties["all"]["type"], "boolean");
    assert_eq!(properties["limit"]["type"], "string");
    let import = ["repository", "drafts", "provenance", "dry_run"];
    for (name, path) in [("import_adr", "dir"), ("import_rules", "page")] {
        let mut taken = import.to_vec();
        taken.push(path);
        assert_eq!(
            arguments(tool(&tools, name)),
            (names(&taken), names(&[path])),
            "{name}"
        );
    }
    assert_eq!(
        arguments(tool(&tools, "intent_propose")),
        (
            names(&["name", "subject", "amends", "body", "provenance"]),
            names(&["name", "subject"])
        )
    );
    let intents = tool(&tools, "intents");
    assert_eq!(arguments(intents), (names(&["state"]), vec![]));
    assert_eq!(properties_of(intents)["state"]["type"], "array");
    assert_eq!(properties_of(intents)["state"]["items"]["type"], "string");
    assert_eq!(
        arguments(tool(&tools, "intent_show")),
        (names(&["name"]), names(&["name"]))
    );
    for tool in &tools {
        let name = tool["name"].as_str().unwrap();
        assert_eq!(
            tool["annotations"]["readOnlyHint"],
            [
                "show",
                "log",
                "lineage",
                "query",
                "rules",
                "outline",
                "search",
                "intents",
                "intent_show"
            ]
            .contains(&name),
            "{name}"
        );
    }
}

/// The arguments of `propose` for a first version of
/// `money-has-currency`.
fn a_proposal() -> Value {
    json!({
        "kind": "invariant",
        "name": "money-has-currency",
        "statement": "Every amount names its currency.",
        "provenance": "run-1",
    })
}

#[test]
fn a_proposal_through_its_tool() {
    let place = Place::new();
    place.made();
    let before = place.log().len();
    let result = place.call(
        "propose",
        json!({
            "kind": "invariant",
            "name": "money-has-currency",
            "statement": "Every amount names its currency.",
            "repositories": ["shop"],
            "provenance": "run-1",
        }),
    );
    assert_eq!(result["isError"], false, "{result}");
    let answer = text(&result);
    assert_eq!(answer["format"], "boom-propose/2", "{answer}");
    assert_eq!(answer["claim"], "money-has-currency");
    assert_eq!(answer["version"].as_str().unwrap().len(), 12, "{answer}");
    assert_eq!(answer["repositories"], json!(["shop"]));
    let log = place.log();
    assert_eq!(log.len(), before + 1);
    let entry = log.last().unwrap();
    assert_eq!(entry["act"], "proposed");
    assert_eq!(entry["actor"], json!({"agent": {"provenance": "run-1"}}));
    assert_eq!(entry["signature"], Value::Null);
}

/// The tool's answer says which intents a next version serves and where
/// they came from, and that a version serves none.
#[test]
fn a_next_versions_intents_through_the_tool() {
    let place = Place::new();
    let ada = place.made();
    let intent = place.json(&[
        "intent",
        "propose",
        "money-is-clear",
        "Each buyer reads what they pay.",
        "--key",
        &ada,
    ]);
    let named = format!("money-is-clear@{}", intent["version"].as_str().unwrap());
    let mut first = a_proposal();
    first["intents"] = json!(["money-is-clear"]);
    let first = text(&place.call("propose", first));
    let base = first["version"].as_str().unwrap();
    let mut next = a_proposal();
    next["amends"] = json!(base);
    next["statement"] = json!("Every amount names its currency by its code.");
    let mut none = next.clone();
    let answer = text(&place.call("propose", next));
    assert_eq!(answer["intents"], json!([named]), "{answer}");
    assert_eq!(answer["intents_from"], "base");
    assert_eq!(
        answer["serves"],
        json!([format!(
            "intent: {named}, carried over from money-has-currency@{base}, which serves {named}"
        )])
    );
    none["amends"] = answer["version"].clone();
    none["no_intent"] = json!(true);
    let answer = text(&place.call("propose", none));
    assert_eq!(answer["intents"], json!([]), "{answer}");
    assert_eq!(
        answer["serves"],
        json!(["it serves no intent: the proposal says so"])
    );
}

#[test]
fn the_mcp_tool_warns_too() {
    let place = Place::new();
    place.made();
    let result = place.call(
        "propose",
        json!({
            "kind": "invariant",
            "name": "money-has-currency",
            "statement": "The roadmap gives every amount its currency.",
            "provenance": "run-1",
        }),
    );
    assert_eq!(result["isError"], false, "{result}");
    let answer = text(&result);
    assert_eq!(answer["format"], "boom-propose/2", "{answer}");
    assert_eq!(
        answer["plan_words"],
        json!([{"word": "roadmap", "in": "statement", "line": null}])
    );
}

#[test]
fn the_commands_own_answer() {
    let place = Place::new();
    let ada = place.made();
    let proposed = place.json(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--repository",
        "shop",
        "--provenance",
        "run-1",
    ]);
    let version = proposed["version"].as_str().unwrap();
    place.accepted("money-has-currency", version, &ada);
    let result = place.call("query", json!({"repository": "shop"}));
    assert_eq!(result["isError"], false, "{result}");
    let command = place.run(&["query", "--repository", "shop", "--json"]);
    assert_eq!(command.code, 0, "{command:?}");
    assert_eq!(result["content"][0]["text"], command.stdout.trim());
    assert_eq!(text(&result)["claims"][0]["name"], "money-has-currency");
}

#[test]
fn the_rules_through_their_tool() {
    let place = Place::new();
    let ada = place.made();
    let mut proposal = a_proposal();
    proposal["repositories"] = json!(["shop"]);
    let proposed = text(&place.call("propose", proposal));
    let name = proposed["claim"].as_str().unwrap();
    place.accepted(name, proposed["version"].as_str().unwrap(), &ada);
    let result = place.call("rules", json!({"repository": "shop"}));
    assert_eq!(result["isError"], false, "{result}");
    let command = place.run(&["rules", "--repository", "shop", "--json"]);
    assert_eq!(result["content"][0]["text"], command.stdout.trim());
    assert_eq!(text(&result)["rules"][0]["name"], name);
}

#[test]
fn a_search_through_its_tool() {
    let place = Place::new();
    let ada = place.made();
    let proposed = place.json(&[
        "propose",
        "invariant",
        "money-has-currency",
        "Every amount names its currency.",
        "--repository",
        "shop",
        "--provenance",
        "run-1",
    ]);
    let version = proposed["version"].as_str().unwrap();
    place.accepted("money-has-currency", version, &ada);
    let result = place.call(
        "search",
        json!({"words": ["currency"], "repository": "shop"}),
    );
    assert_eq!(result["isError"], false, "{result}");
    let command = place.run(&["search", "currency", "--repository", "shop", "--json"]);
    assert_eq!(command.code, 0, "{command:?}");
    assert_eq!(result["content"][0]["text"], command.stdout.trim());
    let answer = text(&result);
    assert_eq!(answer["format"], "boom-search/2", "{answer}");
    assert_eq!(answer["claims"][0]["name"], "money-has-currency");
    assert_eq!(answer["claims"][0]["version"], version);
}

#[test]
fn a_refusal_is_an_error() {
    let place = Place::new();
    place.made();
    let before = place.log();
    let mut arguments = a_proposal();
    arguments.as_object_mut().unwrap().remove("provenance");
    let result = place.call("propose", arguments);
    assert_eq!(result["isError"], true, "{result}");
    let answer = text(&result);
    assert_eq!(answer["format"], "boom-refused/1", "{answer}");
    let reason = answer["refused"]["reason"].as_str().unwrap();
    assert!(
        reason.contains("an agent's proposal names its provenance"),
        "{reason}"
    );
    assert_eq!(place.log(), before);
}

#[test]
fn not_run_is_an_error() {
    let place = Place::new();
    let result = place.call("show", json!({"target": "money-has-currency"}));
    assert_eq!(result["isError"], true, "{result}");
    let answer = text(&result);
    assert_eq!(answer["format"], "boom-not-run/1", "{answer}");
    let reason = answer["not_run"]["reason"].as_str().unwrap();
    assert!(reason.contains("no store at"), "{reason}");
    assert!(!place.store.exists(), "no store is made");
}

#[test]
fn words_beginning_with_a_hyphen() {
    let place = Place::new();
    place.made();
    let result = place.call(
        "propose",
        json!({
            "kind": "invariant",
            "name": "no-negative-zero",
            "statement": "-0 is never an amount.",
            "provenance": "--run-1",
        }),
    );
    assert_eq!(result["isError"], false, "{result}");
    let version = text(&result)["version"].as_str().unwrap().to_owned();
    let shown = place.show(&format!("no-negative-zero@{version}"));
    assert_eq!(shown["statement"], "-0 is never an amount.");
    assert_eq!(
        shown["proposer"],
        json!({"agent": {"provenance": "--run-1"}})
    );
}

#[test]
fn the_working_folders_repository() {
    let place = Place::new();
    let ada = place.made();
    let repo = place.repository("shop-repo", Some(support::SHOP_REMOTE));
    place.repo_added(&ada, "shop", support::SHOP_REMOTE);
    let result = place.call_in(&repo, "query", json!({}));
    assert_eq!(result["isError"], false, "{result}");
    let answer = text(&result);
    assert_eq!(answer["format"], "boom-query/3", "{answer}");
    assert_eq!(answer["repository"], "shop");
}

/// The result's refusal's reason, asserting it is an error holding a
/// `boom-refused/1` object.
fn refusal(result: &Value) -> String {
    assert_eq!(result["isError"], true, "{result}");
    let answer = text(result);
    assert_eq!(answer["format"], "boom-refused/1", "{answer}");
    answer["refused"]["reason"].as_str().unwrap().to_owned()
}

#[test]
fn a_store_given() {
    let place = Place::new();
    place.made();
    let other = place.dir.path().join("other.sqlite");
    let result = place.call(
        "show",
        json!({"target": "money-has-currency", "store": support::path_arg(&other)}),
    );
    let reason = refusal(&result);
    assert!(reason.contains("argument store"), "{reason}");
    assert!(!other.exists(), "the other file is not opened");
}

#[test]
fn a_value_of_another_type() {
    let place = Place::new();
    place.made();
    let before = place.log();
    let mut arguments = a_proposal();
    arguments["repositories"] = json!("shop");
    let reason = refusal(&place.call("propose", arguments));
    assert!(reason.contains("repositories"), "{reason}");
    assert_eq!(place.log(), before);
}

#[test]
fn a_misspelled_switch() {
    let place = Place::new();
    place.made();
    let dir = place.folder(
        "adr",
        &[(
            "0001-amounts-in-cents.md",
            "---\nstatus: accepted\ndate: 2026-01-04\n---\n\n# Amounts are kept in cents\n\nEvery amount is an integer of cents.\n",
        )],
    );
    let drafts = place.file(
        "drafts.json",
        &json!({
            "format": "boom-import-drafts/2",
            "records": {"0001-amounts-in-cents.md": {}},
        })
        .to_string(),
    );
    let mut arguments = json!({
        "dir": dir,
        "repository": "shop",
        "drafts": drafts,
        "provenance": "run-1",
        "dryrun": true,
    });
    let before = place.log();
    let reason = refusal(&place.call("import_adr", arguments.clone()));
    assert!(reason.contains("dryrun"), "{reason}");
    assert_eq!(place.log(), before);
    // The same call without the misspelled switch imports for real.
    arguments.as_object_mut().unwrap().remove("dryrun");
    let result = place.call("import_adr", arguments);
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(place.log().len(), before.len() + 1);
}

#[test]
fn a_key_given_to_propose() {
    let place = Place::new();
    let ada = place.made();
    let signatures = place.keys.signatures();
    let before = place.log();
    let mut arguments = a_proposal();
    arguments.as_object_mut().unwrap().remove("provenance");
    arguments["key"] = json!(ada);
    let reason = refusal(&place.call("propose", arguments));
    assert!(reason.contains("argument key"), "{reason}");
    assert_eq!(place.keys.signatures(), signatures, "a key signed");
    assert_eq!(place.log(), before);
}

/// No tool takes a person's name, and says that the key gives it.
#[test]
fn a_person_given_to_propose() {
    let place = Place::new();
    place.made();
    let before = place.log();
    let mut arguments = a_proposal();
    arguments["person"] = json!("ada");
    let reason = refusal(&place.call("propose", arguments));
    assert!(
        reason.contains("takes no argument person: the key that signs an act says who signs it"),
        "{reason}"
    );
    assert_eq!(place.log(), before);
}

#[test]
fn an_accept_asked_of_the_server() {
    let place = Place::new();
    place.made();
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    let target = format!("money-has-currency@{version}");
    let answers = place.mcp(&[
        initialize(1),
        request(
            2,
            "tools/call",
            json!({"name": "accept", "arguments": {"targets": [target]}}),
        ),
    ]);
    assert_eq!(answers.len(), 2, "{answers:?}");
    assert_eq!(answers[1]["id"], 2);
    assert_eq!(answers[1]["error"]["code"], -32602, "{answers:?}");
    let message = answers[1]["error"]["message"].as_str().unwrap();
    assert!(message.contains("accept"), "{message}");
    assert_eq!(place.status("money-has-currency", &version), "proposed");
}

#[test]
fn the_instructions() {
    let place = Place::new();
    let answers = place.mcp(&[initialize(1)]);
    let instructions = answers[0]["result"]["instructions"].as_str().unwrap();
    assert!(instructions.contains("boom accept"), "{instructions}");
    assert!(instructions.contains("boom reject"), "{instructions}");
    assert!(
        instructions.contains("in their own terminal"),
        "{instructions}"
    );
}

/// The arguments the command line takes for [`a_proposal`].
const PROPOSE: [&str; 6] = [
    "propose",
    "invariant",
    "money-has-currency",
    "Every amount names its currency.",
    "--provenance",
    "run-1",
];

#[test]
fn a_proposals_accept() {
    let by_json = Place::new();
    by_json.made();
    let answer = by_json.json(&PROPOSE);
    let version = answer["version"].as_str().unwrap().to_owned();
    let accept = format!("boom accept money-has-currency@{version} --key <key>");
    assert_eq!(answer["status"], "proposed");
    assert_eq!(answer["accept"], accept.as_str());

    let by_words = Place::new();
    by_words.made();
    let outcome = by_words.run(&PROPOSE);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert!(
        outcome
            .stdout
            .contains(&format!("\na person accepts it with: {accept}\n")),
        "{outcome:?}"
    );

    let by_tool = Place::new();
    by_tool.made();
    let result = by_tool.call("propose", a_proposal());
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(text(&result)["accept"], accept.as_str());
}

#[test]
fn a_version_that_stands() {
    let place = Place::new();
    let ada = place.made();
    let version = place.json(&PROPOSE)["version"].as_str().unwrap().to_owned();
    place.accepted("money-has-currency", &version, &ada);
    let result = place.call("propose", a_proposal());
    assert_eq!(result["isError"], false, "{result}");
    let answer = text(&result);
    assert_eq!(answer["version"], version.as_str());
    assert_eq!(answer["status"], "accepted", "{answer}");
    assert_eq!(answer["accept"], Value::Null, "{answer}");
    let outcome = place.run(&PROPOSE);
    assert_eq!(outcome.code, 0, "{outcome:?}");
    assert!(
        !outcome.stdout.contains("a person accepts it with"),
        "{outcome:?}"
    );
}

#[test]
fn a_claim_proposed_with_its_edges_through_its_tool() {
    let place = Place::new();
    let ada = place.made();
    let resident = place.proposed(
        "flume-has-a-resident",
        "flume has one resident on each host.",
    );
    place.accepted("flume-has-a-resident", &resident, &ada);
    let commit = "0123456789abcdef0123456789abcdef01234567";
    let reference = format!("git:sluice@{commit}:design/overview.svg");
    let result = place.call(
        "propose",
        json!({
            "kind": "invariant",
            "name": "the-runner-serves-a-socket",
            "statement": "The runner serves a socket.",
            "source": ["flume-has-a-resident"],
            "origin": [reference],
            "provenance": "run-1",
        }),
    );
    assert_eq!(result["isError"], false, "{result}");
    let answer = text(&result);
    assert_eq!(
        answer["source"],
        json!([format!("flume-has-a-resident@{resident}")])
    );
    assert_eq!(answer["origin"][0]["reference"], reference);
    let signed: Value =
        serde_json::from_str(place.log().last().unwrap()["signed"].as_str().unwrap()).unwrap();
    assert_eq!(
        signed["claim"]["source"],
        json!([format!("flume-has-a-resident@{resident}")])
    );
    assert_eq!(signed["claim"]["origin"][0]["git"]["commit"], commit);
}

#[test]
fn an_artifact_read_through_its_tool() {
    let place = Place::new();
    place.made();
    let mockup = place.file("mockup.svg", "<svg/>\n");
    let answer = place.json(&[
        "propose",
        "invariant",
        "status-on-a-socket",
        "Status is read from a socket.",
        "--origin",
        &mockup,
        "--provenance",
        "run-1",
    ]);
    let fingerprint = answer["origin"][0]["fingerprint"].as_str().unwrap();
    let result = place.call("show", json!({"artifact": fingerprint}));
    assert_eq!(result["isError"], false, "{result}");
    let shown = text(&result);
    assert_eq!(shown["name"], "mockup.svg");
    assert_eq!(shown["text"], "<svg/>\n");
    let result = place.call(
        "show",
        json!({"target": "status-on-a-socket", "artifact": fingerprint}),
    );
    assert_eq!(result["isError"], true, "{result}");
    assert!(
        text(&result)["refused"]["reason"]
            .as_str()
            .unwrap()
            .contains("boom show takes a target or an artifact, and not both"),
        "{result}"
    );
}

#[test]
fn a_note_asked_of_the_server() {
    let place = Place::new();
    place.made_by("chuck");
    let version = place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        support::NARRATIVE,
        &[],
    )["version"]
        .as_str()
        .unwrap()
        .to_owned();
    let before = place.log();
    let answers = place.mcp(&[
        initialize(1),
        request(
            2,
            "tools/call",
            json!({"name": "note", "arguments": {
                "target": format!("boom-end-to-end@{version}"),
                "paragraph": "1",
                "words": "A word.",
            }}),
        ),
    ]);
    assert_eq!(answers[1]["error"]["code"], -32602, "{answers:?}");
    let message = answers[1]["error"]["message"].as_str().unwrap();
    assert!(message.contains("no tool is named note"), "{message}");
    assert!(message.contains("no key signs it"), "{message}");
    assert_eq!(place.log(), before);
}

#[test]
fn a_send_asked_of_the_server() {
    let place = Place::new();
    let chuck = place.made_by("chuck");
    let version = place.proposed("money-has-currency", "Every amount names its currency.");
    place.accepted("money-has-currency", &version, &chuck);
    place.noted(
        &format!("money-has-currency@{version}"),
        0,
        "Which currency?",
    );
    let before = place.log();
    let answers = place.mcp(&[
        initialize(1),
        request(2, "tools/call", json!({"name": "send", "arguments": {}})),
    ]);
    assert_eq!(answers[1]["error"]["code"], -32602, "{answers:?}");
    let message = answers[1]["error"]["message"].as_str().unwrap();
    assert!(message.contains("no tool is named send"), "{message}");
    assert!(message.contains("boom send"), "{message}");
    assert_eq!(place.log(), before);
}

#[test]
fn the_instructions_name_the_send() {
    let place = Place::new();
    let answers = place.mcp(&[initialize(1)]);
    let instructions = answers[0]["result"]["instructions"].as_str().unwrap();
    assert!(
        instructions.contains("Only a person sends their notes"),
        "{instructions}"
    );
    assert!(instructions.contains("boom send"), "{instructions}");
}

#[test]
fn the_instructions_name_the_note() {
    let place = Place::new();
    let answers = place.mcp(&[initialize(1)]);
    let instructions = answers[0]["result"]["instructions"].as_str().unwrap();
    assert!(
        instructions.contains("Only a person writes a note"),
        "{instructions}"
    );
    assert!(instructions.contains("boom page"), "{instructions}");
    assert!(instructions.contains("boom note"), "{instructions}");
    assert!(
        instructions.contains("no key signs it: the send back that a person signs names it"),
        "{instructions}"
    );
}

#[test]
fn an_outline_proposed_through_its_tool() {
    let place = Place::new();
    place.made();
    place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        support::NARRATIVE,
        &[],
    );
    let result = place.call(
        "propose",
        json!({
            "kind": "outline",
            "name": "boomdrive-design-book",
            "statement": "The design book of Boomdrive",
            "view": "book",
            "narratives": ["boom-end-to-end"],
            "provenance": "run-1",
        }),
    );
    assert_eq!(result["isError"], false, "{result}");
    let answer = text(&result);
    assert_eq!(answer["kind"], "outline");
    assert_eq!(answer["status"], "proposed");
    let last = place.log().pop().unwrap();
    assert_eq!(last["act"], "proposed");
    let signed: Value = serde_json::from_str(last["signed"].as_str().unwrap()).unwrap();
    assert_eq!(signed["claim"]["kind"], "outline");
    let held = signed["claim"]["narratives"][0].as_str().unwrap();
    assert!(held.starts_with("boom-end-to-end@"), "{held}");
}

#[test]
fn a_relationship_proposed_through_its_tool() {
    let place = Place::new();
    super::relationships::two_contexts(&place);
    let result = place.call(
        "propose",
        json!({
            "kind": "relationship",
            "name": "checkout-conforms-to-catalog",
            "statement": "Checkout takes the words of the catalog as they are.",
            "pattern": "conformist",
            "upstream": "catalog",
            "downstream": "checkout",
            "provenance": "run-1",
        }),
    );
    assert_eq!(result["isError"], false, "{result}");
    let last = place.log().pop().unwrap();
    assert_eq!(last["act"], "proposed");
    let claim = &place.last_signed()["claim"];
    assert_eq!(claim["kind"], "relationship");
    for (side, name) in [("upstream", "catalog@"), ("downstream", "checkout@")] {
        let context = claim["relationship"][side]["context"].as_str().unwrap();
        assert!(context.starts_with(name), "{context}");
    }
}

#[test]
fn the_open_notes_of_an_elaboration_through_its_tool() {
    let place = Place::new();
    place.made_by("chuck");
    let narrative = place.narrative(
        "boom-end-to-end",
        "Boom, end to end",
        support::NARRATIVE,
        &["--origin", "elaboration:boom/the-design-book"],
    );
    let version = narrative["version"].as_str().unwrap();
    place.noted(
        &format!("boom-end-to-end@{version}"),
        3,
        "Say what a drive is.",
    );
    let result = place.call("query", json!({"elaboration": "boom/the-design-book"}));
    assert_eq!(result["isError"], false, "{result}");
    let command = place.run(&["query", "--elaboration", "boom/the-design-book", "--json"]);
    assert_eq!(command.code, 0, "{command:?}");
    assert_eq!(result["content"][0]["text"], command.stdout.trim());
    assert_eq!(text(&result)["notes"][0]["claim"], "boom-end-to-end");
}

/// Each tool is one of boom's commands, and boom host and boom import
/// ledger are none: a call of either is refused by name.
#[test]
fn host_and_import_ledger_are_absent() {
    let place = Place::new();
    place.made();
    for name in ["host", "import_ledger"] {
        let answers = place.mcp(&[
            initialize(1),
            request(2, "tools/call", json!({"name": name, "arguments": {}})),
        ]);
        assert_eq!(answers[1]["error"]["code"], -32602, "{answers:?}");
        let message = answers[1]["error"]["message"].as_str().unwrap();
        assert!(
            message.contains(&format!("no tool is named {name}")),
            "{message}"
        );
        assert!(message.contains("boom mcp serves no"), "{message}");
    }
    let listed = tools(&place);
    assert!(listed
        .iter()
        .all(|tool| tool["name"] != "host" && tool["name"] != "import_ledger"));
}

/// A tool refuses a drive given as an argument, and opens no store of it.
#[test]
fn a_drive_given() {
    let place = Place::new();
    place.made();
    let result = place.call("query", json!({"repository": "shop", "drive": "another"}));
    let reason = refusal(&result);
    assert!(reason.contains("argument drive"), "{reason}");
    assert!(!place.store.join("stores/boom_another").exists());
}

#[test]
fn a_keys_add_asked_of_the_server() {
    let place = Place::new();
    let ada = place.made();
    place.registered(&ada, "bo", 2);
    let passkey = place.passkey("bo-passkey", 4);
    let before = place.log();
    let answers = place.mcp(&[
        initialize(1),
        request(
            2,
            "tools/call",
            json!({"name": "key_add", "arguments": {
                "person": "bo",
                "public_key_file": format!("{passkey}.pub"),
            }}),
        ),
    ]);
    assert_eq!(answers[1]["error"]["code"], -32602, "{answers:?}");
    let message = answers[1]["error"]["message"].as_str().unwrap();
    assert!(message.contains("no tool is named key_add"), "{message}");
    assert!(
        message.contains("adding a key to a person is an owner's act"),
        "{message}"
    );
    assert_eq!(place.log(), before);
}

// The intents through the server

/// Each command of boom is served or named absent, and the person's acts
/// on an intent and `intent acts` are named absent: a call of each is
/// refused by name, saying why.
#[test]
fn each_command_served_or_absent() {
    let place = Place::new();
    place.made();
    for words in [
        "terms check",
        "approve",
        "append",
        "host",
        "import ledger",
        "intent accept",
        "intent reject",
        "intent split",
        "intent done",
        "intent reopen",
        "intent cancel",
        "intent acts",
    ] {
        assert!(
            crate::mcp::ABSENT
                .iter()
                .any(|(absent, _)| *absent == words),
            "{words} is not named absent"
        );
        assert!(!crate::mcp::SERVED.contains(&words), "{words} is served");
    }
    for words in ["intent propose", "intents", "intent show"] {
        assert!(crate::mcp::SERVED.contains(&words), "{words} is not served");
    }
    let listed = tools(&place);
    for name in [
        "intent_accept",
        "intent_reject",
        "intent_split",
        "intent_done",
        "intent_reopen",
        "intent_cancel",
        "intent_acts",
    ] {
        assert!(listed.iter().all(|tool| tool["name"] != name), "{name}");
        let answers = place.mcp(&[
            initialize(1),
            request(2, "tools/call", json!({"name": name, "arguments": {}})),
        ]);
        assert_eq!(answers[1]["error"]["code"], -32602, "{answers:?}");
        let message = answers[1]["error"]["message"].as_str().unwrap();
        assert!(
            message.contains(&format!("no tool is named {name}")),
            "{message}"
        );
    }
}

#[test]
fn an_intent_proposed_through_its_tool() {
    let place = Place::new();
    place.made();
    let before = place.log().len();
    let arguments = json!({
        "name": "checkout-in-under-a-minute",
        "subject": "Users complete checkout in under a minute.",
        "provenance": "run-1",
    });
    let result = place.call("intent_propose", arguments);
    assert_eq!(result["isError"], false, "{result}");
    let answer = text(&result);
    assert_eq!(answer["format"], "boom-intent-act/1");
    assert_eq!(answer["intent"], "checkout-in-under-a-minute");
    let log = place.log();
    assert_eq!(log.len(), before + 1);
    let entry = log.last().unwrap();
    assert_eq!(entry["act"], "intent_proposed");
    assert_eq!(entry["actor"]["agent"]["provenance"], "run-1");
}

#[test]
fn a_claim_proposed_from_an_intent_through_its_tool() {
    let place = Place::new();
    let ada = place.made();
    let intent = place.json(&[
        "intent",
        "propose",
        "orders-ship-in-a-day",
        "Each order ships within a day.",
        "--key",
        &ada,
    ]);
    let result = place.call(
        "propose",
        json!({
            "kind": "invariant",
            "name": "each-order-ships-in-a-day",
            "statement": "Each order ships within a day of its payment.",
            "intents": ["orders-ship-in-a-day"],
            "provenance": "run-1",
        }),
    );
    assert_eq!(result["isError"], false, "{result}");
    let entry = place.log().pop().unwrap();
    let signed: Value = serde_json::from_str(entry["signed"].as_str().unwrap()).unwrap();
    assert_eq!(
        signed["claim"]["intents"],
        json!([format!(
            "orders-ship-in-a-day@{}",
            intent["version"].as_str().unwrap()
        )])
    );
}

#[test]
fn an_intents_accept_asked_of_the_server() {
    let place = Place::new();
    place.made();
    let intent = place.json(&[
        "intent",
        "propose",
        "checkout-in-under-a-minute",
        "Users complete checkout in under a minute.",
        "--provenance",
        "run-1",
    ]);
    let before = place.log();
    let answers = place.mcp(&[
        initialize(1),
        request(
            2,
            "tools/call",
            json!({"name": "intent_accept", "arguments": {
                "target": format!(
                    "checkout-in-under-a-minute@{}",
                    intent["version"].as_str().unwrap()
                ),
            }}),
        ),
    ]);
    assert_eq!(answers[1]["error"]["code"], -32602, "{answers:?}");
    let message = answers[1]["error"]["message"].as_str().unwrap();
    assert!(message.contains("intent_accept"), "{message}");
    assert!(
        message.contains("an answer to an intent") && message.contains("a person's act"),
        "{message}"
    );
    assert!(message.contains("signed with their key"), "{message}");
    assert_eq!(place.log(), before);
    let shown = place.json(&["intent", "show", "checkout-in-under-a-minute"]);
    assert_eq!(shown["state"], "proposed");
}

#[test]
fn the_intent_acts_asked_of_the_server() {
    let place = Place::new();
    place.made();
    let answers = place.mcp(&[
        initialize(1),
        request(
            2,
            "tools/call",
            json!({"name": "intent_acts", "arguments": {"after": "0"}}),
        ),
    ]);
    assert_eq!(answers[1]["error"]["code"], -32602, "{answers:?}");
    let message = answers[1]["error"]["message"].as_str().unwrap();
    assert!(message.contains("intent_acts"), "{message}");
    assert!(
        message.contains("the tool that runs the work reads the acts after its own position"),
        "{message}"
    );
}

#[test]
fn a_context_with_its_tiers_through_its_tool() {
    let place = Place::new();
    place.made();
    let result = place.call(
        "propose",
        json!({
            "kind": "context",
            "name": "payments",
            "statement": "Payments charges a card.",
            "paths": ["shop:src/payments/**"],
            "testing_tier": "critical",
            "planning_tier": "manual",
            "provenance": "run-1",
        }),
    );
    assert_eq!(result["isError"], false, "{result}");
    let claim = place.last_signed()["claim"].clone();
    assert_eq!(claim["testing_tier"], "critical");
    assert_eq!(claim["planning_tier"], "manual");
}

/// The tool `propose` with `supersedes`: the entry holds each claim with
/// its reason.
#[test]
fn a_claim_that_supersedes_two_through_its_tool() {
    let place = Place::new();
    let ada = place.made();
    let [n1, p1, _] = place.three_of_shop(&ada);
    let result = place.call(
        "propose",
        json!({
            "kind": "invariant",
            "name": support::RETIRING,
            "statement": support::RETIRING_WORDS,
            "supersedes": [format!("{n1}=It follows."), format!("{p1}=It follows.")],
            "provenance": "run-1",
        }),
    );
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(
        place.last_signed()["claim"]["supersedes"],
        json!([
            {"claim": n1, "reason": "It follows."},
            {"claim": p1, "reason": "It follows."},
        ])
    );
}
