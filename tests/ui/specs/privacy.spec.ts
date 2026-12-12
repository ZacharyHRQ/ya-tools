import { expect, test } from "@playwright/test";
import { signIn } from "./helpers";

// Members see only their own journey; the server refuses, not just the UI (CLAUDE.md).
test.describe("a member", () => {
  test.beforeEach(async ({ context, baseURL }) => signIn(context, baseURL!, "daniel"));

  for (const path of ["/members", "/members/priya", "/areas/word?for=priya"]) {
    test(`cannot open ${path}`, async ({ page }) => {
      const res = await page.goto(path);
      expect(res?.status()).toBe(404);
      await expect(page.getByText("There's nothing here, or it isn't yours to see.")).toBeVisible();
    });
  }

  test("has no Members tab", async ({ page }) => {
    await page.goto("/");
    await expect(page.locator("nav.tabs")).not.toContainText("Members");
  });
});

test("a CGL can open a member of their CG", async ({ page, context, baseURL }) => {
  await signIn(context, baseURL!, "grace");
  const res = await page.goto("/members/daniel");
  expect(res?.status()).toBe(200);
  await expect(page.locator("h1")).toContainText("Daniel");
});

test("someone unknown is sent to the person picker", async ({ page }) => {
  await page.goto("/");
  await expect(page).toHaveURL(/\/dev\/as/);
});
