// What a person does with the note form of a narrative's page, and what
// the page does while their key waits for a touch, each a test of its
// own, against the `boom page --touch-for 6` that BOOM_PAGE_BASE names,
// whose key's program is the stand-in of `page::the_note_form_in_a_browser`.
// The page gives BOOM_PAGE_TARGET, a narrative whose paragraphs 1 to 5
// each start "Paragraph <n>". The spec touches the key by writing the file
// `touched` in BOOM_TEST_KEY, and unplugs it with the file `unplugged`.
const { writeFileSync, rmSync } = require("node:fs");
const { join } = require("node:path");
const { test, expect } = require("@playwright/test");

const base = process.env.BOOM_PAGE_BASE;
const target = process.env.BOOM_PAGE_TARGET;
const key = process.env.BOOM_TEST_KEY;
if (!base || !target || !key) {
  throw new Error("BOOM_PAGE_BASE, BOOM_PAGE_TARGET and BOOM_TEST_KEY name no page and no key");
}

const narrative = `${base}/n/${target}`;

// Touches the key: the stand-in signs once the file is there.
const touch = () => writeFileSync(join(key, "touched"), "");
const unplug = () => writeFileSync(join(key, "unplugged"), "");
const plugIn = () => rmSync(join(key, "unplugged"), { force: true });

// The paragraph `n`, its note form and its parts.
const at = (page, n) => {
  const section = page.locator(`section#p${n}`);
  const form = section.locator("details.write form");
  return {
    section,
    summary: section.locator("details.write > summary"),
    form,
    box: form.locator("textarea[name=words]"),
    selected: form.locator("input[name=selected]"),
    quote: form.locator(".quote.chosen"),
    send: form.locator("button[type=submit]"),
  };
};

// Selects `words` in the text of paragraph `n`.
const select = (page, n, words) =>
  page.evaluate(
    ({ n, words }) => {
      const text = document.querySelector(`section#p${n} > .text`);
      const walker = document.createTreeWalker(text, NodeFilter.SHOW_TEXT);
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        const found = node.data.indexOf(words);
        if (found >= 0) {
          const range = document.createRange();
          range.setStart(node, found);
          range.setEnd(node, found + words.length);
          const selection = window.getSelection();
          selection.removeAllRanges();
          selection.addRange(range);
          return;
        }
      }
      throw new Error(`paragraph ${n} holds no "${words}"`);
    },
    { n, words },
  );

test.afterEach(() => plugIn());

// Chromium's own protocol for `page`, opened before a form is sent: while
// a form's request waits, Playwright holds its own reads of the page, and
// the opening of a session, until the navigation ends.
const protocol = (page) => page.context().newCDPSession(page);

// What `read`, run in the page through `cdp`, gives once it gives
// something, within 5 seconds, as the page's own script would read it.
const settles = async (cdp, read) => {
  const until = Date.now() + 5000;
  for (;;) {
    const { result } = await cdp.send("Runtime.evaluate", {
      expression: `(${read.toString()})()`,
      returnByValue: true,
    });
    if (result.value) {
      return result.value;
    }
    if (Date.now() > until) {
      throw new Error("the page never showed it");
    }
    await new Promise((done) => setTimeout(done, 50));
  }
};

test.describe("with the script off", () => {
  test.use({ javaScriptEnabled: false });

  test("The note form with the script off", async ({ page }) => {
    await page.goto(narrative);
    const three = at(page, 3);
    await three.summary.click();
    await expect(three.form.locator("textarea")).toHaveCount(1);
    await expect(three.form.locator("input:not([type=hidden])")).toHaveCount(0);
    await expect(three.form.getByLabel("Your note on ¶3")).toBeVisible();
    await expect(three.quote).toBeHidden();
    await expect(three.form.getByText("Your security key will ask for a touch.")).toBeVisible();
  });
});

test("Words selected in paragraph 3", async ({ page }) => {
  await page.goto(narrative);
  const three = at(page, 3);
  await select(page, 3, "a record never holds");
  await three.summary.click();
  await expect(three.selected).toHaveValue("a record never holds");
  await expect(three.quote).toBeVisible();
  await expect(three.quote).toContainText("a record never holds");
  await expect(three.quote.getByRole("button", { name: "Clear" })).toBeVisible();
  await expect(three.form.locator("textarea")).toHaveCount(1);
  await expect(three.form.getByLabel("Your note on ¶3")).toBeVisible();
});

