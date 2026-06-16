import { defineConfig, devices } from "@playwright/test";

// (3) E2E (Playwright): drives the real app to verify the whole receipt-splitting flow.
// Prerequisite: backend (:3000) and trunk serve (:8080) are running.
export default defineConfig({
  testDir: "./tests",
  timeout: 30_000,
  fullyParallel: true,
  reporter: "list",
  use: {
    baseURL: "http://127.0.0.1:8080",
    trace: "on-first-retry",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  // To auto-start locally, enable webServer:
  // webServer: { command: "trunk serve", url: "http://127.0.0.1:8080", reuseExistingServer: true },
});
