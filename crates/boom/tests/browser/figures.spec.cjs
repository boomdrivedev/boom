// The scenarios of narrative-page that a browser proves, each a test named
// by its scenario, against the `boom page` that BOOM_PAGE_BASE names: the
// book gives `the-drives-log`, `boom-end-to-end` and `change-records` in
// that order, and `boom-end-to-end` holds three diagrams between
// paragraphs long enough to scroll (`page::the_figures_in_a_browser`).
const { test, expect } = require("@playwright/test");

const base = process.env.BOOM_PAGE_BASE;
if (!base) {
  throw new Error("BOOM_PAGE_BASE names no page: run `boom page` and give its base URL");
}

// The URL of the page of the narrative `name`.
const narrative = (name) => `${base}/n/${name}`;

test.describe("with the script off", () => {
  test.use({ javaScriptEnabled: false });

  test("The page with the script off", async ({ page }) => {
    await page.goto(narrative("boom-end-to-end"));
    const diagrams = page.locator("main pre.mermaid");
    await expect(diagrams).toHaveCount(3);
    await expect(diagrams.nth(0)).toHaveText(/one --> two/);
    await expect(diagrams.nth(0)).toBeVisible();
    await expect(page.locator("button.figures")).toHaveCount(1);
    await expect(page.locator("button.figures")).toBeHidden();
    await page.locator('nav.book a[rel="next"]').click();
    await expect(page).toHaveURL(narrative("change-records"));
  });
});

// Opens the page of `boom-end-to-end` once Mermaid has drawn its three
// diagrams, giving them.
const drawn = async (page) => {
  await page.goto(narrative("boom-end-to-end"));
  const diagrams = page.locator("main pre.mermaid");
  await expect(page.locator("main pre.mermaid svg")).toHaveCount(3);
  return diagrams;
};

// The viewer, its stage and the copy that it shows.
const viewerOf = (page) => {
  const dialog = page.locator("dialog.viewer");
  return { dialog, stage: dialog.locator(".stage"), copy: dialog.locator(".stage > .copy") };
};

// The words of the nodes of each diagram of `boom-end-to-end`, in the
// page's order.
const DIAGRAMS = [
  ["one", "two"],
  ["three", "four"],
  ["five", "six", "seven"],
];

// Waits until the viewer shows the diagram `n`, counted from 1.
const shows = async (page, n) => {
  const { copy } = viewerOf(page);
  await expect(copy).toHaveCount(1);
  await expect(copy.locator(".nodeLabel")).toHaveText(DIAGRAMS[n - 1]);
};

// Whether the viewer's copy fills its stage's width or its height, the
// stage's padding aside.
const fills = (page) =>
  page.evaluate(() => {
    const stage = document.querySelector("dialog.viewer .stage");
    const shown = stage.querySelector(".copy").getBoundingClientRect();
    const style = getComputedStyle(stage);
    const width =
      stage.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    const height =
      stage.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom);
    return Math.abs(shown.width - width) < 1.5 || Math.abs(shown.height - height) < 1.5;
  });

test("A click on a figure", async ({ page }) => {
  const diagrams = await drawn(page);
  await diagrams.nth(1).click();
  const { dialog } = viewerOf(page);
  await expect(dialog).toBeVisible();
  expect(await dialog.evaluate((element) => element.open && element.matches(":modal"))).toBe(true);
  const box = await dialog.boundingBox();
  const window = page.viewportSize();
  expect(box).toEqual({ x: 0, y: 0, width: window.width, height: window.height });
  await shows(page, 2);
  expect(await fills(page)).toBe(true);
});

test("Escape closes the viewer", async ({ page }) => {
  const diagrams = await drawn(page);
  await diagrams.nth(1).scrollIntoViewIfNeeded();
  const before = await page.evaluate(() => window.scrollY);
  expect(before).toBeGreaterThan(0);
  await diagrams.nth(1).click();
  const { dialog, copy } = viewerOf(page);
  await expect(dialog).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(copy).toHaveCount(0);
  expect(await page.evaluate(() => window.scrollY)).toBe(before);
});

test("A click outside the figure", async ({ page }) => {
  const diagrams = await drawn(page);
  await diagrams.nth(0).click();
  const { dialog, stage, copy } = viewerOf(page);
  await expect(dialog).toBeVisible();
  await stage.click({ position: { x: 8, y: 8 } });
  await expect(dialog).toBeHidden();
  await expect(copy).toHaveCount(0);
});

test("The close button", async ({ page }) => {
  const diagrams = await drawn(page);
  await diagrams.nth(0).click();
  const { dialog, copy } = viewerOf(page);
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Close" }).click();
  await expect(dialog).toBeHidden();
  await expect(copy).toHaveCount(0);
});
