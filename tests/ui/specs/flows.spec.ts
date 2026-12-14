import { expect, test } from "@playwright/test";
import { expectNoOverflow, signIn, watchErrors } from "./helpers";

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

test("magic-link login flow signs in and signs out", async ({ page }) => {
  await page.goto("/login");
  await page.locator("#email").fill("daniel@brighton.example");
  await page.getByRole("button", { name: "Send sign-in link" }).click();
  await expect(page.locator("h1")).toContainText("Check your inbox");
  await page.getByRole("link", { name: "Open sign-in link" }).click();
  await expect(page.locator("h1")).toContainText("Welcome back, Daniel");
  await page.getByRole("button", { name: "Complete sign-in" }).click();
  await page.getByRole("link", { name: "Start my journey" }).click();
  await expect(page.locator("h1")).toContainText("Hi Daniel");
  await expect(page.locator(".session-bar")).toContainText("Signed in as Daniel Lim");
  await page.getByRole("button", { name: "Sign out" }).click();
  await expect(page).toHaveURL(/\/login/);
  await expect(page.locator(".flash")).toContainText("signed out");
});

test("Super Admin (Huiting) confirms CGL item and adds a member in Admin", async ({ page, context, baseURL }) => {
  await signIn(context, baseURL!, "huiting");
  await page.goto("/");
  await expect(page.locator(".engage-card")).toContainText("Past 30 days");
  await expect(page.getByText("Psalm 119:105")).toBeVisible();
  await page.getByRole("button", { name: "Confirm", exact: true }).first().click();
  await expect(page.locator(".flash")).toHaveText("Confirmed.");

  await page.goto("/admin");
  await page.locator("summary", { hasText: "New member, CGL, or Zone Leader" }).click();
  await page.locator("#new-name").fill("Rachel UI");
  await page.locator("#new-email").fill(`rachel.ui.${Date.now()}@brighton.example`);
  await page.getByRole("button", { name: "Add person" }).click();
  await expect(page.locator(".flash")).toContainText("Person added");
  await expect(page.getByText("Rachel UI", { exact: true })).toBeVisible();
});

test("member explores the winding stepping-stone trail and bottom sheet", async ({ page, context, baseURL }) => {
  await signIn(context, baseURL!, "daniel");
  const errors = watchErrors(page);
  await page.goto("/");
  await expect(page.locator(".storyboard-stage")).toContainText("Chapter");
  await expect(page.locator(".trail-node.is-current")).toHaveCount(1);

  await page.locator(".trail-node.is-current").click();
  const sheet = page.locator("#node-sheet");
  await expect(sheet).toBeVisible();
  await expect(sheet.locator("#ns-verse")).not.toBeEmpty();
  await expectNoOverflow(page);
  await sheet.getByRole("button", { name: "Close" }).click();
  await expect(sheet).toBeHidden();

  const recall = page.locator(".verse-recall-btn");
  await recall.click();
  await expect(recall).toHaveAttribute("aria-pressed", "true");
  await expect(recall).toContainText("Remembered today");
  expect(errors).toEqual([]);
});

test("4-card story onboarding advances cleanly on /guide?first=1", async ({ page, context, baseURL }) => {
  await signIn(context, baseURL!, "daniel");
  const errors = watchErrors(page);
  await page.goto("/guide?first=1");
  await expect(page.locator("#guide-step-pill")).toHaveText("Step 1 of 4");
  await expectNoOverflow(page);

  for (const step of ["Step 2 of 4", "Step 3 of 4", "Step 4 of 4"]) {
    await page.getByRole("button", { name: "Continue" }).click();
    await expect(page.locator("#guide-step-pill")).toHaveText(step);
    await expectNoOverflow(page);
  }
  await expect(page.getByRole("button", { name: "Continue" })).toBeHidden();
  await page.getByRole("link", { name: "Start my journey" }).click();
  await expect(page.locator("h1")).toContainText("Hi Daniel");
  expect(errors).toEqual([]);
});
