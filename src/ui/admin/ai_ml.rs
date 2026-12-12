//! AI/ML admin page (UIX-8.5) — honest disabled/live wiring.
//!
//! `/api/enterprise/ai-ml` is mounted only with `enterprise` + `ml`
//! (`src/network/api/ai_ml.rs`). With `ml` off this page says so and calls
//! nothing; with `ml` on it reads the real status/optimization/automl/federated
//! endpoints and the pipeline list. No invented APIs, no fake "live" data.

use crate::ui::admin::admin_layout_with_module_script;
use axum::response::Html;

/// True when the `ml` feature is compiled in (route is enterprise-gated upstream).
pub fn ai_ml_live() -> bool {
    cfg!(feature = "ml")
}

/// AI/ML management page (`/ui/admin/ai-ml`).
pub async fn admin_ai_ml() -> Html<String> {
    let (body, script) = if ai_ml_live() {
        (LIVE_BODY, LIVE_SCRIPT)
    } else {
        (DISABLED_BODY, "")
    };
    admin_layout_with_module_script(
        "admin.page.aiMl",
        "AI / ML",
        body,
        "",
        script,
        &poolai_ui_core::i18n::memory_ai_ml_patch_script(),
    )
}

const DISABLED_BODY: &str = r#"
<div class="admin-section" id="ai-ml-disabled">
  <h2 data-i18n="admin.aiMl.title">AI / ML</h2>
  <p class="admin-hint" data-i18n="admin.aiMl.disabled">
    This build does not include the ml feature, so the AI/ML API is not mounted. Nothing is shown as live.
  </p>
  <p class="muted" data-i18n="admin.aiMl.disabledHint">Rebuild with --features enterprise,ml to enable it.</p>
</div>
"#;

const LIVE_BODY: &str = r#"
<div class="admin-section" id="ai-ml-live">
  <div class="admin-header">
    <h2 data-i18n="admin.aiMl.title">AI / ML</h2>
    <div class="admin-header-actions">
      <button type="button" class="btn" onclick="loadAiMl()" data-i18n="admin.aiMl.refresh">Refresh</button>
    </div>
  </div>
  <p class="admin-hint" data-i18n="admin.aiMl.liveHint">
    Live from /api/enterprise/ai-ml (enterprise + ml build).
  </p>
  <h3 data-i18n="admin.aiMl.status">Status</h3><div id="ai-ml-status" aria-live="polite"></div>
  <h3 data-i18n="admin.aiMl.optimization">Optimization</h3><div id="ai-ml-optimization" aria-live="polite"></div>
  <h3 data-i18n="admin.aiMl.automl">AutoML</h3><div id="ai-ml-automl" aria-live="polite"></div>
  <h3 data-i18n="admin.aiMl.federated">Federated</h3><div id="ai-ml-federated" aria-live="polite"></div>
  <h3 data-i18n="admin.aiMl.pipelines">Pipelines</h3><div id="ai-ml-pipelines" aria-live="polite"></div>
</div>
"#;

const LIVE_SCRIPT: &str = r#"
function T(k, fb) { return typeof poolaiT === 'function' ? poolaiT(k, fb) : fb; }
function aiMlKv(id, value) {
  const el = document.getElementById(id);
  if (!el) return;
  let rows = '';
  if (value && typeof value === 'object' && !Array.isArray(value)) {
    rows = Object.keys(value).map(function (k) {
      const v = value[k];
      const text = v && typeof v === 'object' ? JSON.stringify(v) : String(v);
      return '<tr><th scope="row">' + escapeHtml(k) + '</th><td>' + escapeHtml(text) + '</td></tr>';
    }).join('');
  } else {
    rows = '<tr><th scope="row">value</th><td>' + escapeHtml(String(value)) + '</td></tr>';
  }
  el.innerHTML =
    '<div class="admin-table-container"><table class="admin-table"><tbody>' +
    rows +
    '</tbody></table></div>';
}
function aiMlPipelines(list) {
  const el = document.getElementById('ai-ml-pipelines');
  if (!el) return;
  const rows = (Array.isArray(list) ? list : []).map(function (p) {
    return (
      '<tr><td><code>' + escapeHtml(String(p.id || '')) + '</code></td>' +
      '<td>' + escapeHtml(String(p.name || '')) + '</td>' +
      '<td>' + escapeHtml(String(p.status || '')) + '</td>' +
      '<td>' + escapeHtml(String(p.created_at || '')) + '</td></tr>'
    );
  }).join('');
  el.innerHTML = rows
    ? '<div class="admin-table-container"><table class="admin-table"><thead><tr><th>ID</th><th>Name</th><th>Status</th><th>Created</th></tr></thead><tbody>' + rows + '</tbody></table></div>'
    : '<p class="muted">' + escapeHtml(T('admin.aiMl.noPipelines', 'No ML pipelines yet.')) + '</p>';
}
async function aiMlSection(id, url, render) {
  adminShowLoading(id, T('admin.aiMl.loading', 'Loading…'));
  try {
    render(id, await fetchJson(url));
  } catch (e) {
    adminShowInlineError(id, e);
    showNotification(T('admin.aiMl.errLoad', 'AI/ML load error: ') + (e && e.message ? e.message : e), 'error');
  }
}
async function loadAiMl() {
  await aiMlSection('ai-ml-status', '/api/enterprise/ai-ml/status', aiMlKv);
  await aiMlSection('ai-ml-optimization', '/api/enterprise/ai-ml/optimization', aiMlKv);
  await aiMlSection('ai-ml-automl', '/api/enterprise/ai-ml/automl', aiMlKv);
  await aiMlSection('ai-ml-federated', '/api/enterprise/ai-ml/federated', aiMlKv);
  await aiMlSection('ai-ml-pipelines', '/api/enterprise/ai-ml/pipeline', aiMlPipelines);
}
loadAiMl();
setInterval(loadAiMl, 15000);
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn admin_ai_ml_page_is_honest_about_feature_state() {
        let html = admin_ai_ml().await.0;
        assert!(html.contains("window.__poolaiMemoryAiMlI18nRust="));
        if ai_ml_live() {
            assert!(html.contains("id=\"ai-ml-live\""));
            assert!(html.contains("'/api/enterprise/ai-ml/status'"));
            assert!(html.contains("'/api/enterprise/ai-ml/optimization'"));
            assert!(html.contains("'/api/enterprise/ai-ml/automl'"));
            assert!(html.contains("'/api/enterprise/ai-ml/federated'"));
            assert!(html.contains("'/api/enterprise/ai-ml/pipeline'"));
            assert!(html.contains("adminShowLoading"));
            assert!(!html.contains("id=\"ai-ml-disabled\""));
        } else {
            assert!(html.contains("id=\"ai-ml-disabled\""));
            assert!(html.contains("admin.aiMl.disabled"));
            assert!(!html.contains("/api/enterprise/ai-ml/status"));
            assert!(!html.contains("id=\"ai-ml-live\""));
        }
    }

    #[tokio::test]
    async fn admin_ai_ml_page_has_nav_link() {
        let html = admin_ai_ml().await.0;
        assert!(html.contains("href=\"/ui/admin/ai-ml\""));
    }
}
