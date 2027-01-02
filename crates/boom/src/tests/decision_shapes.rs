//! Twenty shapes of a decision as agents wrote them before `boom propose`
//! read a decision's body: each is a made-up copy, of a bakery, of the
//! shape of an accepted decision, its headings, its lists and its labels.
//! Each one is refused as a new text, and each one stays as it is in a log.

use super::decisions::of_an_older_boom;
use super::support;

use boom::decision::faults;
use support::Place;

/// The faults of a shape, each by the words that only its sentence holds.
const CONTEXT: &str = "It has no context";
const OPTIONS: &str = "It has no options";
const SIDES: &str = "neither a good nor a bad side";
const OUTCOME: &str = "It has no outcome";
const WHY: &str = "does not say why";
const WHICH_NOR_WHY: &str = "does not say which option is chosen, nor why";
const CONSEQUENCES: &str = "It has no consequences";
const BREAKS: &str = "starts a list of what breaks it";

/// Options with no side and an outcome that gives no reason.
const BARE: &[&str] = &[SIDES, WHY];
/// Options with no side and an outcome that says what holds alone.
const HOLDS: &[&str] = &[SIDES, WHICH_NOR_WHY];
/// The body of a rule under the kind of a decision.
const RULE: &[&str] = &[CONTEXT, OPTIONS, OUTCOME, CONSEQUENCES, BREAKS];

