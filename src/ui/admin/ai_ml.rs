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
    admin_layout_with_module_script("admin.page.aiMl", "AI / ML", body, "", script, "")
}

const DISABLED_BODY: &str = r#"
<div class="admin-section" id="ai-ml-disabled">
  <h2>AI / ML</h2>
  <p class="admin-hint">
    This build does not include the <code>ml</code> feature, so the AI/ML API
    (<code>/api/enterprise/ai-ml</code>) is not mounted. Nothing is shown as live.
  </p>
  <p class="muted">Rebuild with <code>--features enterprise,ml</code> to enable it.</p>
</div>
"#;

const LIVE_BODY: &str = r#"
<div class="admin-section" id="ai-ml-live">
  <div class="admin-header">
    <h2>AI / ML</h2>
    <div class="admin-header-actions">
      <button type="button" class="btn" onclick="loadAiMl()">Refresh</button>
    </div>
  </div>
  <p class="admin-hint">
    Live from <code>/api/enterprise/ai-ml</code> (build has <code>enterprise</code> + <code>ml</code>).
  </p>
  <h3>Status</h3><div id="ai-ml-status"></div>
  <h3>Optimization</h3><div id="ai-ml-optimization"></div>
  <h3>AutoML</h3><div id="ai-ml-automl"></div>
  <h3>Federated</h3><div id="ai-ml-federated"></div>
  <h3>Pipelines</h3><div id="ai-ml-pipelines"></div>
</div>
"#;

const LIVE_SCRIPT: &str = r#"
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
    : '<p class="muted">No ML pipelines yet.</p>';
}
async function loadAiMl() {
  try { aiMlKv('ai-ml-status', await fetchJson('/api/enterprise/ai-ml/status')); }
  catch (e) { adminShowInlineError('ai-ml-status', e); }
  try { aiMlKv('ai-ml-optimization', await fetchJson('/api/enterprise/ai-ml/optimization')); }
  catch (e) { adminShowInlineError('ai-ml-optimization', e); }
  try { aiMlKv('ai-ml-automl', await fetchJson('/api/enterprise/ai-ml/automl')); }
  catch (e) { adminShowInlineError('ai-ml-automl', e); }
  try { aiMlKv('ai-ml-federated', await fetchJson('/api/enterprise/ai-ml/federated')); }
  catch (e) { adminShowInlineError('ai-ml-federated', e); }
  try { aiMlPipelines(await fetchJson('/api/enterprise/ai-ml/pipeline')); }
  catch (e) { adminShowInlineError('ai-ml-pipelines', e); }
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
        if ai_ml_live() {
            assert!(html.contains("id=\"ai-ml-live\""));
            assert!(html.contains("'/api/enterprise/ai-ml/status'"));
            assert!(html.contains("'/api/enterprise/ai-ml/optimization'"));
            assert!(html.contains("'/api/enterprise/ai-ml/automl'"));
            assert!(html.contains("'/api/enterprise/ai-ml/federated'"));
            assert!(html.contains("'/api/enterprise/ai-ml/pipeline'"));
            assert!(!html.contains("id=\"ai-ml-disabled\""));
        } else {
            assert!(html.contains("id=\"ai-ml-disabled\""));
            assert!(html.contains("does not include the <code>ml</code> feature"));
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
