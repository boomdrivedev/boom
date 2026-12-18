// What a person does with the forms of a claim's page and of the view
// "Waiting on you" in a browser, each a test of its own named by its
// scenario, at a phone's width and a desktop's, against the `boom page
// --touch-for 4` that BOOM_PAGE_BASE names (`page::the_forms_in_a_browser`):
// BOOM_PAGE_CLAIM, a proposed invariant whose body has three paragraphs
// and which waits as a ruling; for each width, the rulings
// `the-<width>-accepts-while-the-key-waits`, `the-<width>-accepts-after-a-timeout`
// and `the-<width>-accepts-with-no-script`; and chuck's key at
// BOOM_PAGE_KEY, whose program, key.mjs, signs once a test touches it
// (boom-pages-own-script-runs-on-a-narratives-page-a-claims-page-and-waiting-on-you,
// no-page-loses-what-a-person-has-typed,
// a-wait-or-a-failure-shows-where-the-person-acted,
// an-act-a-page-lets-go-leaves-nothing-running,
// what-a-person-does-on-a-page-is-proved-in-a-browser).
const { existsSync, readFileSync, rmSync, writeFileSync } = require("node:fs");
const { test, expect } = require("@playwright/test");

const base = process.env.BOOM_PAGE_BASE;
const target = process.env.BOOM_PAGE_CLAIM;
const key = process.env.BOOM_PAGE_KEY;
if (!base || !target || !key) {
  throw new Error("BOOM_PAGE_BASE, BOOM_PAGE_CLAIM and BOOM_PAGE_KEY name the pages and their key");
}

// The claim's page, and its batch on "Waiting on you".
const claim = `${base}/claims/${target}`;
const claimBatch = `ruling-${target.split("@")[0]}`;
const waiting = `${base}/waiting`;

// The key's files: the test touches it, or unplugs it.
const touch = () => writeFileSync(`${key}.touch`, "");
const unplug = () => writeFileSync(`${key}.unplugged`, "");
const fresh = () => {
  for (const file of ["touch", "unplugged", "signing", "helper"]) {
    rmSync(`${key}.${file}`, { force: true });
  }
};

// Touches the key once its program waits for the touch.
const touchWhenAsked = async () => {
  await expect.poll(() => existsSync(`${key}.helper`), { timeout: 10_000 }).toBe(true);
  touch();
};

// Whether a process of `id` is left.
const left = (id) => {
  try {
    process.kill(id, 0);
    return true;
  } catch {
    return false;
  }
};

// Neither the key's program nor the program that it started is left
// once the page let its signature go.
const nothingLeft = async () => {
  const signing = Number(readFileSync(`${key}.signing`, "utf8"));
  const helper = Number(readFileSync(`${key}.helper`, "utf8"));
  await expect.poll(() => left(signing)).toBe(false);
  await expect.poll(() => left(helper)).toBe(false);
};

// The section of paragraph `n`, and its note form's parts.
const paragraph = (page, n) => page.locator(`section#p${n}`);
const formOf = (page, n) => {
  const at = paragraph(page, n);
  return {
    at,
    details: at.locator("details.write"),
    summary: at.locator("details.write > summary"),
    form: at.locator("details.write form"),
    words: at.locator('details.write textarea[name="words"]'),
    send: at.locator('details.write button[type="submit"]'),
  };
};

// The section of a batch on "Waiting on you", its reason and a button of
// its form.
const batchOf = (page, at) => {
  const section = page.locator(`section#${at}`);
  const form = section.locator("form.round").first();
  return {
    section,
    reason: form.locator('textarea[name="reason"]'),
    button: (name) => form.getByRole("button", { name, exact: true }),
  };
};

// The words of each note of paragraph `n`.
const notesAt = (page, n) => paragraph(page, n).locator(".box.note");

// A click that sends a form: the browser's `POST` waits for the key, so
// the test goes on while it waits, as the person does.
const SENT = { noWaitAfter: true };

