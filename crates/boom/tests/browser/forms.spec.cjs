// What a person does with the forms of a claim's page and of the view
// "Waiting on you" in a browser, each a test of its own named by its
// scenario, at the width that BOOM_PAGE_WIDTH names, `phone` or `desktop`,
// against the `boom page --touch-for 4` that BOOM_PAGE_BASE names
// (`page::the_forms_in_a_browser_at_a_phones_width` and
// `page::the_forms_in_a_browser_at_a_desktops_width`):
// BOOM_PAGE_CLAIM, a proposed assumption whose body has three paragraphs
// and which waits as a ruling; the rulings `the-<width>-<use>` that
// `page::the_forms_in_a_browser` proposes, each for the test that names
// it; and chuck's key at BOOM_PAGE_KEY, whose program, key.mjs, signs once
// a test touches it. No key signs a note
// (a-note-takes-no-touch-and-the-end-of-a-round-takes-one,
// boom-pages-own-script-runs-on-a-narratives-page-a-claims-page-and-waiting-on-you,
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

// No act was given to the key's program since the test began.
const noKeyAsked = () => expect(existsSync(`${key}.signing`)).toBe(false);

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
// `disabled`, for each note form and act form, by its place, whether each
// of its controls is disabled; `outside`, each part of a box that
// reaches past the window's width; `refreshes`, the page's refreshes; and
// `asked` whether any page of the tab gave a box since.
const watch = async (page) => {
  const saw = { asking: "", asked: false, disabled: {}, outside: [], refreshes: 0 };
  await page.exposeFunction("boomTestSaw", (now) => {
    Object.assign(saw, now);
    saw.asked ||= now.asking !== "";
  });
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

const VIEWPORTS = {
  phone: { width: 390, height: 844 },
  desktop: { width: 1280, height: 800 },
};
const who = process.env.BOOM_PAGE_WIDTH;
const viewport = VIEWPORTS[who];
if (!viewport) {
  throw new Error(`BOOM_PAGE_WIDTH is ${who}, where it names phone or desktop`);
}

test.describe(`at a ${who}'s width`, () => {
  test.use({ viewport });
  test.beforeEach(fresh);
  test.afterEach(fresh);

  test("A note on a claim's page whose key waits", async ({ page, context }) => {
    const ruling = `ruling-the-${who}-accepts-while-a-note-is-sent`;
    // The claim's page in another tab, with the words of its two notes.
    const other = await context.newPage();
    const saw = await watch(other);
    await other.goto(claim);
    const two = formOf(other, 2);
    await two.summary.click();
    await two.words.fill("Keep these words.");
    const three = formOf(other, 3);
    await three.summary.click();
    const words = `Say what a key signs, on the ${who}.`;
    await three.words.fill(words);

    await page.goto(waiting);
    await batchOf(page, ruling).button("Accept").click(SENT);
    await expect.poll(() => existsSync(`${key}.helper`), { timeout: 10_000 }).toBe(true);
    // The note is written while the key of the accept waits.
    await three.send.click();
    await expect(other).toHaveURL(`${claim}#p3`);
    await expect(notesAt(other, 3).filter({ hasText: words })).toHaveCount(1);
    await expect(two.details).toHaveAttribute("open", "");
    await expect(two.words).toHaveValue("Keep these words.");
    await expect(two.words).toBeEnabled();
    expect(saw.asked).toBe(false);
    // The accept waited on, and its key signs.
    touch();
    await expect(page).toHaveURL(`${waiting}#${ruling}`);
    await expect(page.locator(`section#${ruling}`)).toHaveCount(0);
  });

  // The accept of `ruling` whose key no person touches, up to the box that
  // says that it timed out.
  const timesOut = async (page, ruling) => {
    await page.goto(waiting);
    const batch = batchOf(page, ruling);
    await batch.button("Accept").click(SENT);
    const box = batch.section.locator(".box.asking.ended");
    await expect(box).toContainText("The signature timed out.", { timeout: 15_000 });
    await expect(box).toContainText("no accept was written");
    await expect(box.getByRole("button", { name: "Try again" })).toBeVisible();
    return box;
  };

  // The accept of `ruling` on the view that `page` shows, touched.
  const accepts = async (page, ruling) => {
    await batchOf(page, ruling).button("Accept").click(SENT);
    await touchWhenAsked();
    await expect(page).toHaveURL(`${waiting}#${ruling}`);
    await expect(page.locator(`section#${ruling}`)).toHaveCount(0);
  };

  test("The key free after the timeout", async ({ page }) => {
    await timesOut(page, `ruling-the-${who}-holds-the-key`);
    await nothingLeft();
    fresh();
    await accepts(page, `ruling-the-${who}-takes-the-free-key`);
  });

  test("Another note after the timeout", async ({ page, context }) => {
    await timesOut(page, `ruling-the-${who}-times-out-before-a-note`);
    await nothingLeft();
    fresh();
    const other = await context.newPage();
    await other.goto(claim);
    const one = formOf(other, 1);
    await one.summary.click();
    const words = `After the timeout, on the ${who}.`;
    await one.words.fill(words);
    await one.send.click();
    await expect(notesAt(other, 1).filter({ hasText: words })).toHaveCount(1);
    noKeyAsked();
    await accepts(page, `ruling-the-${who}-accepts-after-a-note`);
  });

  test("Nothing left after a timeout on a claim's page", async ({ page, context }) => {
    const name = `the-${who}-leaves-nothing-running`;
    const box = await timesOut(page, `ruling-${name}`);
    await nothingLeft();
    fresh();
    const other = await context.newPage();
    await other.goto(`${base}/claims/${name}`);
    const statement = formOf(other, 0);
    await statement.summary.click();
    const words = `The key is free, on the ${who}.`;
    await statement.words.fill(words);
    await statement.send.click();
    await expect(notesAt(other, 0).filter({ hasText: words })).toHaveCount(1);
    noKeyAsked();
    // Try again in the ruling's box, with a touch, writes the accept.
    await box.getByRole("button", { name: "Try again" }).click(SENT);
    await touchWhenAsked();
    await expect(page.locator(`section#ruling-${name}`)).toHaveCount(0);
  });

  test("A key that is not plugged in", async ({ page }) => {
    const ruling = `ruling-the-${who}-drops-with-no-key`;
    unplug();
    await page.goto(waiting);
    const batch = batchOf(page, ruling);
    const reason = `The key is out, on the ${who}.`;
    await batch.reason.fill(reason);
    await batch.button("Drop").click(SENT);
    const box = batch.section.locator(".box.asking.ended");
    await expect(box).toContainText(
      "Boom couldn't reach your security key. Check that it's plugged in, then try again.",
    );
    await expect(box).toContainText("Couldn't sign message: device not found");
    await expect(box).toContainText("No drop was written.");
    await expect(box.locator('textarea[name="reason"]')).toHaveValue(reason);
    await expect(box.getByRole("button", { name: "Try again" })).toBeVisible();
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

  test("Try again holds the page", async ({ page }) => {
    const ruling = `ruling-the-${who}-accepts-after-a-timeout`;
    const saw = await watch(page);
    const box = await timesOut(page, ruling);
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

    test("A note sent with the script off", async ({ page }) => {
      await page.goto(claim);
      const two = formOf(page, 2);
      await two.summary.click();
      await expect(two.form.getByText("touch")).toHaveCount(0);
      const words = `Sent with no script, on the ${who}.`;
      await two.words.fill(words);
      await two.send.click();
      await expect(page).toHaveURL(`${claim}#p2`);
      await expect(notesAt(page, 2).filter({ hasText: words })).toHaveCount(1);
      await expect(page.locator(".box.asking")).toHaveCount(0);
      noKeyAsked();
    });

    test("A form sent with the script off", async ({ page }) => {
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
