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
    send: form.locator("button[type=submit]"),
  };
};

// The note form holds one box, the note, labelled with its paragraph,
// and nothing that takes selected words
// (a-note-on-the-page-is-on-a-whole-paragraph).
const oneBox = async (form, n) => {
  await expect(form.locator("textarea")).toHaveCount(1);
  await expect(form.locator("input:not([type=hidden])")).toHaveCount(0);
  await expect(form.locator("[name=selected]")).toHaveCount(0);
  await expect(form.locator(".quote")).toHaveCount(0);
  await expect(form.getByLabel(`Your note on ¶${n}`)).toBeVisible();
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
// something, within `bound` milliseconds, as the page's own script would
// read it.
const settles = async (cdp, read, bound = 5000) => {
  const until = Date.now() + bound;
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
    await oneBox(three.form, 3);
    await expect(three.form.getByText("Your security key will ask for a touch.")).toBeVisible();
  });
});

test("Words selected before the form opens", async ({ page }) => {
  await page.goto(narrative);
  const one = at(page, 1);
  await select(page, 1, "what a drive is");
  await one.summary.click();
  await oneBox(one.form, 1);
  await one.box.fill("Say which drive.");
  touch();
  await one.send.click();
  await expect(one.section.locator(".box.note")).toContainText("Say which drive.");
  await expect(one.section.locator(".box.note mark")).toHaveCount(0);
});

// Holds that a box, by its left and right edges, lies inside the window
// of `width`, and that the page scrolls nothing across.
const insideTheWidth = (shown) => {
  expect(shown.left).toBeGreaterThanOrEqual(0);
  expect(shown.right).toBeLessThanOrEqual(shown.width);
  expect(shown.scroll).toBeLessThanOrEqual(shown.width);
};

test.describe("at a phone's width", () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });

  test("The note form at a phone's width", async ({ page }) => {
    await page.goto(narrative);
    const statement = at(page, 0);
    await statement.summary.tap();
    await oneBox(statement.form, 0);
    for (const part of [statement.box, statement.send]) {
      const box = await part.boundingBox();
      insideTheWidth({
        left: box.x,
        right: box.x + box.width,
        width: 390,
        scroll: await page.evaluate(() => document.documentElement.scrollWidth),
      });
    }
    await statement.box.fill("Say which page.");
    const cdp = await protocol(page);
    await statement.send.click({ noWaitAfter: true });

    // The words that ask for the touch, and the key's long words, wrap
    // inside the window.
    const shown = await settles(cdp, () => {
      const box = document.querySelector("section#p0 details.write form .box.asking");
      if (!box) {
        return false;
      }
      // The box and each of its words, as far as any of them reaches.
      const parts = [box, ...box.querySelectorAll("*")].map((part) => part.getBoundingClientRect());
      return {
        text: box.textContent.replace(/\s+/g, " "),
        left: Math.min(...parts.map((part) => part.left)),
        right: Math.max(...parts.map((part) => part.right)),
        width: window.innerWidth,
        scroll: document.documentElement.scrollWidth,
      };
    });
    expect(shown.text).toContain("Touch your security key to sign the note.");
    insideTheWidth(shown);

    touch();
    await expect(statement.section.locator(".box.note")).toContainText("Say which page.");
  });
});

test("An open form survives a waiting key", async ({ page }) => {
  await page.goto(narrative);
  const two = at(page, 2);
  const three = at(page, 3);
  await two.summary.click();
  await two.box.fill("Name the keeper.");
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
  const asked = await settles(
    cdp,
    () =>
      document
        .querySelector("section#p4 details.write form .box.asking")
        ?.textContent.replace(/\s+/g, " "),
    30_000,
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
