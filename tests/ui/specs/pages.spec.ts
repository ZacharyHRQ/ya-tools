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

test("Two.js & Anime.js storyboard assets load cleanly and respect prefers-reduced-motion", async ({ page, context, baseURL }) => {
  await signIn(context, baseURL!, "daniel");
  const errors = watchErrors(page);
  const res = await page.goto("/");
  expect(res?.status()).toBe(200);
  const animeRes = await page.request.get("/assets/anime.umd.min.js");
  expect(animeRes.status()).toBe(200);
  const twoRes = await page.request.get("/assets/two.min.js");
  expect(twoRes.status()).toBe(200);
  const motionRes = await page.request.get("/assets/motion.js");
  expect(motionRes.status()).toBe(200);

  await expect(page.locator(".storyboard-stage")).toBeVisible();
  await expect(page.locator("#node-sheet")).toHaveAttribute("closedby", "any");
  const toggleBtn = page.locator("#sb-motion-toggle");
  await expect(toggleBtn).toBeVisible();
  await expect(toggleBtn).toHaveText("Pause scene");
  await toggleBtn.click();
  await expect(toggleBtn).toHaveText("Play scene");
  await toggleBtn.click();
  await expect(toggleBtn).toHaveText("Pause scene");
  const state = await page.evaluate(() => ({
    version: (window as unknown as { anime?: { version?: string } }).anime?.version,
    hasTwo: typeof (window as unknown as { Two?: unknown }).Two === "function",
    hasMotionClass: document.documentElement.classList.contains("js-motion"),
    roadPath: document.getElementById("road-base-path")?.getAttribute("d") ?? "",
  }));
  expect(state.version).toBe("5.0.1");
  expect(state.hasTwo).toBe(true);
  expect(state.hasMotionClass).toBe(true);
  expect(state.roadPath.length).toBeGreaterThan(20);
  await expectNoOverflow(page);
  expect(errors).toEqual([]);

  await page.emulateMedia({ reducedMotion: "reduce" });
  const r2 = await page.goto("/");
  expect(r2?.status()).toBe(200);
  const hasMotionReduced = await page.evaluate(() => document.documentElement.classList.contains("js-motion"));
  expect(hasMotionReduced).toBe(false);
  expect(errors).toEqual([]);
});
