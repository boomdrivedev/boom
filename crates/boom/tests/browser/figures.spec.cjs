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
