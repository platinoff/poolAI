import { test, expect } from "@playwright/test";
import { loginAsAdmin } from "./helpers";

test.describe("PoolAI UI smoke (S23)", () => {
  test("login → dashboard → admin users", async ({ page }) => {
    await loginAsAdmin(page);

    await page.goto("/admin/users");
    await expect(page.locator("#users-list")).toBeVisible({ timeout: 20_000 });
    // Topcoat users page renders a plain table (TC-9d), no legacy shell.
    await expect(page.locator("#users-list table")).toBeVisible();
  });
});