// What the page shows while its `POST` waits, as the page itself reports
// it on each change of its document, by a script of the test's own:
// Playwright's reads of a page wait for the navigation that the `POST`
// started. `asking` gives each box at a place, `<place>: <its words>`;
// `disabled`, for each form that a key signs, by its place, whether each
// of its controls is disabled; `outside`, each part of a box that
// reaches past the window's width; `refreshes`, the page's refreshes.
const watch = async (page) => {
  const saw = { asking: "", disabled: {}, outside: [], refreshes: 0 };
  await page.exposeFunction("boomTestSaw", (now) => Object.assign(saw, now));
  await page.addInitScript(() => {
    const report = () => {
      const disabled = {};
      for (const form of document.querySelectorAll("details.write form, form.round")) {
        const controls = Array.from(form.elements);
        disabled[form.dataset.at] =
          controls.length > 0 && controls.every((control) => control.disabled);
      }
      const boxes = Array.from(document.querySelectorAll(".box.asking"));
      const width = window.innerWidth;
      const outside = boxes
        .flatMap((box) => [box, ...box.querySelectorAll("*")])
        .filter((part) => {
          const rect = part.getBoundingClientRect();
          return rect.width > 0 && (rect.left < 0 || rect.right > width);
        })
        .slice(0, 5)
        .map((part) => {
          const rect = part.getBoundingClientRect();
          const name = `${part.tagName.toLowerCase()}.${Array.from(part.classList).join(".")}`;
          const text = part.textContent.replace(/\s+/g, " ").slice(0, 60);
          return `${name} "${text}" ${Math.round(rect.left)} to ${Math.round(rect.right)} of ${width}`;
        });
      window.boomTestSaw({
        asking: boxes
          .map((box) => `${box.closest("section")?.id}: ${box.textContent.replace(/\s+/g, " ")}`)
          .join("\n"),
        disabled,
        outside,
        refreshes: document.querySelectorAll('meta[http-equiv="refresh"]').length,
      });
    };
    document.addEventListener("DOMContentLoaded", () => {
      report();
      new MutationObserver(report).observe(document.documentElement, {
        subtree: true,
        childList: true,
        attributes: true,
      });
    });
  });
  return saw;
};

const WIDTHS = [
  ["at a phone's width", { width: 390, height: 844 }],
  ["at a desktop's width", { width: 1280, height: 800 }],
];

