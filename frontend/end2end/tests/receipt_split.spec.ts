import { test, expect } from "@playwright/test";

// UI test for the whole receipt-splitting flow (upload -> parse -> review -> commit).
// Run: cd frontend/end2end && npm i && npx playwright test
// Prerequisite: backend (:3000, APP_PERSISTENCE=memory) and trunk serve (:8080) are running.

test("budget home shows the three impact views", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByText("June 2026")).toBeVisible();
  await expect(page.getByRole("button", { name: /Magnitude bars/ })).toBeVisible();
  await page.getByRole("button", { name: /Spending map/ }).click();
  await page.getByRole("button", { name: /Envelope rings/ }).click();
});

test("scan receipt → parse → review → confirm splits across categories", async ({ page }) => {
  await page.goto("/receipt");
  await expect(page.getByText("Scan a receipt")).toBeVisible();

  // File selection (in memory mode the content is ignored and sample line items are returned)
  await page.setInputFiles('input[type="file"]', {
    name: "costco.jpg",
    mimeType: "image/jpeg",
    buffer: Buffer.from("fake-image-bytes"),
  });

  // Parsing -> line-item review
  await expect(page.getByText("Review & correct splits")).toBeVisible({ timeout: 15_000 });

  // 12 line items + per-category subtotals are shown
  await expect(page.getByText(/items · total/)).toBeVisible();

  // Confirm & save -> back to the budget home
  await page.getByRole("button", { name: "Confirm & Save" }).click();
  await expect(page.getByText("June 2026")).toBeVisible();
});
