import { defineConfig, devices } from "@playwright/test";

const port = Number(process.env.UI_PORT ?? 8790);

export default defineConfig({
  testDir: "specs",
  // Tests share one seeded database and some of them write to it.
  fullyParallel: false,
  workers: 1,
  retries: process.env.CI ? 1 : 0,
  reporter: [["list"], ["html", { open: "never" }]],
  use: {
    baseURL: `http://localhost:${port}`,
    ...devices["iPhone 13"],
    browserName: "chromium",
    trace: "retain-on-failure",
    screenshot: "only-on-failure",
  },
  webServer: {
    command: "./serve.sh",
    url: `http://localhost:${port}/health`,
    timeout: 300_000,
    reuseExistingServer: false,
    stdout: "ignore",
    stderr: "pipe",
  },
});
