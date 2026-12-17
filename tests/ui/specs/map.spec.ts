import { expect, test, type Page } from "@playwright/test";
import { expectNoOverflow, signIn, watchErrors } from "./helpers";

// Design 020: the journey map on home and the stage pages it opens.

const STAGES = ["Starting Out", "Growing in Devotion", "Expanding Your Reach", "Becoming a Multiplying Disciple"];

test.describe("journey map", () => {
  test.beforeEach(async ({ context, baseURL }) => signIn(context, baseURL!, "daniel"));

  for (const [i, name] of STAGES.entries()) {
    test(`stage ${i + 1} opens by tap and by keyboard`, async ({ page }) => {
      const errors = watchErrors(page);
      const pin = page.locator(".map-pins a").nth(i);
      await page.goto("/");
      await pin.locator(".map-label").click();
      await expect(page).toHaveURL(new RegExp(`/library/stages/${i + 1}$`));
      await expect(page.locator("h1")).toHaveText(name);
      await page.goBack();
      await expect(page.locator(".journey-map")).toBeVisible();

      await pin.focus();
      await page.keyboard.press("Enter");
      await expect(page.locator("h1")).toHaveText(name);
      await page.getByRole("link", { name: "Back to my map" }).click();
      await expect(page.locator(".journey-map")).toBeVisible();
      expect(errors).toEqual([]);
    });
  }

  test("marks one place and shows the next step without scrolling", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/");
    await expect(page.locator('.map-pins a[aria-current="step"]')).toHaveCount(1);
    const loaded = await page.locator(".journey-map img").evaluate((i: HTMLImageElement) => i.decode().then(() => i.naturalWidth));
    expect(loaded).toBeGreaterThan(0);
    const next = (await page.locator(".map-next").boundingBox())!;
    const bar = (await page.locator("nav.tabs").boundingBox())!;
    expect(next.y + next.height).toBeLessThanOrEqual(bar.y);
    await page.locator(".map-next").click();
    await expect(page).toHaveURL(/\/log\?/);
  });

  for (const width of [320, 390, 440]) {
    test(`labels stay apart at ${width}px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 844 });
      await page.goto("/");
      await expectNoOverflow(page);
      expect(await overlaps(page)).toEqual([]);
    });
  }

  test("labels stay apart with larger text", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/");
    await page.addStyleTag({ content: ".map-stage, .map-here { font-size: 14.4px !important } .map-label b { font-size: 18px !important }" });
    await expectNoOverflow(page);
    expect(await overlaps(page)).toEqual([]);
  });

  test("the stage being worked through is personal; stages ahead are not", async ({ page }) => {
    await page.goto("/library/stages/1");
    await expect(page.locator(".stage-meter")).toContainText("of 8 categories reached so far");
    await expect(page.locator(".stage-scene svg")).toHaveCount(1);
    await page.goto("/library/stages/3");
    await expect(page.locator(".stage-meter, .stage-mark, .stage-log, .stage-scene svg")).toHaveCount(0);
  });
});

test("the marker and companions follow a member through every stage", async ({ browser, page, context, baseURL }) => {
  // Elijah logs for Caleb, so every entry counts at once.
  await signIn(context, baseURL!, "caleb");
  const leader = await browser.newContext();
  await signIn(leader, baseURL!, "elijah");
  const today = new Date().toLocaleDateString("en-CA", { timeZone: "Asia/Singapore" });
  let n = 0;
  const log = async (entries: string[]) => {
    for (const entry of entries) {
      const [type, value] = entry.split("=");
      const res = await leader.request.post("/log", {
        form: { for: "caleb", type, date: today, request_key: `map-${Date.now()}-${n++}`, ...(value ? { value } : {}) },
        headers: { Origin: baseURL! },
        maxRedirects: 0,
      });
      expect(res.headers().location, entry).toContain("m=logged");
    }
  };
  const isAt = async (stage: number) => {
    for (const width of [320, 390]) {
      await page.setViewportSize({ width, height: 844 });
      await page.goto("/");
      await expect(page.locator(".here .map-stage")).toHaveText(`Stage ${stage}`);
      expect(await overlaps(page), `stage ${stage} at ${width}px`).toEqual([]);
      await page.goto(`/library/stages/${stage}`);
      await expect(page.locator(".stage-scene svg")).toHaveCount(1);
    }
  };
  const verses = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, i) => `verse=John ${from + i}:1`);

  await isAt(1);
  await log(["gospel=Mark", ...verses(1, 2), "served=CG", "served=Zone", "begin=Begin 1", "pnp", "lesson=One", "beyond", "gw_event", "invite"]);
  await isAt(2);
  await log(["gospel=Matthew", "gospel=Luke", "gospel=John", ...verses(3, 4), "served=Sunday Service", "begin=Begin 2",
    "pnp", "pnp", "lesson=Two", "lesson=Three", "gw_event", "invite"]);
  await isAt(3);
  await log(["book=Acts", "book=Romans", ...verses(5, 6), "begin=Begin 3", ...Array(5).fill("pnp"), "equipping_module=One",
    "trip=Cambodia", "bc_project", "invite", "invitee_joined"]);
  await isAt(4);
  await expect(page.locator(".stage-meter")).toContainText("of 8 categories");

  await log(["book=Proverbs", ...verses(7, 8), "begin_taught=Begin 1", "pnp", "pnp", ...Array(7).fill("lesson=More"),
    "trip=Batam", "invitee_joined", "baptised"]);
  await isAt(4);
  await page.goto("/");
  await expect(page.locator(".map-walk")).toBeVisible();
  await expect(page.locator(".map-next")).toHaveCount(0);
  await leader.close();
});

test("two people see only their own progress on the same stage page", async ({ browser, baseURL }) => {
  const read = async (who: string) => {
    const context = await browser.newContext();
    await signIn(context, baseURL!, who);
    const page = await context.newPage();
    await page.goto("/library/stages/1?for=daniel");
    const html = await page.content();
    await context.close();
    return html;
  };
  const priya = await read("priya");
  expect(priya).toContain("for=priya");
  expect(priya).not.toContain("for=daniel");
  expect(priya).toContain("0 of 8 categories");
  expect(await read("daniel")).not.toContain("0 of 8 categories");
});

test("a stage page says what is waiting and what was reached last year", async ({ page, context, baseURL }) => {
  await signIn(context, baseURL!, "hannah");
  const today = new Date().toLocaleDateString("en-CA", { timeZone: "Asia/Singapore" });
  const lastYear = `${Number(today.slice(0, 4)) - 1}-06-01`;
  for (const [type, value, date] of [["gospel", "Mark", today], ["lesson", "One", lastYear], ["gave", "≥10% of income", lastYear]]) {
    const res = await page.request.post("/log", {
      form: { for: "hannah", type, value, date, request_key: `stage-${type}-${Date.now()}` },
      headers: { Origin: baseURL! },
      maxRedirects: 0,
    });
    expect(res.status(), type).toBe(303);
  }
  await page.goto("/library/stages/1");
  const area = (name: string) => page.locator(".expect > div").filter({ has: page.locator("dt", { hasText: name }) });
  await expect(area("Growing in Word")).toContainText("1 waiting to share with Elijah");
  await expect(area("Growing in Word").getByRole("link")).toHaveAttribute("href", /type=verse/);
  await expect(area("Equipping")).toContainText("Reached last year");
  await expect(area("Giving")).toContainText("Only you can see this");
  await expect(area("Giving")).not.toContainText("Reached");
  await expect(area("Giving").getByRole("link")).toHaveText("Log");
});

test("a leader sees the overall stage, not a map, for a member", async ({ page, context, baseURL }) => {
  await signIn(context, baseURL!, "grace");
  await page.goto("/members/daniel");
  await expect(page.locator(".journey-map")).toHaveCount(0);
  await expect(page.locator(".overall")).toBeVisible();
  await page.goto("/journey");
  await expect(page.locator(".journey-map")).toBeVisible();
});

/** Labels, pins and the companions that cover one another. */
async function overlaps(page: Page) {
  return page.evaluate(() => {
    const boxes = [...document.querySelectorAll(".map-label, .map-pin, .map-walk > g, .map-next")].map((el) => ({
      name: `${el.getAttribute("class") ?? el.tagName} ${(el.textContent ?? "").trim().replace(/\s+/g, " ").slice(0, 30)}`,
      r: el.getBoundingClientRect(),
    }));
    const out: string[] = [];
    // Pins have see-through corners, so a few pixels of touching boxes is fine.
    const slack = 4;
    boxes.forEach((a, i) =>
      boxes.slice(i + 1).forEach((b) => {
        const w = Math.min(a.r.right, b.r.right) - Math.max(a.r.left, b.r.left);
        const h = Math.min(a.r.bottom, b.r.bottom) - Math.max(a.r.top, b.r.top);
        if (w > slack && h > slack) out.push(`${a.name} / ${b.name}`);
      }),
    );
    return out;
  });
}
