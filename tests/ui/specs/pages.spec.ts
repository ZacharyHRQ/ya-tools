import { expect, test } from "@playwright/test";
import { expectNoOverflow, signIn, watchErrors } from "./helpers";

const PAGES: Record<string, string[]> = {
  daniel: ["/", "/mylog", "/log", "/checkin", "/goals", "/cg", "/areas/word", "/library",
    "/library/stages/1", "/library/stages/4", "/library/verses", "/library/books", "/quiz", "/guide"],
  grace: ["/", "/members", "/members/daniel", "/areas/word?for=daniel", "/journey", "/mylog", "/cg", "/library"],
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

test("tabs mark the current page", async ({ page, context, baseURL }) => {
  await signIn(context, baseURL!, "daniel");
  await page.goto("/library");
  const current = page.locator('nav.tabs a[aria-current="page"]');
  await expect(current).toHaveCount(1);
  await expect(current).toHaveText(/Library/);
});
