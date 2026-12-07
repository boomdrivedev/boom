// What boom's page script does in a browser, the viewer of the figures and
// the keys of the page, each a test of its own, against the `boom page`
// that BOOM_PAGE_BASE names: the book gives `the-drives-log`,
// `boom-end-to-end` and `change-records` in that order, and
// `boom-end-to-end` holds three diagrams between paragraphs long enough to
// scroll (`page::the_figures_in_a_browser`).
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

// The place that the viewer gives.
const placeOf = (page) => page.locator("dialog.viewer .place");

test("The arrow keys in the viewer", async ({ page }) => {
  const diagrams = await drawn(page);
  await diagrams.nth(0).click();
  await shows(page, 1);
  await expect(placeOf(page)).toHaveText("1 of 3");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowLeft");
  await shows(page, 2);
  await expect(placeOf(page)).toHaveText("2 of 3");
});

// A swipe on the touch screen from `from` to `to`, each `[x, y]` in CSS
// pixels of the window, as the browser takes a finger's moves.
const swipe = async (page, from, to) => {
  const touchscreen = await page.context().newCDPSession(page);
  const steps = 5;
  await touchscreen.send("Input.dispatchTouchEvent", {
    type: "touchStart",
    touchPoints: [{ x: from[0], y: from[1] }],
  });
  for (let n = 1; n <= steps; n += 1) {
    await touchscreen.send("Input.dispatchTouchEvent", {
      type: "touchMove",
      touchPoints: [
        {
          x: from[0] + ((to[0] - from[0]) * n) / steps,
          y: from[1] + ((to[1] - from[1]) * n) / steps,
        },
      ],
    });
  }
  await touchscreen.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
  await touchscreen.detach();
};

test.describe("on a touch screen", () => {
  test.use({ hasTouch: true });

  test("A swipe", async ({ page }) => {
    const diagrams = await drawn(page);
    await diagrams.nth(0).tap();
    await shows(page, 1);
    const window = page.viewportSize();
    const middle = window.height / 2;
    await swipe(page, [window.width * 0.7, middle], [window.width * 0.3, middle + 10]);
    await shows(page, 2);
    await expect(placeOf(page)).toHaveText("2 of 3");
    await swipe(page, [window.width * 0.3, middle], [window.width * 0.7, middle]);
    await shows(page, 1);
    await expect(placeOf(page)).toHaveText("1 of 3");
    await expect(viewerOf(page).dialog).toBeVisible();
  });
});

test("The viewer's buttons", async ({ page }) => {
  const diagrams = await drawn(page);
  await diagrams.nth(1).click();
  await shows(page, 2);
  const { dialog } = viewerOf(page);
  await dialog.getByRole("button", { name: "Next figure" }).click();
  await shows(page, 3);
  await dialog.getByRole("button", { name: "Previous figure" }).click();
  await dialog.getByRole("button", { name: "Previous figure" }).click();
  await shows(page, 1);
  await expect(placeOf(page)).toHaveText("1 of 3");
});

test("A step past the last figure", async ({ page }) => {
  const diagrams = await drawn(page);
  await expect(page.locator('nav.book a[rel="next"]')).toHaveCount(1);
  await diagrams.nth(2).click();
  await shows(page, 3);
  await page.keyboard.press("ArrowRight");
  await page.waitForTimeout(300);
  await shows(page, 3);
  await expect(placeOf(page)).toHaveText("3 of 3");
  expect(page.url()).toBe(narrative("boom-end-to-end"));
});

test("The control shows the first figure", async ({ page }) => {
  await drawn(page);
  await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight));
  const control = page.getByRole("button", { name: "Figures" });
  await expect(control).toBeVisible();
  await expect(control).toBeInViewport();
  await control.click();
  await shows(page, 1);
  await expect(placeOf(page)).toHaveText("1 of 3");
});

// Waits long enough for a page that a key opened to start loading, and
// asserts that the browser is still on `name`'s page.
const staysOn = async (page, name) => {
  await page.waitForTimeout(300);
  expect(page.url()).toBe(narrative(name));
};

test("Right opens the narrative after", async ({ page }) => {
  await page.goto(narrative("boom-end-to-end"));
  await page.keyboard.press("ArrowRight");
  await page.waitForURL(narrative("change-records"));
});

test("Left opens the narrative before", async ({ page }) => {
  await page.goto(narrative("boom-end-to-end"));
  await page.keyboard.press("ArrowLeft");
  await page.waitForURL(narrative("the-drives-log"));
});

test("Left on the first narrative", async ({ page }) => {
  await page.goto(narrative("the-drives-log"));
  await expect(page.locator('a[rel="prev"]')).toHaveCount(0);
  await page.keyboard.press("ArrowLeft");
  await staysOn(page, "the-drives-log");
});

test("The keys of the search", async ({ page }) => {
  const search = page.locator('input[name="q"]');
  for (const key of ["/", "s"]) {
    await page.goto(narrative("boom-end-to-end"));
    await expect(search).not.toBeFocused();
    await page.keyboard.press(key);
    await expect(search).toBeFocused();
    await expect(search).toHaveValue("");
  }
});

test("A key in a field", async ({ page }) => {
  await page.goto(narrative("boom-end-to-end"));
  const search = page.locator('input[name="q"]');
  await search.focus();
  await page.keyboard.type("s");
  await page.keyboard.press("ArrowRight");
  await expect(search).toHaveValue("s");
  await staysOn(page, "boom-end-to-end");
});

test("A key with Control held", async ({ page }) => {
  await page.goto(narrative("boom-end-to-end"));
  await page.keyboard.press("Control+ArrowRight");
  await staysOn(page, "boom-end-to-end");
});

// What the page keeps in the browser for its origin: its local and
// session storage, its databases and its cookies.
const kept = async (page) => ({
  ...(await page.evaluate(async () => ({
    local: localStorage.length,
    session: sessionStorage.length,
    databases: (await indexedDB.databases()).length,
    cookie: document.cookie,
  }))),
  cookies: (await page.context().cookies()).length,
});

test("The script reads the page alone", async ({ page }) => {
  const asked = [];
  page.on("request", (request) => asked.push(request.url()));
  const nothing = { local: 0, session: 0, databases: 0, cookie: "", cookies: 0 };
  const diagrams = await drawn(page);
  await diagrams.nth(0).click();
  await shows(page, 1);
  expect(await kept(page)).toEqual(nothing);
  for (const n of [2, 3]) {
    await page.keyboard.press("ArrowRight");
    await shows(page, n);
    expect(await kept(page)).toEqual(nothing);
  }
  await page.keyboard.press("Escape");
  await expect(viewerOf(page).dialog).toBeHidden();
  expect(await kept(page)).toEqual(nothing);
  // The page, then boom's page script and Mermaid's, and nothing else.
  const [first, ...scripts] = asked;
  expect(first).toBe(narrative("boom-end-to-end"));
  expect(scripts).toHaveLength(2);
  expect(scripts).toContain(`${base}/page.js`);
  const mermaid = scripts.filter(
    (url) => url.startsWith(`${base}/mermaid-`) && url.endsWith(".min.js"),
  );
  expect(mermaid).toHaveLength(1);
});
