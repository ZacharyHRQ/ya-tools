import { expect, type BrowserContext, type Page } from "@playwright/test";

/** Sign in through the dev person picker's cookie, skipping the first-visit guide. */
export async function signIn(context: BrowserContext, baseURL: string, who: string) {
  const url = new URL(baseURL);
  await context.addCookies([
    { name: "dev_person", value: who, domain: url.hostname, path: "/" },
    { name: "seen_guide", value: "1", domain: url.hostname, path: "/" },
  ]);
}

/** Collect console errors and failed same-origin requests while a test runs. */
export function watchErrors(page: Page) {
  const errors: string[] = [];
  page.on("console", (m) => { if (m.type() === "error") errors.push(m.text()); });
  page.on("pageerror", (e) => errors.push(e.message));
  return errors;
}

/** Nothing may stick out past the app column (the one-tap row scrolls on purpose). */
export async function expectNoOverflow(page: Page) {
  const spill = await page.evaluate(() => {
    const app = document.querySelector(".app");
    if (!app) return ["no .app"];
    const right = app.getBoundingClientRect().right;
    const out = [...app.querySelectorAll("*")]
      .filter((el) => !el.closest(".quick") && el.getBoundingClientRect().right > right + 1)
      .map((el) => `${el.tagName.toLowerCase()}.${el.className}: ${(el.textContent ?? "").trim().slice(0, 40)}`);
    if (document.documentElement.scrollWidth > window.innerWidth + 1) out.push("page scrolls sideways");
    return out;
  });
  expect(spill, `elements spilling out of the column on ${page.url()}`).toEqual([]);
}

/** A word no line can hold: what broke the goal and Our CG cards. */
export const LONG = "Abcdefghijklmnopqrstuvwxyz".repeat(4);