/// Each shape: what it is, the faults of its body and the body.
const SHAPES: [(&str, &[&str], &str); 20] = [
    (
        "the chosen option marked, the other one not taken in the outcome",
        BARE,
        "## Context and problem statement\n\nA loaf had no label.\n\n## Considered options\n\n1. The baker labels each loaf (chosen).\n2. The till prints a label, as before.\n\n## Decision outcome\n\nOption 1.\n\n1. Each label gives the day.\n2. Each label gives the flour.\n\n- Not taken: option 2. A loaf leaves with no label.\n\n## Consequences\n\n- Good: each loaf says its day.\n- Bad: the baker writes forty labels.\n",
    ),
    (
        "each option's fate as a word after it",
        HOLDS,
        "## Context\n\nThe price list can be wrong.\n\n## Options\n\n1. Write the price on the list at once. Taken.\n2. Give the list a second page. Nobody reads it.\n3. Leave the price for the evening. The till must then know it.\n\n## Outcome\n\nWhoever changes a price writes it on the list. The shop reads the list each morning.\n\n## Consequences\n\nThe list agrees with the till.\n",
    ),
    (
        "the option by its number, chosen by a person on a day",
        BARE,
        "## Context and problem statement\n\nTwo shops share one oven.\n\n## Considered options\n\n1. The second shop takes the bread of the first.\n2. The second shop bakes its own.\n\n## Decision outcome\n\nOption 1, chosen by the owner on 4 May.\n\n1. The van leaves at six.\n2. The second shop counts the loaves.\n\n## Consequences\n\n- Good: one oven.\n- Bad: a van each morning.\n- Option 2 needs a second baker.\n",
    ),
    (
        "sources as a list after the consequences",
        BARE,
        "## Context and problem statement\n\nA cake's picture is lost.\n\n## Considered options\n\n1. The order holds the picture (chosen). Each picture comes one time.\n2. The baker keeps each picture in a drawer.\n3. The customer brings it again.\n\n## Decision outcome\n\nOption 1.\n\n1. An order names its picture.\n2. An order with no picture says so.\n\n## Consequences\n\n- The order is one page longer.\n- The baker reads the order alone.\n\nSources:\n\n- an order is written once\n- a cake is made from its order\n",
    ),
    (
        "an outcome of numbered points, with an example",
        HOLDS,
        "## Context and problem statement\n\nA customer names a loaf in their own words.\n\n## Considered options\n\n1. The shop finds the loaf by its label (chosen).\n2. The shop finds the loaf by its place on the shelf.\n3. The customer points at it.\n\n## Decision outcome\n\n1. A label holds the name of the loaf.\n2. A name is on one label.\n\nExample: \"the dark one\" finds the rye.\n\n- Not taken: option 2. A loaf moves.\n- Not taken: option 3. A customer on the phone points at nothing.\n\n## Consequences\n\n- Good: one name for each loaf.\n- Bad: a new loaf needs a name.\n",
    ),
    (
        "points that open in bold, and a line of sources",
        HOLDS,
        "## Context and problem statement\n\nAn order names its loaves and its cakes.\n\n## Considered options\n\n1. An order names each loaf, and a cake through its loaf (chosen).\n2. An order also names each cake by its box.\n\n## Decision outcome\n\n1. **The loaves.** An order names each loaf that it takes.\n2. **No cake.** An order names no cake.\n3. **Each name.** Each name is on the shelf.\n\n- Not taken: option 2. It says one thing in two places.\n\n## Consequences\n\n- Good: one list.\n- Bad: a cake is found through its loaf.\n\nSource: the rules on orders.\n",
    ),
    (
        "a rule in two lines, with what breaks it",
        RULE,
        "A label's details are its flour and its day.\n\nThey come when a customer asks.\n\nBreaks the rule:\n- a detail on the front of a label\n- a loaf whose details nobody knows\n\nDoes not break it:\n- the back of a label, which gives each detail\n\nSource: the rule on labels.\n",
    ),
    (
        "a rule with long lists, and the words of a person in its source",
        RULE,
        "A word of the shop has one meaning at each counter.\n\nThe nearest counter's meaning stands. The bread counter says \"stick\" for a long loaf, and the sweets counter for a lolly.\n\nBreaks the rule:\n- a word with two meanings at one counter\n- a word of the sweets counter on a label of bread\n- a list of old words on the wall\n\nDoes not break it:\n- one word at each of two counters\n- an old word in a letter of a customer\n\nSource: the owner, 4 May: \"The same word is fine. Say where.\"\n",
    ),
    (
        "each option's fate inside its item, and the sources as a list",
        BARE,
        "## Context and problem statement\n\nAn old order has no day on it.\n\n## Considered options\n\n1. The form of the order decides (chosen). An order with a day is new.\n2. A new book of orders. The book says nothing of a day.\n3. A day on every order. Each old order would then count for nothing.\n\n## Decision outcome\n\nOption 1.\n\n1. An order with a day is baked on it.\n2. An order with no day is baked at once.\n\n## Consequences\n\n- Each old order counts.\n- A new order needs a day.\n\nSources:\n\n- an order never changes\n",
    ),
    (
        "sources before the context",
        HOLDS,
        "Sources:\n\n- the rule on keys\n- the word \"owner\"\n\n## Context and problem statement\n\nA baker leaves and keeps the key of the shop.\n\n## Considered options\n\n1. The owner gives a key and takes a key, each in the book (chosen).\n2. A baker gives their key to the next one.\n3. The book lists every key each day.\n\n## Decision outcome\n\n1. **The owner gives a key.** The book says who has it.\n2. **The owner takes a key.** The book says the day.\n\n- Not taken: option 2. Nobody knows who has the key.\n\n## Consequences\n\n- Good: a lost key is known.\n- Bad: the owner comes each time.\n",
    ),
    (
        "an outcome in paragraphs under the heading Decision",
        BARE,
        "## Context and problem statement\n\nNobody knows why a batch failed.\n\n## Considered options\n\n1. The baker writes each batch in the book of the oven.\n2. The baker keeps a book of their own.\n3. The baker says it when somebody asks.\n\n## Decision\n\nOption 1. The baker writes one line for each batch, with its hour.\n\nA batch that fails is written at once.\n\n## Consequences\n\n- The owner reads why a batch failed.\n- Option 2 makes a second book.\n",
    ),
    (
        "consequences one level deeper than the outcome",
        BARE,
        "## Context and problem statement\n\nThe cakes are sold at the counter of the bread.\n\n## Considered options\n\n1. A part of the bread counter.\n2. A counter of its own.\n\n## Decision outcome\n\nOption 2. A counter of its own keeps the cakes cold.\n\nThe cake counter writes its own list.\n\n### Consequences\n\n- The cake counter has a till.\n- The bread counter sells no cake.\n",
    ),
    (
        "an outcome that says what each part does",
        BARE,
        "## Context and problem statement\n\nA customer wants to see a cake before it is made.\n\n## Considered options\n\n1. One small book of pictures on the counter (chosen). It shows each cake.\n2. The pictures in the window.\n3. No picture, and words alone.\n\n## Decision outcome\n\nOption 1. A picture is of one cake.\n\n1. The book opens at the cake that the customer names.\n2. Each page gives the price.\n3. With the book gone, the baker says each cake.\n\n## Consequences\n\n- The counter holds one book.\n- The book holds no order.\n\nSources:\n\n- the owner, on 4 May\n",
    ),
    (
        "an outcome that refuses, with a reason after \"since\"",
        HOLDS,
        "## Context and problem statement\n\nThe van asks for the orders after the last one it took.\n\n## Considered options\n\n1. The shop gives each order after that one (chosen).\n2. The shop gives every order, and the van looks.\n3. The van waits for the next order.\n\n## Decision outcome\n\n1. The shop gives each order after the one that the van names.\n2. The van writes the last order that it took.\n3. The shop refuses an order of tomorrow, since nobody took it.\n\n- Not taken: option 2. Each van then reads the whole book.\n\n## Consequences\n\n- Good: no order is taken twice.\n- Bad: the van asks again and again.\n",
    ),
    (
        "no options, and a block of code in the outcome",
        &[OPTIONS, WHICH_NOR_WHY],
        "## Context and problem statement\n\nA baker with no list bakes the list of the shop.\n\n## Decision outcome\n\nThe baker takes the list on the door, else the list of the shop, else the list of yesterday.\n\n```text\ndoor: 10 rye\nshop: 40 white\n```\n\n## Consequences\n\n- Good: one order of lists.\n- Bad: the baker reads the door first.\n\nDeciders: the owner, 4 May.\n",
    ),
    (
        "two options and one reason against the other",
        HOLDS,
        "## Context and problem statement\n\nThe shop and the van count the loaves left.\n\n## Considered options\n\n1. The shop counts, and tells the van (chosen).\n2. The shop counts, and the van counts for itself.\n\n## Decision outcome\n\n1. The shop counts the loaves at noon.\n2. The count is on the door.\n3. The van reads the door.\n\n- Not taken: option 2. Two counts of one shelf can differ.\n\n## Consequences\n\n- Good: one count.\n- Bad: the count is an hour old.\n",
    ),
    (
        "the reason against an option as an item of the outcome",
        BARE,
        "## Context and problem statement\n\nThe dough needs yeast and salt.\n\n## Considered options\n\n1. The bakery grows its own yeast (chosen).\n2. The bakery buys the yeast of the market.\n\n## Decision outcome\n\n- The yeast of today comes from the yeast of yesterday.\n- The salt is bought.\n- Option 2 brings another yeast each week. The bread then tastes of another bakery.\n\n## Consequences\n\n- Good: each loaf tastes the same.\n- Bad: somebody feeds the yeast each day.\n",
    ),
    (
        "a rule of one paragraph, with what breaks it",
        RULE,
        "The book of orders stays the truth, and the list on the door is a copy of it. The list says that it is a copy.\n\nBreaks the rule:\n- a list on the door that does not say that it is a copy\n- an order written on the list alone\n\nDoes not break it:\n- a shop with no list on its door\n\nSource: the rule on orders.\n",
    ),
    (
        "a rule on words, with what breaks it",
        RULE,
        "The bakery names a loaf with the words that its customers use. \"White\" names a loaf of white flour.\n\nA loaf has one name.\n\nBreaks the rule:\n- a label with a name that no customer says\n- a name for two loaves\n\nDoes not break it:\n- the name of a flour on its sack\n\nSource: the rules on labels and on words.\n",
    ),
    (
        "the second option chosen, and a block of code after its list",
        BARE,
        "## Context and problem statement\n\nA new baker lights the oven the wrong way.\n\n## Considered options\n\n1. The book of the shop says how.\n2. The door of the oven says how, before the first fire (chosen).\n\n## Decision outcome\n\nOption 2. Before a baker lights the oven, its door gives:\n\n1. the heat for the bread of the day;\n2. the minutes that it takes;\n3. who to call.\n\n```text\nrye: 230 degrees, 50 minutes\n```\n\n## Consequences\n\n- Good: a baker reads it where they need it.\n- Bad: the owner writes the door again for each new loaf.\n\nSource: the rule on the oven.\n",
    ),
];