test("Clear", async ({ page }) => {
  await page.goto(narrative);
  const three = at(page, 3);
  await select(page, 3, "never holds its status");
  await three.summary.click();
  await expect(three.selected).toHaveValue("never holds its status");
  await three.quote.getByRole("button", { name: "Clear" }).click();
  await expect(three.selected).toHaveValue("");
  await expect(three.quote).toBeHidden();
});

test("A selection outside the paragraph", async ({ page }) => {
  await page.goto(narrative);
  const three = at(page, 3);
  await select(page, 2, "keeps the log");
  await three.summary.click();
  await expect(three.form).toBeVisible();
  await expect(three.selected).toHaveValue("");
  await expect(three.quote).toBeHidden();
});

test("An open form survives a waiting key", async ({ page }) => {
  await page.goto(narrative);
  const two = at(page, 2);
  const three = at(page, 3);
  await two.summary.click();
  await two.box.fill("Name the keeper.");
  await select(page, 3, "never holds its status");
  await three.summary.click();
  await three.box.fill("Say which record.");
  const cdp = await protocol(page);
  // Each load of the page, and each request, from the send on.
  const loads = [];
  const asked = [];
  page.on("framenavigated", (frame) => frame === page.mainFrame() && loads.push(frame.url()));
  page.on("request", (request) => asked.push(`${request.method()} ${request.url()}`));
  // The form's answer waits for the key, so the click waits for no
  // navigation.
  await three.send.click({ noWaitAfter: true });

  // The touch asked at the form, and the other forms disabled.
  const shown = await settles(cdp, () => {
    const three = document.querySelector("section#p3 details.write form");
    const two = document.querySelector("section#p2 details.write form");
    const box = three.querySelector(".box.asking");
    return (
      box !== null && {
        box: box.textContent.replace(/\s+/g, " "),
        twoDisabled: two.elements.words.disabled,
        twoWords: two.elements.words.value,
        twoOpen: two.closest("details").open,
      }
    );
  });
  expect(shown.box).toContain("Touch your security key to sign the note.");
  expect(shown.box).toMatch(/Touch your security key when it blinks: ED25519-SK SHA256:/);
  expect(shown).toMatchObject({ twoDisabled: true, twoWords: "Name the keeper.", twoOpen: true });

  // No reload while the key waits: after 3 seconds the page has asked for
  // nothing but the form's own request, and loaded nothing.
  await new Promise((done) => setTimeout(done, 3000));
  expect(loads).toEqual([]);
  expect(asked).toEqual([`POST ${narrative}/note`]);

  // The key signs: the page of the answer shows the note at paragraph 3,
  // and the form of paragraph 2 open with its words.
  touch();
  await expect(three.section.locator(".box.note")).toContainText("Say which record.");
  await expect(three.section.locator(".box.note mark")).toHaveText("never holds its status");
  expect(loads).toEqual([`${narrative}#p3`]);
  await expect(two.box).toBeVisible();
  await expect(two.box).toBeEnabled();
  await expect(two.box).toHaveValue("Name the keeper.");
  await expect(three.form.locator("textarea")).toHaveValue("");
});

test("The key free after the timeout", async ({ page }) => {
  test.setTimeout(60_000);
  await page.goto(narrative);
  const four = at(page, 4);
  await four.summary.click();
  await four.box.fill("Say who proposes.");
  const cdp = await protocol(page);
  await four.send.click({ noWaitAfter: true });
  const asked = await settles(cdp, () =>
    document
      .querySelector("section#p4 details.write form .box.asking")
      ?.textContent.replace(/\s+/g, " "),
  );
  expect(asked).toContain("Touch your security key to sign the note.");

  // No touch within the bound: the signature timed out, and the form is
  // open again with the words.
  await expect(four.section.getByText("The signature timed out.")).toBeVisible({ timeout: 20_000 });
  await expect(four.box).toHaveValue("Say who proposes.");
  await expect(four.send).toHaveText("Try again");

  // The key is free: the next touch signs the note.
  touch();
  await four.send.click();
  await expect(four.section.locator(".box.note")).toContainText("Say who proposes.", {
    timeout: 20_000,
  });
});

test("A key that is not plugged in", async ({ page }) => {
  await page.goto(narrative);
  const five = at(page, 5);
  unplug();
  await five.summary.click();
  await five.box.fill("Say who accepts.");
  await five.send.click();
  await expect(
    five.section.getByText(
      "Boom couldn't reach your security key. Check that it's plugged in, then try again.",
    ),
  ).toBeVisible();
  await expect(five.section.getByText(/device not found/)).toBeVisible();
  await expect(five.box).toHaveValue("Say who accepts.");

  plugIn();
  touch();
  await five.send.click();
  await expect(five.section.locator(".box.note")).toContainText("Say who accepts.");
});
