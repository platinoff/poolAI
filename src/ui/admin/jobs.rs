//! Job layer admin page (PH-S53) — list jobs + persistence backend badge.
//! PH-S96/PH-S105/PH-S119: read-only Galaxy lease columns, tooltips, `#epoch` display.
//! PH-S141: `migrating` status badge + i18n EN/UK.
//! PH-S152: lease state badge via shared `poolai-ui-wasm` `leaseStateLabel`; thin JS fallback.
//! PH-S154: EN/UK lease + table i18n in `poolai-ui-core::i18n` (injected via admin_layout).
//! PH-S211: jobs page uses slim `admin_layout_jobs` + `admin_jobs_patch`.
//! PH-S852: store backend badge via wasm `poolaiRenderJobsStoreBadge`.

use crate::ui::admin::admin_layout_jobs;
use axum::response::Html;

/// Jobs management page (`/ui/admin/jobs`).
pub async fn admin_jobs() -> Html<String> {
    let script = r#"
    function T(k, fb) { return typeof poolaiT === 'function' ? poolaiT(k, fb) : fb; }
    function Ep() { return typeof poolaiT === 'function' ? poolaiT('err.errorPrefix', 'Error: ') : 'Error: '; }

    // UIX-8.2b: role-aware writes. The API enforces write:jobs / write:all
    // (UIX-8.2a); the page mirrors that so a Viewer never sees active writes.
    function jobsRole() {
      return String(localStorage.getItem('poolai_role') || '').toLowerCase();
    }
    function canWriteJobs() {
      const r = jobsRole();
      return r === 'admin' || r === 'operator';
    }
    function writeGuard() {
      if (canWriteJobs()) return true;
      showNotification(
        T('admin.jobs.write.forbidden', 'Requires write:jobs (operator or admin).'),
        'error',
      );
      return false;
    }
    function applyJobsRoleAwareness() {
      const allowed = canWriteJobs();
      document.querySelectorAll('[data-jobs-write]').forEach(function (el) {
        el.disabled = !allowed;
      });
      const hint = document.getElementById('jobs-write-hint');
      if (hint) {
        hint.textContent = allowed
          ? T('admin.jobs.write.ready', 'Signed in: jobs write allowed (write:jobs / write:all).')
          : T('admin.jobs.write.readonly', 'Read-only: sign in as operator or admin to write jobs.');
      }
    }

    function renderStoreBadge(backend) {
      const el = document.getElementById('jobs-store-badge');
      if (!el) return;
      const key = String(backend || 'json').toLowerCase();
      const storeLabel = T('admin.jobs.storeLabel', 'Store:');
      const storeHint = T('admin.jobs.storeHint', 'Job persistence backend');
      const label = T('admin.jobs.store.' + key, key);
      if (typeof poolaiRenderJobsStoreBadge === 'function') {
        el.innerHTML = poolaiRenderJobsStoreBadge(key, {
          storeLabel: storeLabel,
          storeHint: storeHint,
          backendDisplay: label,
        });
        return;
      }
      el.innerHTML =
        '<span class="status-badge active" title="' + escapeHtml(storeHint) + '">' +
        escapeHtml(storeLabel) + ' ' + escapeHtml(label) +
        '</span>';
    }

    function statusBadgeClass(status) {
      const s = String(status || '').toLowerCase();
      if (s === 'completed' || s === 'rewarded') return 'active';
      if (s === 'failed') return 'error';
      if (s === 'executing' || s === 'verifying' || s === 'migrating') return 'warning';
      return '';
    }

    function statusBadgeLabel(status) {
      const s = String(status || '').toLowerCase();
      if (s === 'migrating') {
        return T('admin.jobs.status.migrating', 'Migrating');
      }
      return String(status || '');
    }

    function statusBadge(status) {
      const s = String(status || '').toLowerCase();
      const cls = statusBadgeClass(status);
      const label = statusBadgeLabel(status);
      let titleAttr = '';
      if (s === 'migrating') {
        const tip = T(
          'admin.jobs.tooltip.statusMigrating',
          'Galaxy re-migrate: worker handoff in progress (PH-S104).',
        );
        titleAttr = ' title="' + escapeHtml(tip) + '" data-job-status="migrating"';
      }
      return (
        '<span class="status-badge ' + cls + '"' + titleAttr + '>' +
        escapeHtml(label) +
        '</span>'
      );
    }

    function formatLeaseCell(value) {
      if (value === null || value === undefined || value === '') return '—';
      return String(value);
    }

    function thLease(colKey, labelKey, tipKey) {
      const label = T(labelKey, colKey);
      const tip = T(tipKey, '');
      const titleAttr = tip ? ' title="' + escapeHtml(tip) + '"' : '';
      return '<th' + titleAttr + '>' + escapeHtml(label) + '</th>';
    }

    function leaseOwnerCell(owner) {
      if (owner === null || owner === undefined || owner === '') {
        return '<span class="muted">—</span>';
      }
      const text = String(owner);
      const tip = T(
        'admin.jobs.tooltip.leaseOwner',
        'Galaxy §4.3.1: worker or peer id holding the active lease (acquire/renew CAS owner).',
      );
      return (
        '<code class="lease-owner-cell" title="' +
        escapeHtml(tip) +
        '">' +
        escapeHtml(text) +
        '</code>'
      );
    }

    function leaseEpochCell(epoch) {
      if (epoch === null || epoch === undefined || epoch === '') {
        return '<span class="muted">—</span>';
      }
      const n = Number(epoch);
      const display = Number.isFinite(n) ? '#' + String(n) : String(epoch);
      const tip = T(
        'admin.jobs.tooltip.leaseEpoch',
        'Monotonic CAS generation; PATCH, renew, and grid result must match this epoch.',
      );
      return (
        '<span class="lease-epoch-cell" title="' +
        escapeHtml(tip) +
        '">' +
        escapeHtml(display) +
        '</span>'
      );
    }

    function leaseStateKey(expiresAt) {
      return window.poolaiUiWasm.leaseStateLabel(String(expiresAt || ''), new Date().toISOString());
    }

    function leaseStateBadge(expiresAt) {
      const state = leaseStateKey(expiresAt);
      if (state === 'none') return '—';
      const cls = state === 'active' ? 'active' : 'warning';
      const label = state === 'active'
        ? T('admin.jobs.leaseState.active', 'Active')
        : T('admin.jobs.leaseState.expired', 'Expired');
      return '<span class="status-badge ' + cls + '">' + escapeHtml(label) + '</span>';
    }

    async function loadJobs() {
      adminShowLoading('jobs-list', T('admin.jobs.loading', 'Loading jobs…'));
      try {
        const data = await fetchJson('/api/v1/jobs');
        renderStoreBadge(data.store_backend);
        renderJobs(data.jobs || []);
      } catch (e) {
        adminShowInlineError('jobs-list', e);
        showNotification(T('admin.jobs.errLoad', 'Error loading jobs: ') + e.message, 'error');
      }
    }

    function renderJobs(jobs) {
      const el = document.getElementById('jobs-list');
      if (!el) return;
      if (!jobs || jobs.length === 0) {
        el.innerHTML = adminEmptyStateHtml(T('admin.jobs.empty', 'No jobs yet'));
        if (typeof adminInitTablesIn === 'function') adminInitTablesIn(el);
        return;
      }
      el.innerHTML = `
        <div class="admin-table-container"><table class="admin-table admin-table--striped" aria-label="${escapeHtml(T('admin.jobs.section', 'Jobs'))}">
          <thead>
            <tr>
              <th scope="col">${escapeHtml(T('admin.jobs.col.id', 'ID'))}</th>
              <th>${escapeHtml(T('admin.jobs.col.kind', 'Kind'))}</th>
              <th>${escapeHtml(T('admin.jobs.col.status', 'Status'))}</th>
              <th>${escapeHtml(T('admin.jobs.col.created', 'Created'))}</th>
              <th>${escapeHtml(T('admin.jobs.col.worker', 'Worker'))}</th>
              <th>${escapeHtml(T('admin.jobs.col.vm', 'VM'))}</th>
              ${thLease('Lease owner', 'admin.jobs.col.leaseOwner', 'admin.jobs.tooltip.leaseOwnerCol')}
              ${thLease('Lease epoch', 'admin.jobs.col.leaseEpoch', 'admin.jobs.tooltip.leaseEpochCol')}
              ${thLease('Lease state', 'admin.jobs.col.leaseState', 'admin.jobs.tooltip.leaseStateCol')}
              ${thLease('Lease expires', 'admin.jobs.col.leaseExpires', 'admin.jobs.tooltip.leaseExpiresCol')}
              <th scope="col">${escapeHtml(T('admin.jobs.col.actions', 'Actions'))}</th>
            </tr>
          </thead>
          <tbody>
            ${jobs.map((j) => {
              const id = j.id || '';
              const status = j.status || '';
              return `
              <tr>
                <td><code>${escapeHtml(String(id))}</code></td>
                <td>${escapeHtml(String(j.kind || ''))}</td>
                <td>${statusBadge(status)}</td>
                <td>${escapeHtml(String(j.created_at || ''))}</td>
                <td>${escapeHtml(String(j.worker_id || '—'))}</td>
                <td>${escapeHtml(String(j.vm_id || '—'))}</td>
                <td>${leaseOwnerCell(j.lease_owner)}</td>
                <td>${leaseEpochCell(j.lease_epoch)}</td>
                <td>${leaseStateBadge(j.lease_expires_at)}</td>
                <td>${escapeHtml(formatLeaseCell(j.lease_expires_at))}</td>
                <td>
                  ${canWriteJobs() ? `
                    <button type="button" class="btn" data-job-lease="${escapeHtml(String(id))}" aria-label="${escapeHtml(T('admin.jobs.write.leaseBtn', 'Lease'))} ${escapeHtml(String(id))}">${escapeHtml(T('admin.jobs.write.leaseBtn', 'Lease'))}</button>
                    <button type="button" class="btn" data-job-renew="${escapeHtml(String(id))}" data-epoch="${j.lease_epoch === null || j.lease_epoch === undefined ? '' : escapeHtml(String(j.lease_epoch))}" aria-label="${escapeHtml(T('admin.jobs.write.renewBtn', 'Renew'))} ${escapeHtml(String(id))}">${escapeHtml(T('admin.jobs.write.renewBtn', 'Renew'))}</button>
                    <button type="button" class="btn" data-job-patch="${escapeHtml(String(id))}" data-epoch="${j.lease_epoch === null || j.lease_epoch === undefined ? '' : escapeHtml(String(j.lease_epoch))}" aria-label="${escapeHtml(T('admin.jobs.write.patchBtn', 'Patch'))} ${escapeHtml(String(id))}">${escapeHtml(T('admin.jobs.write.patchBtn', 'Patch'))}</button>
                  ` : '<span class="muted">—</span>'}
                </td>
              </tr>`;
            }).join('')}
          </tbody>
        </table></div>
      `;
      if (typeof adminInitTablesIn === 'function') adminInitTablesIn(el);
      el.querySelectorAll('[data-job-lease]').forEach(function (btn) {
        btn.addEventListener('click', function () {
          acquireJobLease(btn.getAttribute('data-job-lease'));
        });
      });
      el.querySelectorAll('[data-job-renew]').forEach(function (btn) {
        btn.addEventListener('click', function () {
          renewJobLease(btn.getAttribute('data-job-renew'), btn.getAttribute('data-epoch'));
        });
      });
      el.querySelectorAll('[data-job-patch]').forEach(function (btn) {
        btn.addEventListener('click', function () {
          openPatchJob(btn.getAttribute('data-job-patch'), btn.getAttribute('data-epoch'));
        });
      });
    }

    async function createJob(event) {
      event.preventDefault();
      if (!writeGuard()) return;
      const kind = document.getElementById('job-create-kind').value;
      const priority = Number(document.getElementById('job-create-priority').value || 0);
      const raw = document.getElementById('job-create-artifacts').value.trim();
      const body = { kind: kind, priority: priority };
      if (raw) {
        body.input_artifact_ids = raw.split(',').map(function (s) { return s.trim(); }).filter(Boolean);
      }
      try {
        const created = await fetchJson('/api/v1/jobs', { method: 'POST', body: JSON.stringify(body) });
        showNotification(T('admin.jobs.write.created', 'Job created: ') + (created.id || ''), 'success');
        loadJobs();
      } catch (e) {
        showNotification(T('admin.jobs.write.errCreate', 'Error creating job: ') + e.message, 'error');
      }
    }

    async function scheduleJobs() {
      if (!writeGuard()) return;
      try {
        const out = await fetchJson('/api/v1/jobs/schedule', { method: 'POST' });
        showNotification(
          T('admin.jobs.write.scheduled', 'Scheduler tick: ') +
            (out.scheduled || 0) + ' scheduled, ' +
            (out.bound_workers || 0) + ' workers, ' +
            (out.bound_vms || 0) + ' VMs',
          'success',
        );
        loadJobs();
      } catch (e) {
        showNotification(T('admin.jobs.write.errSchedule', 'Error running scheduler: ') + e.message, 'error');
      }
    }

    async function acquireJobLease(id) {
      if (!writeGuard()) return;
      const ownerEl = document.getElementById('job-lease-owner');
      const owner = ownerEl ? ownerEl.value.trim() : '';
      const body = owner ? { lease_owner: owner } : {};
      try {
        await fetchJson('/api/v1/jobs/' + encodeURIComponent(id) + '/lease', {
          method: 'POST',
          body: JSON.stringify(body),
        });
        showNotification(T('admin.jobs.write.leaseOk', 'Lease acquired: ') + id, 'success');
        loadJobs();
      } catch (e) {
        showNotification(T('admin.jobs.write.errLease', 'Error acquiring lease: ') + e.message, 'error');
      }
    }

    async function renewJobLease(id, epoch) {
      if (!writeGuard()) return;
      if (epoch === '' || epoch === null || epoch === undefined) {
        showNotification(T('admin.jobs.write.epochRequired', 'Renew needs a lease epoch.'), 'error');
        return;
      }
      try {
        await fetchJson('/api/v1/jobs/' + encodeURIComponent(id) + '/lease/renew', {
          method: 'POST',
          body: JSON.stringify({ lease_epoch: Number(epoch) }),
        });
        showNotification(T('admin.jobs.write.renewOk', 'Lease renewed: ') + id, 'success');
        loadJobs();
      } catch (e) {
        showNotification(T('admin.jobs.write.errRenew', 'Error renewing lease: ') + e.message, 'error');
      }
    }

    function openPatchJob(id, epoch) {
      if (!writeGuard()) return;
      const statuses = ['submitted', 'scheduled', 'leased', 'migrating', 'executing', 'verifying', 'rewarded', 'completed', 'failed'];
      const options = statuses.map(function (s) { return '<option value="' + s + '">' + s + '</option>'; }).join('');
      const epochValue = epoch === null || epoch === undefined ? '' : String(epoch);
      showModal(T('admin.jobs.write.patchTitle', 'Update job status'), `
        <form id="job-patch-form" data-job-id="${escapeHtml(id)}" onsubmit="patchJob(event)">
          <div class="form-group">
            <label for="job-patch-status">${escapeHtml(T('admin.jobs.col.status', 'Status'))}</label>
            <select id="job-patch-status">${options}</select>
          </div>
          <div class="form-group">
            <label for="job-patch-epoch">${escapeHtml(T('admin.jobs.col.leaseEpoch', 'Lease epoch'))}</label>
            <input id="job-patch-epoch" type="number" min="0" value="${escapeHtml(epochValue)}" />
          </div>
          <div class="form-actions">
            <button type="submit" class="btn btn-primary">${escapeHtml(T('ui.save', 'Save'))}</button>
            <button type="button" class="btn" onclick="hideModal()">${escapeHtml(T('ui.cancel', 'Cancel'))}</button>
          </div>
        </form>
      `);
    }

    async function patchJob(event) {
      event.preventDefault();
      if (!writeGuard()) return;
      const form = event.target;
      const id = form.getAttribute('data-job-id');
      const body = { status: document.getElementById('job-patch-status').value };
      const epochRaw = document.getElementById('job-patch-epoch').value;
      if (epochRaw !== '') body.lease_epoch = Number(epochRaw);
      try {
        await fetchJson('/api/v1/jobs/' + encodeURIComponent(id), {
          method: 'PATCH',
          body: JSON.stringify(body),
        });
        hideModal();
        showNotification(T('admin.jobs.write.patchOk', 'Job updated: ') + id, 'success');
        loadJobs();
      } catch (e) {
        showNotification(T('admin.jobs.write.errPatch', 'Error updating job: ') + e.message, 'error');
      }
    }

    function startJobsPage() {
      applyJobsRoleAwareness();
      loadJobs();
      setInterval(loadJobs, 10000);
    }

    if (window.poolaiUiWasm && (window.poolaiUiWasm.ready || window.poolaiUiWasm.failed)) {
      startJobsPage();
    } else {
      window.addEventListener('poolai-ui-wasm-ready', startJobsPage, { once: true });
      setTimeout(startJobsPage, 2500);
    }
    "#;

    admin_layout_jobs(
        "admin.page.jobs",
        "Jobs",
        r#"
        <div class="admin-section">
          <div class="admin-header">
            <h2 data-i18n="admin.jobs.section">Jobs</h2>
            <div class="admin-header-actions">
              <span id="jobs-store-badge" class="jobs-store-badge muted" data-i18n="admin.jobs.storeLoading">Loading store…</span>
              <button type="button" class="btn" onclick="loadJobs()" data-i18n="ui.refresh">Refresh</button>
            </div>
          </div>
          <p class="muted admin-hint" data-i18n="admin.jobs.hint">
            Job queue from the coordinator store. Backend is set at startup via <code>POOLAI_JOB_STORE</code>. Lease columns show Galaxy §4.3.1 CAS state; hover owner/epoch for hints (PH-S119). Write actions call the existing jobs APIs and require <code>write:jobs</code> / <code>write:all</code> (UIX-8.2a).
          </p>
          <details class="admin-section" id="jobs-write" open>
            <summary data-i18n="admin.jobs.write.title">Write actions</summary>
            <p class="muted admin-hint" id="jobs-write-hint" role="status" aria-live="polite"></p>
            <form id="job-create-form" onsubmit="createJob(event)">
              <div class="form-group">
                <label for="job-create-kind" data-i18n="admin.jobs.write.kind">Kind</label>
                <select id="job-create-kind">
                  <option value="inference">inference</option>
                  <option value="training">training</option>
                  <option value="fine_tune">fine_tune</option>
                  <option value="indexing">indexing</option>
                  <option value="embeddings">embeddings</option>
                  <option value="memory">memory</option>
                  <option value="system">system</option>
                </select>
              </div>
              <div class="form-group">
                <label for="job-create-priority" data-i18n="admin.jobs.write.priority">Priority</label>
                <input id="job-create-priority" type="number" min="0" max="255" value="0" />
              </div>
              <div class="form-group">
                <label for="job-create-artifacts" data-i18n="admin.jobs.write.artifacts">Input artifact ids (comma separated)</label>
                <input id="job-create-artifacts" type="text" />
              </div>
              <div class="form-group">
                <label for="job-lease-owner" data-i18n="admin.jobs.write.leaseOwner">Lease owner (optional)</label>
                <input id="job-lease-owner" type="text" />
              </div>
              <div class="form-actions">
                <button type="submit" class="btn btn-primary" data-jobs-write data-i18n="admin.jobs.write.create">Create job</button>
                <button type="button" class="btn" data-jobs-write onclick="scheduleJobs()" data-i18n="admin.jobs.write.schedule">Schedule tick</button>
              </div>
            </form>
          </details>
          <div id="jobs-list"></div>
        </div>
        "#,
        script,
    )
}

