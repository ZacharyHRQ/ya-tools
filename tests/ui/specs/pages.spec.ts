import { expect, test } from "@playwright/test";
import { expectNoOverflow, signIn, watchErrors } from "./helpers";

const PAGES: Record<string, string[]> = {
  daniel: ["/", "/mylog", "/log", "/checkin", "/goals", "/cg", "/areas/word", "/library",
    "/library/stages/1", "/library/stages/4", "/library/verses", "/library/books", "/quiz", "/guide"],
  grace: ["/", "/members", "/members/daniel", "/areas/word?for=daniel", "/journey", "/mylog", "/cg", "/library"],
  huiting: ["/", "/zone/cgs/hope", "/zone/cgs/joy", "/members/daniel", "/admin", "/journey", "/mylog", "/library"],
};

for (const [who, paths] of Object.entries(PAGES)) {
  test.describe(`${who} pages`, () => {
    test.beforeEach(async ({ context, baseURL }) => signIn(context, baseURL!, who));

    for (const path of paths) {
      test(`${path} loads cleanly`, async ({ page }) => {
        const errors = watchErrors(page);
        const res = await page.goto(path);
        expect(res?.status()).toBe(200);
        await expect(page.locator("h1")).toBeVisible();
        await expect(page.locator("footer.foot")).toContainText("not a competition or a measure of faith");
        await expectNoOverflow(page);
        expect(errors).toEqual([]);
      });
    }
  });
}

test("login page loads cleanly without overflow", async ({ page }) => {
  const errors = watchErrors(page);
  const res = await page.goto("/login");
  expect(res?.status()).toBe(200);
  await expect(page.locator("h1")).toBeVisible();
  await expect(page.locator("footer.foot")).toContainText("not a competition or a measure of faith");
  await expectNoOverflow(page);
  expect(errors).toEqual([]);
});

test("tabs mark the current page", async ({ page, context, baseURL }) => {
  await signIn(context, baseURL!, "daniel");
  await page.goto("/library");
  const current = page.locator('nav.tabs a[aria-current="page"]');
  await expect(current).toHaveCount(1);
  await expect(current).toHaveText(/Library/);
});

test("the tab bar sits at the bottom of the screen and stays there when scrolling", async ({ page, context, baseURL }) => {
  await signIn(context, baseURL!, "daniel");
  await page.goto("/");
  const viewport = page.viewportSize()!;
  const bar = page.locator("nav.tabs");
  const atBottom = async () => {
    const box = (await bar.boundingBox())!;
    expect(Math.abs(box.y + box.height - viewport.height)).toBeLessThanOrEqual(1);
  };
  await atBottom();
  await page.mouse.wheel(0, 2000);
  await atBottom();
  // The last thing on the page can still be scrolled clear of the bar.
  await page.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
  const foot = (await page.locator("footer.foot").boundingBox())!;
  const barTop = (await bar.boundingBox())!.y;
  expect(foot.y + foot.height).toBeLessThanOrEqual(barTop);
});