/// How many of the twenty a new proposal is refused for, and for what.
#[test]
fn each_of_twenty_shapes_is_refused_as_a_new_text() {
    let mut refused = 0;
    for (what, expected, body) in SHAPES {
        let found = faults(body);
        assert_eq!(found.len(), expected.len(), "{what}: {found:#?}");
        for (fault, words) in found.iter().zip(expected) {
            assert!(fault.contains(words), "{what}: {words}: {fault}");
        }
        refused += usize::from(!found.is_empty());
    }
    assert_eq!(refused, 20);
    let with = |words: &str| {
        SHAPES
            .iter()
            .filter(|(_, expected, _)| expected.contains(&words))
            .count()
    };
    assert_eq!(with(SIDES), 15);
    assert_eq!(with(WHY), 9);
    assert_eq!(with(WHICH_NOR_WHY), 7);
    assert_eq!(with(OPTIONS), 5);
    assert_eq!(with(CONTEXT), 4);
    assert_eq!(with(OUTCOME), 4);
    assert_eq!(with(CONSEQUENCES), 4);
    assert_eq!(with(BREAKS), 4);
}

/// The same twenty in the log of an older boom: each one counts, and the
/// log is replayed.
#[test]
fn each_of_twenty_shapes_stays_in_a_log() {
    let place = Place::new();
    place.made();
    for (at, (what, _, body)) in SHAPES.iter().enumerate() {
        let name = format!("shape-{}", at + 1);
        let version = of_an_older_boom(&place, &name, body);
        assert_eq!(place.status(&name, &version), "proposed", "{what}");
    }
    let verified = place.run(&["verify"]);
    assert_eq!(verified.code, 0, "{verified:?}");
}
