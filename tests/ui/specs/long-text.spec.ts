import { test } from "@playwright/test";
import { LONG, expectNoOverflow, signIn } from "./helpers";

// Regression: one long word in a goal, entry or reflection ran out of its card.
test("long member text stays inside the column everywhere", async ({ browser, baseURL }) => {
  const member = await browser.newContext();
  await signIn(member, baseURL!, "daniel");
  const page = await member.newPage();

  await page.goto("/goals");
  await page.getByLabel("A goal").fill(LONG);
  await page.getByRole("button", { name: "Add goal" }).click();

  await page.goto("/log?type=verse");
  await page.locator("#value").fill(LONG.slice(0, 100));
  await page.locator("#reflection").fill(`${LONG} ${LONG}`);
  await page.getByRole("button", { name: "Save" }).click();

  for (const path of ["/", "/goals", "/cg", "/mylog", "/quiz", "/areas/word"]) {
    await page.goto(path);
    await expectNoOverflow(page);
  }

  const cgl = await browser.newContext();
  await signIn(cgl, baseURL!, "grace");
  const leader = await cgl.newPage();
  for (const path of ["/", "/cg", "/members/daniel", "/areas/word?for=daniel"]) {
    await leader.goto(path);
    await expectNoOverflow(leader);
  }
});
