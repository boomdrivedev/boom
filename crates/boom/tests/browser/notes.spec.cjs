// What a person does with the note form of a narrative's page, which asks
// for no key, and what the page does while the key of a drop waits for a
// touch, each a test of its own, against the `boom page --touch-for 6`
// that BOOM_PAGE_BASE names, whose key's program is the stand-in of
// `page::the_note_form_in_a_browser`. The page gives BOOM_PAGE_TARGET, a
// narrative that waits, whose paragraphs 1 to 5 each start "Paragraph
// <n>". The spec touches the key by writing the file `touched` in
// BOOM_TEST_KEY, where the stand-in writes each act that it is asked to
// sign to a file `<pid>.act`
// (a-note-takes-no-touch-and-the-end-of-a-round-takes-one,
// what-a-person-does-on-a-page-is-proved-in-a-browser).
const { readdirSync, writeFileSync } = require("node:fs");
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

// How many acts the page has asked the key to sign.
const asked = () => readdirSync(key).filter((file) => file.endsWith(".act")).length;

// Sends the note of `form`, a paragraph's, and holds that the page asked
// for no touch: no box as the form was sent, none on the page of the
// answer, and no act for the key.
const sendsWithNoTouch = async (page, form) => {
  const before = asked();
  // The page's own script has run once this listener does, and the
  // session's storage outlives the form's answer.
  await page.evaluate(() => {
    sessionStorage.removeItem("boxes");
    document.addEventListener("submit", () => {
      sessionStorage.setItem("boxes", document.querySelectorAll(".box.asking").length);
    });
  });
  await form.send.click();
  await expect(form.section.locator(".box.note").first()).toBeVisible();
  expect(await page.evaluate(() => sessionStorage.getItem("boxes"))).toBe("0");
  await expect(page.locator(".box.asking")).toHaveCount(0);
  expect(asked()).toBe(before);
};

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
    await expect(three.form.getByText("touch")).toHaveCount(0);
  });
});

test("Words selected before the form opens", async ({ page }) => {
  await page.goto(narrative);
  const one = at(page, 1);
  await select(page, 1, "what a drive is");
  await one.summary.click();
  await oneBox(one.form, 1);
  await one.box.fill("Say which drive.");
  await sendsWithNoTouch(page, one);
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
    await sendsWithNoTouch(page, statement);
    await expect(statement.section.locator(".box.note")).toContainText("Say which page.");
    const note = await statement.section.locator(".box.note").boundingBox();
    insideTheWidth({
      left: note.x,
      right: note.x + note.width,
      width: 390,
      scroll: await page.evaluate(() => document.documentElement.scrollWidth),
    });
  });
});

test("An open form survives a sent note", async ({ page }) => {
  await page.goto(narrative);
  const two = at(page, 2);
  const three = at(page, 3);
  await two.summary.click();
  await two.box.fill("Name the keeper.");
  await three.summary.click();
  await three.box.fill("Say which record.");
  await sendsWithNoTouch(page, three);
  await expect(three.section.locator(".box.note")).toContainText("Say which record.");
  await expect(two.box).toBeVisible();
  await expect(two.box).toBeEnabled();
  await expect(two.box).toHaveValue("Name the keeper.");
  await expect(three.form.locator("textarea")).toHaveValue("");
});

// The Drop of the narrative's own acts.
const drop = (page) => page.locator("form.round").first().getByRole("button", { name: "Drop" });

// The acts' form and the note form of paragraph 2, once the page asks
// there for a touch.
const asksForTheDrop = (cdp) =>
  settles(cdp, () => {
    const box = document.querySelector("form.round .box.asking");
    const two = document.querySelector("section#p2 details.write form");
    return (
      box !== null && {
        box: box.textContent.replace(/\s+/g, " "),
        twoDisabled: two.elements.words.disabled,
        twoWords: two.elements.words.value,
        twoOpen: two.closest("details").open,
      }
    );
  });

test("The touch asked at the form", async ({ page }) => {
  await page.goto(narrative);
  await at(page, 2).summary.click();
  const cdp = await protocol(page);
  // Each load of the page, and each request, from the send on.
  const loads = [];
  const requests = [];
  page.on("framenavigated", (frame) => frame === page.mainFrame() && loads.push(frame.url()));
  page.on("request", (request) => requests.push(`${request.method()} ${request.url()}`));
  // The form's answer waits for the key, so the click waits for no
  // navigation.
  await drop(page).click({ noWaitAfter: true });

  const shown = await asksForTheDrop(cdp);
  expect(shown.box).toContain("Touch your security key to sign the drop.");
  expect(shown.box).toMatch(/Touch your security key when it blinks: ED25519-SK SHA256:/);
  expect(shown).toMatchObject({ twoDisabled: true, twoOpen: true });

  // No reload while the key waits: after 3 seconds the page has asked for
  // nothing but the form's own request, and loaded nothing.
  await new Promise((done) => setTimeout(done, 3000));
  expect(loads).toEqual([]);
  expect(requests).toEqual([`POST ${base}/waiting/act`]);

  // The key is let go at the bound, so the next test's drop is its own.
  await expect(page.getByText("The signature timed out.")).toBeVisible({ timeout: 20_000 });
});

// The last test, since its drop ends the round on the narrative.
test("An open form survives a waiting key", async ({ page }) => {
  await page.goto(narrative);
  const two = at(page, 2);
  await two.summary.click();
  await two.box.fill("Name the keeper.");
  const cdp = await protocol(page);
  await drop(page).click({ noWaitAfter: true });
  const shown = await asksForTheDrop(cdp);
  expect(shown.box).toContain("Touch your security key to sign the drop.");
  expect(shown).toMatchObject({ twoDisabled: true, twoWords: "Name the keeper.", twoOpen: true });

  touch();
  await expect(page.locator("form.round")).toHaveCount(0);
  await expect(two.box).toBeVisible();
  await expect(two.box).toBeEnabled();
  await expect(two.box).toHaveValue("Name the keeper.");
});
