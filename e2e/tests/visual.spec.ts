import { test, expect } from "@playwright/test";
import {
  loginAsAdmin,
  matrixSnapshotName,
  primeUiPrefs,
  expectVisualLang,
  expectVisualTheme,
  TOPOLOGY_VISUAL_MASKS,
  visualMaskLocators,
  waitForAdminContentReady,
  waitForAdminVisualReady,
  waitForVisualSnapshotReady,
  type VisualLang,
  type VisualTheme,
} from "./helpers";

/** Topcoat admin routes (TC-9d); dynamic wire regions masked where noted. Baselines predate the Topcoat DOM and need regeneration in CI/a browser stand. */
const ADMIN_VISUAL_PAGES: Array<{
  path: string;
  name: string;
  content: string;
  masks?: string[];
  afterReady?: string;
}> = [
  {
    path: "/admin",
    name: "dashboard",
    content: "#data",
    masks: ["#metrics-chart", "#active-alerts", "#recent-activity"],
    afterReady: "#data pre",
  },
  {
    path: "/admin/users",
    name: "users",
    content: "#users-list",
  },
  {
    path: "/admin/tenants",
    name: "tenants",
    content: "#data",
  },
  {
    path: "/admin/monitoring",
    name: "monitoring",
    content: "#monitoring-dashboards",
    masks: ["#monitoring-metric-cpu_usage", "#monitoring-metric-memory_usage", "#monitoring-metric-request_rate", "#monitoring-ml-pipelines"],
  },
  {
    path: "/admin/security",
    name: "security",
    content: "#security-content",
  },
  {
    path: "/admin/audit",
    name: "audit",
    content: "#data",
  },
  {
    path: "/admin/raid",
    name: "raid",
    content: "#raid-admin",
    masks: ["#raid-artifacts", "#raid-admin"],
  },
  {
    path: "/admin/workers",
    name: "workers",
    content: "#data",
  },
  {
    path: "/admin/vm",
    name: "vm",
    content: "#data",
  },
  {
    path: "/admin/libs",
    name: "libs",
    content: "#libraries-list",
  },
  {
    path: "/admin/topology",
    name: "topology",
    content: "#topology-nodes-list",
    masks: [...TOPOLOGY_VISUAL_MASKS],
    afterReady: "#topology-graph-svg",
  },
  {
    path: "/admin/config",
    name: "config",
    content: "#config-content",
  },
  {
    path: "/admin/jobs",
    name: "jobs",
    content: "#jobs-list",
  },
  {
    path: "/admin/updates-compat",
    name: "updates-compat",
    content: "#updates-compat-panel",
  },
  {
    path: "/admin/seed-inventory",
    name: "seed-inventory",
    content: "#data",
  },
  {
    path: "/admin/security-advisories",
    name: "security-advisories",
    content: "#data",
  },
];

test.describe("PoolAI admin visual regression (PH-S11)", () => {
  test.beforeEach(async ({ page }) => {
    await loginAsAdmin(page);
  });

  for (const { path, name, content, masks, afterReady } of ADMIN_VISUAL_PAGES) {
    test(`snapshot ${name}`, async ({ page }) => {
      await page.goto(path);
      await waitForAdminVisualReady(page, content, afterReady);
      const mask = masks?.length ? visualMaskLocators(page, masks) : undefined;
      await expect(page.locator("body")).toHaveScreenshot(
        `${name}.png`,
        {
          animations: "disabled",
          mask,
        },
      );
    });
  }
});

test.describe("PoolAI login visual (PH-S11)", () => {
  test("snapshot login page", async ({ page }) => {
    await page.goto("/ui/login");
    await expect(page.locator("#loginForm, form")).toBeVisible({
      timeout: 15_000,
    });
    await waitForVisualSnapshotReady(page);
    await expect(page).toHaveScreenshot("login.png", {
      animations: "disabled",
      fullPage: true,
    });
  });
});

const VISUAL_THEMES: VisualTheme[] = ["dark", "light"];
const VISUAL_LANGS: VisualLang[] = ["en", "uk"];

/** Representative pages for theme × i18n matrix (PH-S12). */
const VISUAL_MATRIX_ADMIN: Array<{
  path: string;
  name: string;
  content: string;
  masks?: string[];
  afterReady?: string;
}> = [
  {
    path: "/admin",
    name: "dashboard",
    content: "#data",
    masks: ["#metrics-chart", "#active-alerts", "#recent-activity"],
    afterReady: "#data pre",
  },
  {
    path: "/admin/users",
    name: "users",
    content: "#users-list",
  },
];

test.describe("PoolAI theme/i18n visual matrix (PH-S12)", () => {
  for (const theme of VISUAL_THEMES) {
    for (const lang of VISUAL_LANGS) {
      test(`login ${theme} ${lang}`, async ({ page }) => {
        await primeUiPrefs(page, { theme, lang });
        await page.goto("/ui/login");
        await expect(page.locator("#loginForm")).toBeVisible({
          timeout: 15_000,
        });
        await expectVisualLang(page, lang);
        await expectVisualTheme(page, theme);
        await waitForVisualSnapshotReady(page);
        await expect(page).toHaveScreenshot(
          matrixSnapshotName("login", theme, lang),
          { animations: "disabled", fullPage: true },
        );
      });

      test(`admin users ${theme} ${lang}`, async ({ page }) => {
        await loginAsAdmin(page, { theme, lang });
        const spec = VISUAL_MATRIX_ADMIN[1];
        await page.goto(spec.path);
        await waitForAdminContentReady(page, spec.content);
        await expectVisualLang(page, lang);
        await expectVisualTheme(page, theme);
        const mask = spec.masks?.length
          ? visualMaskLocators(page, spec.masks)
          : undefined;
        await waitForVisualSnapshotReady(page);
        await expect(page.locator("body")).toHaveScreenshot(
          matrixSnapshotName("users", theme, lang),
          { animations: "disabled", mask },
        );
      });

      test(`admin dashboard ${theme} ${lang}`, async ({ page }) => {
        await loginAsAdmin(page, { theme, lang });
        const spec = VISUAL_MATRIX_ADMIN[0];
        await page.goto(spec.path);
        await waitForAdminContentReady(page, spec.content);
        if (spec.afterReady) {
          await expect(page.locator(spec.afterReady).first()).toBeVisible({
            timeout: 20_000,
          });
        }
        await expectVisualLang(page, lang);
        await expectVisualTheme(page, theme);
        const mask = spec.masks?.length
          ? visualMaskLocators(page, spec.masks)
          : undefined;
        await waitForVisualSnapshotReady(page);
        await expect(page.locator("body")).toHaveScreenshot(
          matrixSnapshotName("dashboard", theme, lang),
          { animations: "disabled", mask },
        );
      });
    }
  }
});