for (const [width, viewport] of WIDTHS) {
  const who = width.includes("phone") ? "phone" : "desktop";

  test.describe(width, () => {
    test.use({ viewport });
    test.beforeEach(fresh);
    test.afterEach(fresh);

    test("A note on a claim's page whose key waits", async ({ page }) => {
      const saw = await watch(page);
      await page.goto(claim);
      // Each page that the browser loads in the tab from now on.
      const loaded = [];
      page.on("framenavigated", (frame) => {
        if (frame === page.mainFrame()) {
          loaded.push(frame.url());
        }
      });
      const two = formOf(page, 2);
      await two.summary.click();
      await two.words.fill("Keep these words.");
      const three = formOf(page, 3);
      await three.summary.click();
      const words = `Say what a key signs, on the ${who}.`;
      await three.words.fill(words);
      await three.send.click(SENT);
      await expect
        .poll(() => saw.asking)
        .toContain("p3: Touch your security key to sign the note.");
      expect(saw.asking).toContain("Touch your security key when it blinks: ED25519-SK SHA256:");
      expect(saw.asking).toContain(
        "A prompt from another program, such as 1Password, is not Boom's.",
      );
      expect(saw.disabled.p2).toBe(true);
      expect(saw.outside).toEqual([]);
      expect(saw.refreshes).toBe(0);
      // No page is loaded while the key waits.
      await page.waitForTimeout(2_500);
      expect(loaded).toEqual([]);
      await touchWhenAsked();
      await expect(page).toHaveURL(`${claim}#p3`);
      await expect(notesAt(page, 3).filter({ hasText: words })).toHaveCount(1);
      await expect(paragraph(page, 3).locator(".box.asking")).toHaveCount(0);
      await expect(two.details).toHaveAttribute("open", "");
      await expect(two.words).toHaveValue("Keep these words.");
      await expect(two.words).toBeEnabled();
    });

    test("A note on a claim's page whose key never answers", async ({ page }) => {
      await page.goto(claim);
      const one = formOf(page, 1);
      await one.summary.click();
      const words = `This one times out, on the ${who}.`;
      await one.words.fill(words);
      await one.send.click(SENT);
      const box = paragraph(page, 1).locator(".box.asking.ended");
      await expect(box).toContainText("The signature timed out.", { timeout: 15_000 });
      await expect(box).toContainText("no note was written");
      await expect(one.details).toHaveAttribute("open", "");
      await expect(one.words).toHaveValue(words);
      await expect(one.send).toHaveText("Try again");
      await expect(page.locator('meta[http-equiv="refresh"]')).toHaveCount(0);
      await expect(notesAt(page, 1).filter({ hasText: words })).toHaveCount(0);
      await nothingLeft();
      // The key is free: Try again signs the note.
      fresh();
      await one.send.click(SENT);
      await touchWhenAsked();
      await expect(notesAt(page, 1).filter({ hasText: words })).toHaveCount(1);
    });

    test("A key that is not plugged in, on a claim's page", async ({ page }) => {
      unplug();
      await page.goto(claim);
      const statement = formOf(page, 0);
      await statement.summary.click();
      const words = `The key is out, on the ${who}.`;
      await statement.words.fill(words);
      await statement.send.click(SENT);
      const box = paragraph(page, 0).locator(".box.asking.ended");
      await expect(box).toContainText(
        "Boom couldn't reach your security key. Check that it's plugged in, then try again.",
      );
      await expect(box).toContainText("Couldn't sign message: device not found");
      await expect(statement.details).toHaveAttribute("open", "");
      await expect(statement.words).toHaveValue(words);
      await expect(notesAt(page, 0).filter({ hasText: words })).toHaveCount(0);
    });

    test("An accept whose key waits", async ({ page }) => {
      const ruling = `ruling-the-${who}-accepts-while-the-key-waits`;
      const saw = await watch(page);
      await page.goto(waiting);
      const other = batchOf(page, claimBatch);
      const reason = `Keep this reason, on the ${who}.`;
      await other.reason.fill(reason);
      await batchOf(page, ruling).button("Accept").click(SENT);
      await expect
        .poll(() => saw.asking)
        .toContain(`${ruling}: Touch your security key to sign the accept.`);
      expect(saw.asking).toContain("Touch your security key when it blinks: ED25519-SK SHA256:");
      const others = Object.entries(saw.disabled).filter(([at]) => at !== ruling);
      expect(others.length).toBeGreaterThan(0);
      expect(others.every(([, disabled]) => disabled)).toBe(true);
      expect(saw.outside).toEqual([]);
      expect(saw.refreshes).toBe(0);
      await touchWhenAsked();
      await expect(page).toHaveURL(`${waiting}#${ruling}`);
      await expect(page.locator(`section#${ruling}`)).toHaveCount(0);
      // The reason written on the other batch is in its form again.
      await expect(other.reason).toHaveValue(reason);
      await expect(other.reason).toBeEnabled();
    });

    test("An accept whose key never answers, and Try again", async ({ page }) => {
      const ruling = `ruling-the-${who}-accepts-after-a-timeout`;
      const saw = await watch(page);
      await page.goto(waiting);
      const batch = batchOf(page, ruling);
      await batch.button("Accept").click(SENT);
      const box = batch.section.locator(".box.asking.ended");
      await expect(box).toContainText("The signature timed out.", { timeout: 15_000 });
      await expect(box).toContainText("no accept was written");
      await nothingLeft();
      // Try again holds the page as the batch's own form does.
      fresh();
      await box.getByRole("button", { name: "Try again" }).click(SENT);
      await expect
        .poll(() => saw.asking)
        .toContain(`${ruling}: Touch your security key to sign the accept.`);
      expect(saw.disabled[claimBatch]).toBe(true);
      await touchWhenAsked();
      await expect(page).toHaveURL(`${waiting}#${ruling}`);
      await expect(page.locator(`section#${ruling}`)).toHaveCount(0);
    });

    test.describe("with the script off", () => {
      test.use({ javaScriptEnabled: false });

      test("A note on a claim's page sent with the script off", async ({ page }) => {
        await page.goto(claim);
        const two = formOf(page, 2);
        await two.summary.click();
        await expect(two.form.locator(".touch")).toHaveText(
          "Your security key will ask for a touch.",
        );
        const words = `Sent with no script, on the ${who}.`;
        await two.words.fill(words);
        await two.send.click(SENT);
        await touchWhenAsked();
        await expect(page).toHaveURL(`${claim}#p2`);
        await expect(notesAt(page, 2).filter({ hasText: words })).toHaveCount(1);
      });

      test("An accept sent with the script off", async ({ page }) => {
        const ruling = `ruling-the-${who}-accepts-with-no-script`;
        await page.goto(waiting);
        const batch = batchOf(page, ruling);
        await expect(batch.section.locator("form.round .touch")).toHaveText(
          "Your security key will ask for a touch.",
        );
        await batch.button("Accept").click(SENT);
        await touchWhenAsked();
        await expect(page).toHaveURL(`${waiting}#${ruling}`);
        await expect(page.locator(`section#${ruling}`)).toHaveCount(0);
      });
    });
  });
}
