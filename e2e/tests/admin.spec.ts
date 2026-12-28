import { test, expect } from "@playwright/test";
import {
  adminAuthHeaders,
  gotoAdminReady,
  loginAsAdmin,
  waitForAdminContentReady,
} from "./helpers";

// TC-9d: selectors target the canonical Topcoat /admin/* DOM rendered by
// src/ui/topcoat_ui.rs (plain tables / <pre> wire dumps / inline forms,
// cells via textContent). The legacy /ui/admin/* shell (styled tables,
// modals, i18n buttons) no longer exists in the default build; those URLs
// 308-redirect here.
test.describe("PoolAI admin E2E (S27–S34, PH-S23)", () => {
  test.beforeEach(async ({ page }) => {
    await loginAsAdmin(page);
  });

  test("tenants page loads list container", async ({ page }) => {
    await gotoAdminReady(page, "/admin/tenants", "#data");
    const list = page.locator("#data");
    await expect(list).toBeVisible();
    // Table when tenants exist, bare "No tenants found" / error text else.
    await expect(list).not.toHaveText("");
    await expect(page.locator("#tenant-create-form")).toBeVisible();
  });

  test("monitoring page loads dashboards section (PH-S43/PH-S45)", async ({
    page,
  }) => {
    await gotoAdminReady(page, "/admin/monitoring", "#monitoring-dashboards");
    await expect(
      page.getByRole("button", { name: /create dashboard/i }),
    ).toBeVisible({ timeout: 15_000 });
    await expect(page.locator("#monitoring-dashboards")).not.toHaveText("");
  });

  test("security page loads secret rotation tab (PH-S27)", async ({ page }) => {
    await page.goto("/admin/security");
    await page.locator("#security-tab-rotation").click();
    const content = page.locator("#security-content");
    await waitForAdminContentReady(page, "#security-content");
    await expect(content).toBeVisible();
    await expect(
      content.locator("table, p").first(),
    ).toBeVisible({ timeout: 15_000 });
    await expect(
      content.locator('[data-security-action="rotation-refresh"]'),
    ).toBeVisible();
  });

  test("security page loads OAuth2 tab panel", async ({ page }) => {
    await page.goto("/admin/security");
    const content = page.locator("#security-content");
    await waitForAdminContentReady(page, "#security-content");
    await expect(content).toBeVisible();
    await expect(
      content.locator("table, p").first(),
    ).toBeVisible();
    await expect(page.locator("#security-tab-oauth2")).toHaveAttribute(
      "aria-selected",
      "true",
    );
    await expect(
      content.getByRole("button", { name: /register provider/i }),
    ).toBeVisible();
  });

  test("audit page loads events container", async ({ page }) => {
    await gotoAdminReady(page, "/admin/audit", "#data");
    const events = page.locator("#data");
    await expect(events).toBeVisible();
    await expect(events.locator("pre")).toBeVisible();
    await expect(
      page.getByRole("button", { name: /^query$/i }),
    ).toBeVisible();
  });

  test("raid page loads admin and artifacts panels", async ({ page }) => {
    await gotoAdminReady(page, "/admin/raid", "#raid-admin");
    const admin = page.locator("#raid-admin");
    const artifacts = page.locator("#raid-artifacts");
    await expect(admin).toBeVisible();
    await expect(artifacts).toBeVisible();
    await expect(
      admin.locator(".admin-card").first(),
    ).toBeVisible();
    await expect(
      page.locator("#uploadArtifactForm").getByRole("button", {
        name: /^upload$/i,
      }),
    ).toBeVisible();
  });

  test("raid page shows cluster and raft status card (PH-S05)", async ({
    page,
  }) => {
    await gotoAdminReady(page, "/admin/raid", "#raid-admin");
    const cluster = page.locator("#raid-cluster-status");
    await expect(cluster).toBeVisible({ timeout: 20_000 });
    await expect(
      cluster.getByRole("heading", {
        name: /cluster status/i,
      }),
    ).toBeVisible();
    await expect(
      cluster.getByText(/raft consensus/i),
    ).toBeVisible();
  });

  test("topology page loads stats, graph, and nodes table", async ({ page }) => {
    await gotoAdminReady(page, "/admin/topology", "#topology-nodes-list");
    await expect(page.locator("#topology-stats-strip")).toBeVisible({
      timeout: 20_000,
    });
    await expect(
      page.locator("#topology-stats-strip").getByText("Nodes"),
    ).toBeVisible();
    await expect(page.locator("#topology-graph-svg")).toBeVisible();
    await expect(page.locator("#topology-latency-heatmap")).toBeVisible();
    await expect(page.locator("#topology-nodes-list")).toBeVisible();
    await expect(
      page.locator("#topology-nodes-tbody tr").first(),
    ).toBeVisible({ timeout: 20_000 });
  });

  test("workers page loads list container", async ({ page }) => {
    await gotoAdminReady(page, "/admin/workers", "#data");
    await expect(page.locator("#data")).not.toHaveText("");
    await expect(
      page.locator("#aw-create").getByRole("button", { name: /^create$/i }),
    ).toBeVisible({
      timeout: 15_000,
    });
  });

  test("jobs page loads list and store badge (PH-S53)", async ({ page }) => {
    await gotoAdminReady(page, "/admin/jobs", "#jobs-list");
    await expect(page.locator("#jobs-store-badge")).toBeVisible({
      timeout: 15_000,
    });
    await expect(page.locator("#jobs-store-badge")).toContainText(/store:/i);
    await expect(
      page.locator("#jobs-list table, #jobs-list p").first(),
    ).toBeVisible({ timeout: 20_000 });
  });

  test("jobs page shows lease columns when present (PH-S96, PH-S152 wasm)", async ({
    page,
    request,
  }) => {
    const expires = "2026-12-31T23:59:59Z";
    const headers = await adminAuthHeaders(page);
    const createRes = await request.post("/api/v1/jobs", {
      headers,
      data: {
        kind: "inference",
        lease_owner: "e2e-lease-worker",
        lease_epoch: 42,
        lease_expires_at: expires,
      },
    });
    expect(createRes.status()).toBe(201);

    await gotoAdminReady(page, "/admin/jobs", "#jobs-list");
    await expect(
      page.getByRole("columnheader", { name: /lease owner/i }),
    ).toBeVisible({ timeout: 15_000 });
    await expect(
      page.getByRole("columnheader", { name: /lease epoch/i }),
    ).toBeVisible();
    await expect(
      page.getByRole("columnheader", { name: /lease state/i }),
    ).toBeVisible();
    await expect(
      page.getByRole("columnheader", { name: /lease expires/i }),
    ).toBeVisible();
    await expect(page.locator("#jobs-list")).toContainText("e2e-lease-worker");
    // Topcoat lease cells carry the Galaxy hints as td titles (no legacy
    // .lease-*-cell classes).
    const ownerCell = page.locator(
      '#jobs-list td[title*="CAS owner"]',
      { hasText: "e2e-lease-worker" },
    );
    await expect(ownerCell).toBeVisible();
    const epochCell = page.locator('#jobs-list td[title*="CAS generation"]', {
      hasText: "#42",
    });
    await expect(epochCell).toBeVisible();
    await expect(epochCell).toHaveAttribute("title", /epoch|CAS|renew/i);
    await expect(page.locator("#jobs-list")).toContainText("Active");
    await expect(page.locator("#jobs-list")).toContainText(expires);
  });

  test("jobs page shows expired lease badge (PH-S105, PH-S152 wasm)", async ({
    page,
    request,
  }) => {
    const expiredAt = "2020-01-01T00:00:00Z";
    const headers = await adminAuthHeaders(page);
    const createRes = await request.post("/api/v1/jobs", {
      headers,
      data: {
        kind: "inference",
        lease_owner: "e2e-lease-expired",
        lease_epoch: 7,
        lease_expires_at: expiredAt,
      },
    });
    expect(createRes.status()).toBe(201);

    await gotoAdminReady(page, "/admin/jobs", "#jobs-list");
    await expect(page.locator("#jobs-list")).toContainText("e2e-lease-expired");
    await expect(page.locator("#jobs-list")).toContainText("Expired");
  });

  test("jobs page shows migrating status badge (PH-S141)", async ({
    page,
    request,
  }) => {
    const headers = await adminAuthHeaders(page);
    const createRes = await request.post("/api/v1/jobs", {
      headers,
      data: { kind: "inference" },
    });
    expect(createRes.status()).toBe(201);
    const created = (await createRes.json()) as { id: string };

    const leaseRes = await request.post(
      `/api/v1/jobs/${created.id}/lease`,
      { headers, data: { lease_owner: "e2e-migrate-badge" } },
    );
    expect(leaseRes.status()).toBe(200);

    const patchRes = await request.patch(`/api/v1/jobs/${created.id}`, {
      headers,
      data: { status: "migrating" },
    });
    expect(patchRes.status()).toBe(200);

    await gotoAdminReady(page, "/admin/jobs", "#jobs-list");
    const row = page.locator("#jobs-list").getByRole("row").filter({
      hasText: created.id,
    });
    await expect(row).toBeVisible({ timeout: 15_000 });
    const badge = row.locator('[data-job-status="migrating"]');
    await expect(badge).toBeVisible();
    await expect(badge).toContainText("Migrating");
    await expect(badge).toHaveAttribute("title", /re-migrate|handoff|PH-S104/i);
  });

  test("updates compatibility page shows protocol and doc blocks (PH-S93, PH-S197 wasm)", async ({
    page,
  }) => {
    await gotoAdminReady(
      page,
      "/admin/updates-compat",
      "#updates-compat-panel",
    );
    await expect(
      page.getByRole("heading", { name: /protocol version/i }),
    ).toBeVisible({
      timeout: 15_000,
    });
    await expect(
      page.locator("#updates-compat-coordinator-protocol"),
    ).toBeVisible();
    await expect(page.locator("#updates-compat-negotiation-status")).toContainText(
      "Accepted",
    );
    await expect(
      page.getByRole("heading", { name: /verify signed release/i }),
    ).toBeVisible();
    await expect(page.locator("#updates-compat-verify-cmd")).toContainText(
      "poolai-verify-release",
    );
    await expect(
      page.getByRole("heading", { name: /protocol compatibility matrix/i }),
    ).toBeVisible();
    await expect(
      page.getByRole("link", { name: /Galaxy §9\.3 compat matrix/i }),
    ).toBeVisible();
  });

  test("grid pricing page fetches snapshot query (PH-S82, PH-S151/PH-S152 wasm)", async ({
    page,
  }) => {
    await gotoAdminReady(page, "/admin/grid-pricing", "#grid-pricing-panel");
    await expect(page.locator("#grid-pricing-form")).toBeVisible({
      timeout: 15_000,
    });
    await page.locator("#grid-pricing-task").fill("inference:text");
    await page.locator("#grid-pricing-model").fill("e2e-default");
    await page.locator("#grid-pricing-unit").selectOption("inference_blended_token");
    const pricingRespP = page.waitForResponse(
      (res) =>
        res.url().includes("/api/v1/grid/pricing") &&
        res.request().method() === "GET" &&
        res.url().includes("task_profile=inference%3Atext") &&
        res.url().includes("model_profile=e2e-default") &&
        res.url().includes("unit_key=inference_blended_token"),
      { timeout: 20_000 },
    );
    await page.locator("#grid-pricing-fetch-btn").click();
    const pricingResp = await pricingRespP;
    expect([200, 503]).toContain(pricingResp.status());
    // Snapshot table on success, bare error text in the panel otherwise.
    await expect(page.locator("#grid-pricing-panel")).not.toHaveText(
      /loading pricing/i,
      { timeout: 15_000 },
    );
    await expect(page.locator("#grid-pricing-panel")).not.toHaveText("");
  });

  test("payout batch panel loads (PH-S564)", async ({ page }) => {
    await gotoAdminReady(page, "/admin/payout-batch", "#data");
    await expect(page.locator("#data")).not.toHaveText("");
    await expect(
      page.getByRole("heading", { name: /payout batch/i }),
    ).toBeVisible();
  });

  test("network profiles panel loads (PH-S582)", async ({ page }) => {
    await gotoAdminReady(page, "/admin/network-profiles", "#data");
    await expect(page.locator("#data pre")).toBeVisible({ timeout: 15_000 });
  });

  test("network profiles upsert PUT round-trip (PH-S596)", async ({ page }) => {
    const peerId = `e2e-np-${Date.now()}`;
    await gotoAdminReady(page, "/admin/network-profiles", "#data");
    await page.locator("#network-profile-peer").fill(peerId);
    await page.locator("#network-profile-region").fill("eu-west");
    await page.locator("#network-profile-latency").fill("22");
    await page.locator("#network-profile-bandwidth").fill("400");
    await page.locator("#network-profile-egress").selectOption("direct");
    const putRespP = page.waitForResponse(
      (res) =>
        res.url().includes(`/api/v1/grid/network-profiles/${encodeURIComponent(peerId)}`) &&
        res.request().method() === "PUT",
      { timeout: 20_000 },
    );
    await page
      .locator("#network-profile-upsert-form")
      .getByRole("button", { name: /save profile/i })
      .click();
    const putResp = await putRespP;
    expect(putResp.ok()).toBeTruthy();
    await expect(page.locator("#data")).toContainText(peerId, {
      timeout: 15_000,
    });
  });

  test("seed inventory panel loads (PH-S584)", async ({ page }) => {
    await gotoAdminReady(page, "/admin/seed-inventory", "#data");
    await expect(page.locator("#data")).not.toHaveText("");
    await expect(
      page.getByRole("heading", { name: /seed inventory/i }),
    ).toBeVisible();
  });

  test("vm page loads instances container", async ({ page }) => {
    await gotoAdminReady(page, "/admin/vm", "#data");
    await expect(page.locator("#data")).not.toHaveText("");
    await expect(
      page.locator("#vm-create").getByRole("button", { name: /^create$/i }),
    ).toBeVisible({
      timeout: 15_000,
    });
  });

  test("vm page creates instance via form (PH-S03, PH-S45)", async ({
    page,
  }) => {
    const vmName = `e2e-vm-${Date.now()}`;
    await gotoAdminReady(page, "/admin/vm", "#data");
    await page.locator("#vm-name").fill(vmName);
    const createRespP = page.waitForResponse(
      (res) =>
        res.url().includes("/api/topcoat/vm/create") &&
        res.request().method() === "POST",
      { timeout: 30_000 },
    );
    await page
      .locator("#vm-create")
      .getByRole("button", { name: /^create$/i })
      .click();
    const createResp = await createRespP;
    expect(createResp.ok()).toBeTruthy();
    await expect(page.locator("#vm-create-status")).toContainText(
      /VM create requested/i,
      { timeout: 10_000 },
    );
    const row = page.locator("#data tr", { hasText: vmName });
    await expect(row).toBeVisible({ timeout: 20_000 });

    // Delete through the Topcoat delete form, keyed by the instance id
    // rendered in the list row.
    const rowText = (await row.first().textContent()) ?? "";
    const vmId = rowText.match(
      /[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/i,
    )?.[0];
    expect(vmId, `instance id in row: ${rowText}`).toBeTruthy();
    await page.locator("#vm-delete-id").fill(vmId as string);
    const deleteRespP = page.waitForResponse(
      (res) =>
        res.url().includes("/api/topcoat/vm/delete") &&
        res.request().method() === "POST",
      { timeout: 20_000 },
    );
    await page
      .locator("#vm-delete")
      .getByRole("button", { name: /^delete$/i })
      .click();
    const deleteResp = await deleteRespP;
    expect(deleteResp.ok()).toBeTruthy();
    await expect(
      page.locator("#data tr", { hasText: vmName }),
    ).toHaveCount(0, { timeout: 20_000 });
  });

  test("libs page loads libraries list", async ({ page }) => {
    await gotoAdminReady(page, "/admin/libs", "#libraries-list");
    await expect(
      page.locator("#uploadLibraryForm").getByRole("button", {
        name: /^upload$/i,
      }),
    ).toBeVisible({
      timeout: 15_000,
    });
  });

  test("admin dashboard loads overview panels (PH-S23)", async ({ page }) => {
    await gotoAdminReady(page, "/admin", "#data");
    await expect(
      page.getByRole("heading", { name: /system overview/i }),
    ).toBeVisible();
    await expect(page.locator("#quick-stats")).toBeVisible();
    await expect(page.locator("#active-alerts")).toBeVisible();
    await expect(page.locator("#recent-activity")).toBeVisible();
    await expect(page.locator("#metrics-chart")).toBeVisible();
  });

  test("users page loads list and create action (PH-S23)", async ({ page }) => {
    await gotoAdminReady(page, "/admin/users", "#users-list");
    await expect(
      page.getByRole("button", { name: /create user/i }),
    ).toBeVisible();
    await expect(
      page.locator("#users-list table").first(),
    ).toBeVisible();
  });

  test("users page shows inline create form (PH-S23)", async ({ page }) => {
    await gotoAdminReady(page, "/admin/users", "#users-list");
    // Topcoat replaced the legacy create modal with an inline form.
    await expect(page.locator("#user-create-form")).toBeVisible();
    await expect(page.locator("#user-username")).toBeVisible();
    await expect(page.locator("#user-password")).toBeVisible();
    await expect(page.locator("#user-role")).toBeVisible();
  });

  test("config page loads general tab form (PH-S23)", async ({ page }) => {
    await gotoAdminReady(page, "/admin/config", "#config-content");
    await expect(page.locator("#config-tab-general")).toHaveAttribute(
      "aria-selected",
      "true",
    );
    await expect(page.locator("#generalConfigForm")).toBeVisible();
    await page.locator("#config-tab-performance").click();
    await expect(page.locator("#config-tab-performance")).toHaveAttribute(
      "aria-selected",
      "true",
    );
    await expect(page.locator("#performanceConfigForm")).toBeVisible({
      timeout: 15_000,
    });
  });

  test("instances page loads list and create action (PH-S23)", async ({
    page,
  }) => {
    await gotoAdminReady(page, "/admin/instances", "#data");
    await expect(
      page
        .locator("#instance-create-form")
        .getByRole("button", { name: /^create$/i }),
    ).toBeVisible();
    await expect(page.locator("#data")).not.toHaveText("");
    await expect(page.locator("#instance-preview-form")).toBeVisible();
    await expect(page.locator("#placement-previews")).toBeAttached();
  });

  test("topology refresh keeps graph visible (PH-S22/PH-S23)", async ({
    page,
  }) => {
    await page.goto("/admin/topology");
    await waitForAdminContentReady(page, "#topology-nodes-list");
    await page
      .getByRole("button", { name: /refresh/i })
      .click();
    await expect(page.locator("#topology-graph-svg")).toBeVisible();
    await expect(page.locator("#topology-stats-strip")).toContainText("Nodes", {
      timeout: 15_000,
    });
  });
});
