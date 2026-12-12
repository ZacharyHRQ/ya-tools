import { expect, test } from "@playwright/test";
import { signIn } from "./helpers";

test.describe("member", () => {
  test.beforeEach(async ({ context, baseURL }) => signIn(context, baseURL!, "daniel"));

  test("one-tap log from the journey", async ({ page }) => {
    await page.goto("/");
    await page.locator(".quick .pill").first().click();
    await expect(page.locator(".flash")).toContainText("Logged");
  });

  test("weekly check-in", async ({ page }) => {
    await page.goto("/checkin");
    await page.locator("label.check").first().click();
    const detail = page.locator(".detail-field:visible input");
    if (await detail.count()) await detail.first().fill("Acts");
    await page.getByRole("button", { name: "Log my week" }).click();
    await expect(page.locator(".flash")).toHaveText("Thanks! Your week is logged.");
  });

  test("check-in with nothing ticked asks for something", async ({ page }) => {
    await page.goto("/checkin");
    await page.getByRole("button", { name: "Log my week" }).click();
    await expect(page.locator(".flash")).toHaveText("Tick at least one thing you did this week.");
  });

  test("add a goal and mark it done", async ({ page }) => {
    const goal = `Read Ruth ${Date.now()}`;
    await page.goto("/goals");
    await page.getByLabel("A goal").fill(goal);
    await page.getByRole("button", { name: "Add goal" }).click();
    const row = page.locator(".goals .row", { hasText: goal });
    await expect(row).toBeVisible();
    await row.getByRole("button", { name: "Done" }).click();
    await expect(page.locator(".goals .row", { hasText: goal })).toContainText("done");
  });

  test("log a verse with a shared reflection; it shows on Our CG", async ({ page }) => {
    const thought = `Thankful today ${Date.now()}`;
    await page.goto("/log?type=verse");
    await page.locator("#value").fill("Psalm 23:1");
    await page.locator("#reflection").fill(thought);
    await page.getByRole("button", { name: "Save" }).click();
    await expect(page.locator(".flash")).toContainText("Logged");
    await page.goto("/cg");
    await expect(page.getByText(thought)).toBeVisible();
  });
});

test("CGL confirms a waiting item", async ({ page, context, baseURL }) => {
  await signIn(context, baseURL!, "grace");
  await page.goto("/");
  const confirm = page.getByRole("button", { name: "Confirm", exact: true });
  const before = await confirm.count();
  test.skip(before === 0, "nothing waiting in the seed");
  await confirm.first().click();
  await expect(page.locator(".flash")).toHaveText("Confirmed.");
  await expect(page.getByRole("button", { name: "Confirm", exact: true })).toHaveCount(before - 1);
});
