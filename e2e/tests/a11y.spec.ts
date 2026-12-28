import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import {
  expectVisualTheme,
  loginAsAdmin,
  primeUiPrefs,
  waitForAdminAxeReady,
} from "./helpers";

/** FM-019 S33 + FM-031: axe in Playwright (complements pa11y CI). */
type AxeViolation = {
  id: string;
  impact?: string | null;
  nodes: { target: string[] }[];
};
const criticalAndSerious = (violations: AxeViolation[]) =>
  violations.filter((v) => v.impact === "critical" || v.impact === "serious");
/** Rule ids + first targets, so a red CI annotation names the actual
 * axe rules instead of only the page (CI #1815 a11y blindness). */
const violationSummary = (violations: AxeViolation[]) =>
  criticalAndSerious(violations)
    .map(
      (v) =>
        `${v.id}(${v.impact}) x${v.nodes.length} e.g. ${v.nodes[0]?.target.join(" ")}`,
    )
    .join("; ");

const AXE_TAGS = [
  "wcag2a",
  "wcag2aa",
  "wcag21a",
  "wcag21aa",
  "wcag22aa",
];

/** FM-031: Topcoat admin routes (aligned with `bin/pa11y-ci.sh` ADMIN_URLS); waitFor = Topcoat content region (TC-9d). */
const ADMIN_AXE_PAGES: { path: string; waitFor: string }[] = [
  { path: "/admin/users", waitFor: "#users-list" },
  { path: "/admin/security", waitFor: "#security-content" },
  { path: "/admin/config", waitFor: "#config-content" },
  { path: "/admin/tenants", waitFor: "#data" },
  /** PH-S45: audit filters + table enhance; settled via `waitForAdminAxeReady`. */
  { path: "/admin/audit", waitFor: "#data" },
  { path: "/admin/monitoring", waitFor: "#monitoring-dashboards" },
  { path: "/admin/instances", waitFor: "#data" },
  { path: "/admin/topology", waitFor: "#topology-nodes-list" },
  { path: "/admin/vm", waitFor: "#data" },
  { path: "/admin/workers", waitFor: "#data" },
  { path: "/admin/jobs", waitFor: "#jobs-list" },
  {
    path: "/admin/updates-compat",
    waitFor: "#updates-compat-panel",
  },
  {
    path: "/admin/network-profiles",
    waitFor: "#data",
  },
  {
    path: "/admin/seed-inventory",
    waitFor: "#data",
  },
  {
    path: "/admin/security-advisories",
    waitFor: "#data",
  },
  {
    path: "/admin/payout-batch",
    waitFor: "#data",
  },
  { path: "/admin/libs", waitFor: "#libraries-list" },
  { path: "/admin/raid", waitFor: "#raid-admin" },
];

/** PH-S14: representative pages for high-contrast axe (login + admin shell). */
const HC_AXE_PAGES: {
  path: string;
  waitFor: string;
  auth?: boolean;
}[] = [
  { path: "/ui/login", waitFor: "#loginForm", auth: false },
  { path: "/admin/users", waitFor: "#users-list", auth: true },
  { path: "/admin/monitoring", waitFor: "#monitoring-dashboards", auth: true },
  { path: "/admin/config", waitFor: "#config-content", auth: true },
  { path: "/admin/jobs", waitFor: "#jobs-list", auth: true },
  { path: "/admin/tenants", waitFor: "#data", auth: true },
];

test.describe("axe accessibility (S33, FM-031)", () => {
  test("login page — no critical/serious violations", async ({ page }) => {
    await page.goto("/ui/login");
    const results = await new AxeBuilder({ page }).withTags(AXE_TAGS).analyze();
    expect(criticalAndSerious(results.violations), violationSummary(results.violations)).toEqual([]);
  });

  for (const { path, waitFor } of ADMIN_AXE_PAGES) {
    test(`admin ${path} — no critical/serious violations`, async ({ page }) => {
      await loginAsAdmin(page);
      await page.goto(path);
      await page.locator(waitFor).waitFor({ state: "visible", timeout: 20_000 });
      await waitForAdminAxeReady(page, waitFor);
      const results = await new AxeBuilder({ page })
        .withTags(AXE_TAGS)
        .exclude('#poolai-bootstrap-banner-host[hidden]')
        .analyze();
      expect(criticalAndSerious(results.violations), violationSummary(results.violations)).toEqual([]);
    });
  }
});

test.describe("axe high-contrast color-contrast (PH-S14)", () => {
  for (const { path, waitFor, auth = false } of HC_AXE_PAGES) {
    test(`${path} high-contrast — no critical/serious contrast violations`, async ({
      page,
    }) => {
      await primeUiPrefs(page, { theme: "high-contrast" });
      if (auth) {
        await loginAsAdmin(page, { theme: "high-contrast" });
      }
      await page.goto(path);
      await page.locator(waitFor).waitFor({ state: "visible", timeout: 20_000 });
      // TC-9d theme/i18n parity: the Topcoat chrome reads the primed
      // poolai_theme preference, so axe checks the real high-contrast
      // rendering, not the unstyled DOM.
      await expectVisualTheme(page, "high-contrast");
      if (auth) {
        await waitForAdminAxeReady(page, waitFor);
      }
      const results = await new AxeBuilder({ page })
        .withTags(AXE_TAGS)
        .withRules(["color-contrast"])
        .exclude('#poolai-bootstrap-banner-host[hidden]')
        .analyze();
      expect(criticalAndSerious(results.violations), violationSummary(results.violations)).toEqual([]);
    });
  }
});

const visionUrl =
  process.env.POOLAI_VISION_URL ??
  "http://127.0.0.1:8765/docs/vision/index.html";

test.describe("axe vision map (PH-S1051)", () => {
  test("vision index — no critical/serious violations", async ({ page }) => {
    test.skip(
      process.env.POOLAI_VISION_SKIP === "1",
      "vision server not started",
    );
    try {
      await page.goto(visionUrl, { waitUntil: "domcontentloaded", timeout: 15_000 });
    } catch {
      test.skip(true, "vision server unavailable");
    }
    await expect(page.locator("h1")).toBeVisible({ timeout: 20_000 });
    const results = await new AxeBuilder({ page })
      .withTags(AXE_TAGS)
      .exclude("#map-starfield, .map-orbit-layer")
      .analyze();
    expect(criticalAndSerious(results.violations), violationSummary(results.violations)).toEqual([]);
  });
});