#[tokio::test]
async fn admin_jobs_page_slim_jobs_i18n_patch_ph_s211() {
    let html = admin_jobs().await.0;
    assert!(html.contains("window.__poolaiAdminI18nRust="));
    assert!(html.contains(r#""admin.jobs.leaseState.active""#));
    assert!(html.contains(r#""admin.page.jobs""#));
    assert!(!html.contains(r#""admin.gridPricing.col.price""#));
    assert!(!html.contains(r#""admin.mon.mlTitle""#));
}

#[tokio::test]
async fn admin_jobs_page_includes_rust_i18n_patch_ph_s154() {
    let html = admin_jobs().await.0;
    assert!(html.contains("window.__poolaiAdminI18nRust="));
    assert!(html.contains(r#""admin.jobs.leaseState.active""#));
}

#[tokio::test]
async fn admin_jobs_page_includes_store_badge_and_list() {
    let html = admin_jobs().await.0;
    assert!(html.contains("id=\"jobs-list\""));
    assert!(html.contains("id=\"jobs-store-badge\""));
    assert!(html.contains("/api/v1/jobs"));
    assert!(html.contains("renderStoreBadge"));
    assert!(html.contains("poolaiRenderJobsStoreBadge"));
    assert!(html.contains("Lease owner"));
    assert!(html.contains("lease_owner"));
    assert!(html.contains("lease_epoch"));
    assert!(html.contains("leaseStateBadge"));
    assert!(html.contains("leaseStateKey"));
    assert!(html.contains("leaseStateLabel"));
    assert!(!html.contains("leaseStateFallback"));
    assert!(html.contains("poolai-ui-wasm-ready"));
    assert!(html.contains("leaseStateLabel"));
    assert!(html.contains("lease_expires_at"));
    assert!(html.contains("leaseOwnerCell"));
    assert!(html.contains("leaseEpochCell"));
    assert!(html.contains("admin.jobs.tooltip.leaseEpoch"));
    assert!(html.contains("statusBadge"));
    assert!(html.contains("admin.jobs.status.migrating"));
    assert!(html.contains("data-job-status=\"migrating\""));
}

#[tokio::test]
async fn admin_jobs_write_forms_use_existing_apis_uix_8_2b() {
    let html = admin_jobs().await.0;
    // Role-aware gate (Viewer sees read-only; the API still enforces 401/403).
    assert!(html.contains("poolai_role"));
    assert!(html.contains("canWriteJobs"));
    assert!(html.contains("writeGuard"));
    assert!(html.contains("data-jobs-write"));
    assert!(html.contains("admin.jobs.write.readonly"));
    // Existing write endpoints only (UIX-8.2a surface).
    assert!(html.contains("'/api/v1/jobs', { method: 'POST'"));
    assert!(html.contains("'/api/v1/jobs/schedule', { method: 'POST'"));
    assert!(html.contains("/lease', {"));
    assert!(html.contains("/lease/renew', {"));
    assert!(html.contains("method: 'PATCH'"));
    assert!(html.contains("id=\"job-create-form\""));
    assert!(html.contains("id=\"jobs-write\""));
    assert!(html.contains("id=\"job-lease-owner\""));
    assert!(html.contains("data-job-lease"));
    assert!(html.contains("data-job-renew"));
    assert!(html.contains("data-job-patch"));
    // No invented write APIs.
    assert!(!html.contains("/api/v1/jobs/delete"));
    assert!(!html.contains("/api/v1/jobs/cancel"));
    assert!(!html.contains("/api/v1/jobs/{id}/retry"));
}
