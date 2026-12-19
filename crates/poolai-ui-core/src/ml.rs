//! ML pipeline metric helpers — parity with `admin_charts.js` (PH-S43, PH-S155, PH-S275, PH-S284, PH-S287, PH-S294, PH-S297, PH-S314, PH-S317, PH-S324, PH-S327, PH-S334, PH-S337, PH-S344, PH-S347, PH-S353, PH-S375, PH-S376).

use crate::format::escape_html;
use crate::table::{empty_state_html, render_table_html};
use crate::time::{format_rfc3339, now as time_now, parse_rfc3339, UtcTimestamp};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Metric keys collected for sparklines / summary (`POOLAI_ML_METRIC_KEYS` in JS).
pub const ML_METRIC_KEYS: &[&str] = &[
    "latency_ms",
    "memory_mb",
    "flops",
    "compression_ratio",
    "bytes_in",
    "bytes_out",
    "accuracy",
    "final_loss",
    "f1_proxy",
    "epochs_run",
    "size_mb_before",
    "size_mb_after",
    "max_abs_recon_error",
    "samples_evaluated",
    "pruned_count",
    "sparsity_ratio",
    "feature_dim",
    "sample_count",
];

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ChartPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ChartScale {
    pub min: f64,
    pub max: f64,
    pub range: f64,
    #[serde(rename = "chartWidth")]
    pub chart_width: f64,
    #[serde(rename = "chartHeight")]
    pub chart_height: f64,
    pub padding: f64,
    pub points: Vec<ChartPoint>,
    pub polyline: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MlStepRow {
    #[serde(rename = "pipelineId")]
    pub pipeline_id: String,
    #[serde(rename = "pipelineName")]
    pub pipeline_name: String,
    #[serde(rename = "pipelineStatus")]
    pub pipeline_status: String,
    #[serde(rename = "stepId")]
    pub step_id: String,
    #[serde(rename = "stepStatus")]
    pub step_status: String,
    #[serde(rename = "stepKind")]
    pub step_kind: String,
    pub output: Value,
}

/// Mirrors `poolaiParseMlNumeric(val)`.
pub fn parse_ml_numeric(value: Option<&str>) -> Option<f64> {
    let raw = value.filter(|s| !s.is_empty())?;
    let n: f64 = raw.parse().ok()?;
    if n.is_finite() {
        Some(n)
    } else {
        None
    }
}

fn value_to_display_string(v: &Value) -> Option<String> {
    if v.is_null() {
        return None;
    }
    if let Some(s) = v.as_str() {
        if s.is_empty() {
            return None;
        }
        return Some(s.to_string());
    }
    Some(v.to_string())
}

/// Mirrors `poolaiFormatMlMetricSummary(output)` — up to 4 `key=value` pairs.
pub fn format_ml_metric_summary(output: &Value) -> String {
    let Some(obj) = output.as_object() else {
        return "—".to_string();
    };
    let mut parts = Vec::new();
    for key in ML_METRIC_KEYS {
        if let Some(v) = obj.get(*key) {
            if let Some(display) = value_to_display_string(v) {
                parts.push(format!("{key}={display}"));
            }
        }
        if parts.len() >= 4 {
            break;
        }
    }
    if parts.is_empty() {
        if let Some(status) = obj.get("status").and_then(value_to_display_string) {
            return format!("status={status}");
        }
        return "—".to_string();
    }
    parts.join(", ")
}

/// Mirrors `poolaiMetricPointValues(data)`.
pub fn metric_point_values(data: &[Value]) -> Vec<f64> {
    data.iter()
        .map(|d| {
            d.get("value")
                .and_then(|v| {
                    if let Some(n) = v.as_f64() {
                        Some(n)
                    } else if let Some(s) = v.as_str() {
                        parse_ml_numeric(Some(s))
                    } else {
                        None
                    }
                })
                .unwrap_or(0.0)
        })
        .collect()
}

/// Mirrors `poolaiChartScale(values, width, height, padding)`.
pub fn chart_scale(values: &[f64], width: f64, height: f64, padding: f64) -> ChartScale {
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min = if min.is_finite() { min } else { 0.0 };
    let max = if max.is_finite() { max } else { 0.0 };
    let range = if (max - min).abs() < f64::EPSILON {
        1.0
    } else {
        max - min
    };
    let chart_width = width - padding * 2.0;
    let chart_height = height - padding * 2.0;
    let denom = (values.len().saturating_sub(1).max(1)) as f64;
    let points: Vec<ChartPoint> = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = padding + (i as f64 / denom) * chart_width;
            let y = padding + chart_height - ((*v - min) / range) * chart_height;
            ChartPoint { x, y }
        })
        .collect();
    let polyline = points
        .iter()
        .map(|p| format!("{},{}", p.x, p.y))
        .collect::<Vec<_>>()
        .join(" ");
    ChartScale {
        min,
        max,
        range,
        chart_width,
        chart_height,
        padding,
        points,
        polyline,
    }
}

/// Mirrors `poolaiFlattenMlStepRows(pipelines)`.
pub fn flatten_ml_step_rows(pipelines: &[Value]) -> Vec<MlStepRow> {
    let mut rows = Vec::new();
    for pipeline in pipelines {
        let Some(obj) = pipeline.as_object() else {
            continue;
        };
        let pipeline_id = obj
            .get("id")
            .and_then(value_to_display_string)
            .unwrap_or_default();
        let pipeline_name = obj
            .get("name")
            .and_then(value_to_display_string)
            .unwrap_or_else(|| {
                if pipeline_id.is_empty() {
                    "pipeline".to_string()
                } else {
                    pipeline_id.clone()
                }
            });
        let pipeline_status = obj
            .get("status")
            .and_then(value_to_display_string)
            .unwrap_or_default();
        let step_results = obj.get("step_results").and_then(|v| v.as_object());
        let Some(step_results) = step_results else {
            continue;
        };
        for (step_id, step_val) in step_results {
            let step_obj = step_val.as_object();
            let step_status = step_obj
                .and_then(|s| s.get("status"))
                .and_then(value_to_display_string)
                .unwrap_or_default();
            let output = step_obj
                .and_then(|s| s.get("output"))
                .cloned()
                .unwrap_or(Value::Object(Default::default()));
            let output_obj = output.as_object();
            let step_kind = output_obj
                .and_then(|o| o.get("step_kind").and_then(value_to_display_string))
                .or_else(|| {
                    output_obj.and_then(|o| o.get("step_id").and_then(value_to_display_string))
                })
                .unwrap_or_else(|| step_id.clone());
            rows.push(MlStepRow {
                pipeline_id: pipeline_id.clone(),
                pipeline_name: pipeline_name.clone(),
                pipeline_status: pipeline_status.clone(),
                step_id: step_id.clone(),
                step_status,
                step_kind,
                output,
            });
        }
    }
    rows
}

/// Mirrors `poolaiCollectMlSparklineSeries(rows)` — label → numeric series.
pub fn collect_ml_sparkline_series(rows: &[MlStepRow]) -> BTreeMap<String, Vec<f64>> {
    let mut series: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for row in rows {
        let kind = if row.step_kind.is_empty() {
            "step".to_string()
        } else {
            row.step_kind.clone()
        };
        let Some(output) = row.output.as_object() else {
            continue;
        };
        for key in ML_METRIC_KEYS {
            let raw = output.get(*key).and_then(value_to_display_string);
            let Some(raw) = raw else {
                continue;
            };
            let Some(n) = parse_ml_numeric(Some(&raw)) else {
                continue;
            };
            let label = format!("{kind} · {key}");
            series.entry(label).or_default().push(n);
        }
    }
    series
}

/// Mirrors `poolaiRenderSparkline(label, values, opts)` — compact sparkline card HTML (PH-S275).
pub fn render_sparkline_html(
    label: &str,
    values: &[f64],
    width: f64,
    height: f64,
    avg_label: &str,
) -> String {
    if values.is_empty() {
        return String::new();
    }
    let scale = chart_scale(values, width, height, 4.0);
    let avg = values.iter().sum::<f64>() / values.len() as f64;
    let w = width.round() as u32;
    let h = height.round() as u32;
    format!(
        concat!(
            r#"<div class="metric-sparkline-card">"#,
            r#"<div class="metric-sparkline-label">{label}</div>"#,
            r#"<svg width="{w}" height="{h}" class="metric-sparkline-svg" role="img" aria-label="{label}">"#,
            r#"<polyline points="{poly}" fill="none" stroke="var(--primary, #67e480)" stroke-width="1.5" />"#,
            r#"</svg>"#,
            r#"<div class="metric-sparkline-avg"><span class="metric-sparkline-avg-label">{avg_lbl}</span>"#,
            r#"<strong>{avg:.1}</strong></div></div>"#
        ),
        label = escape_html(label),
        w = w,
        h = h,
        poly = scale.polyline,
        avg_lbl = escape_html(avg_label),
        avg = avg
    )
}

/// Mirrors JS `poolaiSanitizeChartId` (PH-S297).
pub fn sanitize_chart_id(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Mirrors `poolaiRenderLineChart` empty state.
pub fn render_line_chart_empty_html(no_data_label: &str) -> String {
    format!(r#"<div class="muted">{}</div>"#, escape_html(no_data_label))
}

/// Mirrors `poolaiRenderLineChart(metricName, data, opts)` (PH-S284).
#[allow(clippy::too_many_arguments)]
pub fn render_line_chart_html(
    metric_name: &str,
    values: &[f64],
    width: f64,
    height: f64,
    padding: f64,
    points_label: &str,
    stat_min_lbl: &str,
    stat_max_lbl: &str,
    stat_avg_lbl: &str,
) -> String {
    if values.is_empty() {
        return render_line_chart_empty_html("No data available");
    }
    let scale = chart_scale(values, width, height, padding);
    let avg = values.iter().sum::<f64>() / values.len() as f64;
    let grad_id = format!("grad-{}", sanitize_chart_id(metric_name));
    let w = width.round() as u32;
    let h = height.round() as u32;
    let circles: String = scale
        .points
        .iter()
        .map(|p| {
            format!(
                r#"<circle cx="{:.1}" cy="{:.1}" r="3" fill="var(--primary, #67e480)" />"#,
                p.x, p.y
            )
        })
        .collect();
    format!(
        concat!(
            r#"<div class="metric-chart-container">"#,
            r#"<h4>{title}</h4>"#,
            r#"<svg width="{w}" height="{h}" class="metric-chart-svg" role="img" aria-label="{title}">"#,
            r#"<defs><linearGradient id="{grad}" x1="0%" y1="0%" x2="0%" y2="100%">"#,
            r#"<stop offset="0%" style="stop-color:var(--primary, #67e480);stop-opacity:0.3" />"#,
            r#"<stop offset="100%" style="stop-color:var(--primary, #67e480);stop-opacity:0.05" />"#,
            r#"</linearGradient></defs>"#,
            r#"<rect x="{pad:.0}" y="{pad:.0}" width="{cw:.0}" height="{ch:.0}" fill="url(#{grad})" />"#,
            r#"<polyline points="{poly}" fill="none" stroke="var(--primary, #67e480)" stroke-width="2" />"#,
            r#"{circles}"#,
            r#"<text x="{pad:.0}" y="{ymax:.0}" fill="var(--text, #f8f8f2)" font-size="12">{maxv:.1}</text>"#,
            r#"<text x="{pad:.0}" y="{ymin:.0}" fill="var(--text, #f8f8f2)" font-size="12">{minv:.1}</text>"#,
            r#"<text x="{xend:.0}" y="{ymin:.0}" fill="var(--text-muted, #a8b0bf)" font-size="10" text-anchor="end">{pts}</text>"#,
            r#"</svg>"#,
            r#"<div class="metric-stats">"#,
            r#"<span>{stat_min} <strong>{minv2:.2}</strong></span>"#,
            r#"<span>{stat_max} <strong>{maxv2:.2}</strong></span>"#,
            r#"<span>{stat_avg} <strong>{avg:.2}</strong></span>"#,
            r#"</div></div>"#
        ),
        title = escape_html(metric_name),
        w = w,
        h = h,
        grad = grad_id,
        pad = scale.padding,
        cw = scale.chart_width,
        ch = scale.chart_height,
        poly = scale.polyline,
        circles = circles,
        ymax = scale.padding - 10.0,
        ymin = height - scale.padding + 20.0,
        maxv = scale.max,
        minv = scale.min,
        xend = width - scale.padding,
        pts = escape_html(points_label),
        stat_min = escape_html(stat_min_lbl),
        stat_max = escape_html(stat_max_lbl),
        stat_avg = escape_html(stat_avg_lbl),
        minv2 = scale.min,
        maxv2 = scale.max,
        avg = avg
    )
}

/// Mirrors `poolaiGroupMetricsByName(metrics)` (PH-S287).
pub fn group_metrics_by_name(data: &[Value]) -> BTreeMap<String, Vec<Value>> {
    let mut by: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for m in data {
        let key = m
            .get("metric")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();
        by.entry(key).or_default().push(m.clone());
    }
    by
}

fn encode_uri_component(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Mirrors admin contract `GET .../monitoring/metrics?metric=&limit=` (PH-S366).
pub fn build_monitoring_metric_latest_url(metric_name: &str, limit: u32) -> String {
    format!(
        "/api/enterprise/monitoring/metrics?metric={}&limit={limit}",
        encode_uri_component(metric_name),
    )
}

/// Mirrors `poolaiFetchMetricHistory` URL (PH-S314).
pub fn build_metric_history_url(
    metric_name: &str,
    start_time: &str,
    end_time: &str,
    limit: u32,
) -> String {
    format!(
        "/api/enterprise/monitoring/metrics?metric={}&start_time={}&end_time={}&limit={limit}",
        encode_uri_component(metric_name),
        encode_uri_component(start_time),
        encode_uri_component(end_time),
    )
}

/// Query string only for metric history fetch (PH-S441).
pub fn build_metric_history_query(
    metric_name: &str,
    start_time: &str,
    end_time: &str,
    limit: u32,
) -> String {
    format!(
        "metric={}&start_time={}&end_time={}&limit={limit}",
        encode_uri_component(metric_name),
        encode_uri_component(start_time),
        encode_uri_component(end_time),
    )
}

/// Mirrors `poolaiFetchMetricsWindow` URL (PH-S317).
pub fn build_metrics_window_url(start_time: &str, end_time: &str, limit: u32) -> String {
    format!(
        "/api/enterprise/monitoring/metrics?start_time={}&end_time={}&limit={limit}",
        encode_uri_component(start_time),
        encode_uri_component(end_time),
    )
}

fn parse_rfc3339_utc(raw: &str) -> Option<UtcTimestamp> {
    parse_rfc3339(raw)
}

/// Mirrors `poolaiFetchMetricHistory` with relative hours window (PH-S334).
pub fn build_metric_history_url_with_hours(
    metric_name: &str,
    hours: u32,
    limit: u32,
    now_rfc3339: &str,
) -> String {
    let now = parse_rfc3339_utc(now_rfc3339).unwrap_or_else(time_now);
    let start = now - jiff::SignedDuration::from_hours(hours as i64);
    build_metric_history_url(
        metric_name,
        &format_rfc3339(start),
        &format_rfc3339(now),
        limit,
    )
}

/// Mirrors `poolaiFetchMetricsWindow` with relative hours window (PH-S337).
pub fn build_metrics_window_url_with_hours(hours: u32, limit: u32, now_rfc3339: &str) -> String {
    let now = parse_rfc3339_utc(now_rfc3339).unwrap_or_else(time_now);
    let start = now - jiff::SignedDuration::from_hours(hours as i64);
    build_metrics_window_url(&format_rfc3339(start), &format_rfc3339(now), limit)
}

/// Mirrors `poolaiFetchMlPipelines` URL (PH-S324).
pub fn build_ml_pipelines_url() -> String {
    "/api/enterprise/ai-ml/pipeline".to_string()
}

/// Mirrors `poolaiRunMlPipelineDemo` URL (PH-S327).
pub fn build_ml_pipeline_demo_url() -> String {
    "/api/enterprise/ai-ml/pipeline/demo".to_string()
}

/// Mirrors `poolaiRenderMlPipelineMetricsPanel` (PH-S43, PH-S450 wasm-first).
pub fn render_ml_pipeline_metrics_panel_html(
    pipelines_json: &str,
    title: &str,
    empty_message: &str,
    empty_hint: &str,
    columns_json: &str,
    avg_label: &str,
) -> String {
    let pipelines: Vec<Value> = serde_json::from_str(pipelines_json).unwrap_or_default();
    let rows = flatten_ml_step_rows(&pipelines);
    if rows.is_empty() {
        return format!(
            r#"<div class="admin-card ml-pipeline-metrics-panel"><h3>{}</h3>{}</div>"#,
            escape_html(title),
            empty_state_html(empty_message, Some(empty_hint), "🧠", None)
        );
    }
    let series = collect_ml_sparkline_series(&rows);
    let spark_parts: Vec<String> = series
        .iter()
        .take(6)
        .filter_map(|(label, values)| {
            if values.is_empty() {
                None
            } else {
                Some(render_sparkline_html(label, values, 220.0, 44.0, avg_label))
            }
        })
        .collect();
    let table_rows: Vec<Vec<String>> = rows
        .iter()
        .map(|r| {
            let status_cls = match r.step_status.to_ascii_lowercase().as_str() {
                "completed" => "active",
                "failed" => "error",
                _ => "warning",
            };
            vec![
                escape_html(&r.pipeline_name),
                escape_html(&r.step_id),
                format!(r#"<code>{}</code>"#, escape_html(&r.step_kind)),
                format!(
                    r#"<span class="status-badge {status_cls}">{}</span>"#,
                    escape_html(if r.step_status.is_empty() {
                        "—"
                    } else {
                        &r.step_status
                    })
                ),
                escape_html(format_ml_metric_summary(&r.output)),
            ]
        })
        .collect();
    let rows_json = serde_json::to_string(&table_rows).unwrap_or_else(|_| "[]".into());
    let table_html = render_table_html(columns_json, &rows_json, "{}");
    format!(
        r#"<div class="admin-card ml-pipeline-metrics-panel"><h3>{} ({})</h3>{}{}</div>"#,
        escape_html(title),
        rows.len(),
        if spark_parts.is_empty() {
            String::new()
        } else {
            format!(
                r#"<div class="metrics-sparklines-grid ml-step-sparklines">{}</div>"#,
                spark_parts.join("")
            )
        },
        table_html
    )
}

/// Monitoring active alerts table HTML (PH-S461 wasm glue).
#[allow(clippy::too_many_arguments)]
pub fn render_monitoring_alerts_panel_html(
    alerts_json: &str,
    na_label: &str,
    ack_label: &str,
    active_label: &str,
    ack_btn_label: &str,
    col_severity: &str,
    col_metric: &str,
    col_current: &str,
    col_threshold: &str,
    col_triggered: &str,
    col_status: &str,
    col_actions: &str,
    table_aria: &str,
    empty_message: &str,
) -> String {
    use crate::format::{alert_severity_badge_class, escape_html};
    use crate::table::empty_state_html;

    let alerts: Vec<Value> = serde_json::from_str(alerts_json).unwrap_or_default();
    if alerts.is_empty() {
        return empty_state_html(empty_message, None, "✅", None);
    }
    let rows: String = alerts
        .iter()
        .map(|a| {
            let severity = a
                .get("severity")
                .and_then(|v| v.as_str())
                .unwrap_or("WARNING");
            let severity_class = alert_severity_badge_class(Some(severity));
            let metric = a
                .get("metric")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            let current = a
                .get("current_value")
                .map(|v| v.to_string())
                .unwrap_or_else(|| na_label.to_string());
            let threshold = a
                .get("threshold")
                .map(|v| v.to_string())
                .unwrap_or_else(|| na_label.to_string());
            let triggered = a
                .get("triggered_at")
                .and_then(|v| v.as_str())
                .map(escape_html)
                .unwrap_or_else(|| escape_html(na_label));
            let acknowledged = a.get("acknowledged").and_then(|v| v.as_bool()) == Some(true);
            let status_cell = if acknowledged {
                format!(r#"<span class="muted">{}</span>"#, escape_html(ack_label))
            } else {
                format!(
                    r#"<span class="status-badge active">{}</span>"#,
                    escape_html(active_label)
                )
            };
            let id = a.get("id").cloned().unwrap_or(Value::Null);
            let id_json = serde_json::to_string(&id).unwrap_or_else(|_| "null".to_string());
            let action_cell = if acknowledged {
                String::new()
            } else {
                format!(
                    r#"<button type="button" class="btn btn-sm" onclick='acknowledgeAlert({})'>{}</button>"#,
                    id_json,
                    escape_html(ack_btn_label)
                )
            };
            format!(
                r#"<tr>
                  <td><span class="status-badge {}">{}</span></td>
                  <td><strong>{}</strong></td>
                  <td>{}</td>
                  <td>{}</td>
                  <td>{}</td>
                  <td>{}</td>
                  <td>{}</td>
                </tr>"#,
                severity_class,
                escape_html(severity),
                escape_html(metric),
                escape_html(&current),
                escape_html(&threshold),
                triggered,
                status_cell,
                action_cell
            )
        })
        .collect();
    format!(
        r#"<div class="admin-table-container"><table class="admin-table" aria-label="{}">
            <thead>
              <tr>
                <th>{}</th>
                <th>{}</th>
                <th>{}</th>
                <th>{}</th>
                <th>{}</th>
                <th>{}</th>
                <th class="admin-table-actions-col" data-no-sort="1">{}</th>
              </tr>
            </thead>
            <tbody>{}</tbody>
          </table></div>"#,
        escape_html(table_aria),
        escape_html(col_severity),
        escape_html(col_metric),
        escape_html(col_current),
        escape_html(col_threshold),
        escape_html(col_triggered),
        escape_html(col_status),
        escape_html(col_actions),
        rows
    )
}

/// Monitoring dashboards table HTML (PH-S470 wasm glue).
#[allow(clippy::too_many_arguments)]
pub fn render_monitoring_dashboards_panel_html(
    dashboards_json: &str,
    col_name: &str,
    col_description: &str,
    col_metrics: &str,
    col_public: &str,
    col_created: &str,
    table_aria: &str,
    em_dash: &str,
    na_label: &str,
    public_label: &str,
    private_label: &str,
    metrics_n_template: &str,
    empty_message: &str,
) -> String {
    use crate::format::escape_html;
    use crate::table::empty_state_html;

    let dashboards: Vec<Value> = serde_json::from_str(dashboards_json).unwrap_or_default();
    if dashboards.is_empty() {
        return empty_state_html(empty_message, None, "📊", None);
    }
    let rows: String = dashboards
        .iter()
        .map(|d| {
            let name = d.get("name").and_then(|v| v.as_str()).unwrap_or("unnamed");
            let description = d
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or(em_dash);
            let metrics_len = d
                .get("metrics")
                .and_then(|v| v.as_array())
                .map(|a| a.len())
                .unwrap_or(0);
            let metrics_label = metrics_n_template.replace("{n}", &metrics_len.to_string());
            let is_public = d.get("is_public").and_then(|v| v.as_bool()) == Some(true);
            let public_cell = if is_public {
                format!(
                    r#"<span class="status-badge active">{}</span>"#,
                    escape_html(public_label)
                )
            } else {
                format!(
                    r#"<span class="status-badge inactive">{}</span>"#,
                    escape_html(private_label)
                )
            };
            let created = d
                .get("created_at")
                .and_then(|v| v.as_str())
                .map(escape_html)
                .unwrap_or_else(|| escape_html(na_label));
            format!(
                r#"<tr>
                  <td><strong>{}</strong></td>
                  <td>{}</td>
                  <td>{}</td>
                  <td>{}</td>
                  <td>{}</td>
                </tr>"#,
                escape_html(name),
                escape_html(description),
                escape_html(&metrics_label),
                public_cell,
                created
            )
        })
        .collect();
    format!(
        r#"<div class="admin-table-container"><table class="admin-table" aria-label="{}">
            <thead>
              <tr>
                <th>{}</th>
                <th>{}</th>
                <th>{}</th>
                <th>{}</th>
                <th>{}</th>
              </tr>
            </thead>
            <tbody>{}</tbody>
          </table></div>"#,
        escape_html(table_aria),
        escape_html(col_name),
        escape_html(col_description),
        escape_html(col_metrics),
        escape_html(col_public),
        escape_html(col_created),
        rows
    )
}

/// Mirrors `poolaiFetchMonitoringAlerts` URL (PH-S344).
pub fn build_monitoring_alerts_url(limit: u32, acknowledged: Option<bool>) -> String {
    let mut url = format!("/api/enterprise/monitoring/alerts?limit={limit}");
    if let Some(ack) = acknowledged {
        url.push_str(&format!("&acknowledged={ack}"));
    }
    url
}

/// Mirrors active (unacknowledged) alerts list URL on monitoring page (PH-S355).
pub fn build_monitoring_active_alerts_url(limit: u32) -> String {
    build_monitoring_alerts_url(limit, Some(false))
}

/// Mirrors `loadAlertRules` fetch URL (PH-S347).
pub fn build_alert_rules_url() -> String {
    "/api/enterprise/monitoring/alert-rules".to_string()
}

/// Mirrors monitoring dashboards list/create URL.
pub fn build_monitoring_dashboards_url() -> String {
    "/api/enterprise/monitoring/dashboards".to_string()
}

/// Mirrors `acknowledgeAlert` POST URL.
pub fn build_monitoring_alert_acknowledge_url(alert_id: &str) -> String {
    format!(
        "/api/enterprise/monitoring/alerts/{}/acknowledge",
        encode_uri_component(alert_id)
    )
}

/// Mirrors dashboard `GET /api/v1/admin/overview` (PH-S376).
pub fn build_admin_overview_url() -> String {
    "/api/v1/admin/overview".to_string()
}

/// Dashboard metrics sparkline window — default 1h / 60 points (PH-S386 wasm glue).
pub fn build_dashboard_metrics_window_url(hours: u32, limit: u32, now_rfc3339: &str) -> String {
    build_metrics_window_url_with_hours(hours, limit, now_rfc3339)
}

/// Mirrors dashboard recent activity `GET /api/enterprise/audit/events?limit=` (PH-S375).
pub fn build_audit_events_url(limit: u32) -> String {
    format!("/api/enterprise/audit/events?limit={limit}")
}

/// Mirrors `poolaiRenderMetricsChartGrid` card wrapper (PH-S294).
pub fn render_metrics_chart_grid_html(title: &str, parts: &[String]) -> String {
    if parts.is_empty() {
        return String::new();
    }
    format!(
        r#"<div class="admin-card"><h3>{}</h3><div class="metrics-charts-grid">{}</div></div>"#,
        escape_html(title),
        parts.join("")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_ml_numeric_cases() {
        assert_eq!(parse_ml_numeric(None), None);
        assert_eq!(parse_ml_numeric(Some("")), None);
        assert_eq!(parse_ml_numeric(Some("0.95")), Some(0.95));
        assert_eq!(parse_ml_numeric(Some("nan")), None);
    }

    #[test]
    fn format_ml_metric_summary_limits_four() {
        let output = json!({
            "latency_ms": 12,
            "memory_mb": 64,
            "flops": 1000,
            "accuracy": 0.9,
            "final_loss": 0.1
        });
        let s = format_ml_metric_summary(&output);
        assert_eq!(s.matches(',').count(), 3);
        assert!(s.contains("latency_ms=12"));
        assert!(!s.contains("final_loss"));
    }

    #[test]
    fn format_ml_metric_summary_status_fallback() {
        let output = json!({ "status": "ok" });
        assert_eq!(format_ml_metric_summary(&output), "status=ok");
        assert_eq!(format_ml_metric_summary(&json!(null)), "—");
    }

    #[test]
    fn metric_point_values_extracts_values() {
        let data = vec![json!({"value": 1.5}), json!({"value": null}), json!({})];
        assert_eq!(metric_point_values(&data), vec![1.5, 0.0, 0.0]);
    }

    #[test]
    fn chart_scale_polyline_matches_js_shape() {
        let scale = chart_scale(&[1.0, 3.0, 2.0], 100.0, 50.0, 4.0);
        assert_eq!(scale.points.len(), 3);
        assert!(scale.polyline.contains(','));
        assert!(scale.max >= scale.min);
    }

    #[test]
    fn flatten_ml_step_rows_shape() {
        let pipelines = vec![json!({
            "id": "p1",
            "name": "demo",
            "status": "running",
            "step_results": {
                "train": {
                    "status": "completed",
                    "output": { "step_kind": "train", "accuracy": "0.91" }
                }
            }
        })];
        let rows = flatten_ml_step_rows(&pipelines);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].pipeline_id, "p1");
        assert_eq!(rows[0].step_kind, "train");
    }

    #[test]
    fn collect_ml_sparkline_series_labels() {
        let rows = flatten_ml_step_rows(&[json!({
            "id": "p1",
            "step_results": {
                "s1": {
                    "status": "completed",
                    "output": { "step_kind": "train", "accuracy": "0.9", "latency_ms": "12" }
                }
            }
        })]);
        let series = collect_ml_sparkline_series(&rows);
        assert!(series.contains_key("train · accuracy"));
        assert!(series.contains_key("train · latency_ms"));
    }

    #[test]
    fn render_sparkline_html_ph_s275() {
        let html = render_sparkline_html("cpu", &[1.0, 3.0, 2.0], 200.0, 40.0, "Avg: ");
        assert!(html.contains("metric-sparkline-card"));
        assert!(html.contains("metric-sparkline-svg"));
        assert!(html.contains("<polyline"));
        assert!(html.contains("Avg:"));
    }

    #[test]
    fn render_line_chart_html_ph_s284() {
        let html = render_line_chart_html(
            "cpu",
            &[1.0, 3.0, 2.0],
            600.0,
            200.0,
            40.0,
            "3 points",
            "Min:",
            "Max:",
            "Avg:",
        );
        assert!(html.contains("metric-chart-container"));
        assert!(html.contains("metric-chart-svg"));
        assert!(html.contains("<polyline"));
    }

    #[test]
    fn group_metrics_by_name_ph_s287() {
        let grouped = group_metrics_by_name(&[
            json!({"metric": "a", "value": 1}),
            json!({"metric": "b", "value": 2}),
            json!({"metric": "a", "value": 3}),
        ]);
        assert_eq!(grouped.get("a").map(|v| v.len()), Some(2));
        assert_eq!(grouped.get("b").map(|v| v.len()), Some(1));
    }

    #[test]
    fn render_line_chart_empty_html_ph_s304() {
        let html = render_line_chart_empty_html("No data");
        assert!(html.contains("muted"));
        assert!(html.contains("No data"));
    }

    #[test]
    fn build_metric_history_url_with_hours_ph_s334() {
        let url =
            build_metric_history_url_with_hours("cpu.usage", 24, 200, "2026-01-02T12:00:00.000Z");
        assert!(url.contains("cpu%2Eusage"));
        assert!(url.contains("start_time="));
        assert!(url.contains("limit=200"));
    }

    #[test]
    fn build_metrics_window_url_with_hours_ph_s337() {
        let url = build_metrics_window_url_with_hours(1, 60, "2026-01-02T12:00:00.000Z");
        assert!(url.starts_with("/api/enterprise/monitoring/metrics?"));
        assert!(!url.contains("metric="));
        assert!(url.contains("limit=60"));
    }

    #[test]
    fn build_monitoring_metric_latest_url_ph_s366() {
        let url = build_monitoring_metric_latest_url("cpu_usage", 10);
        assert_eq!(
            url,
            "/api/enterprise/monitoring/metrics?metric=cpu_usage&limit=10"
        );
    }

    #[test]
    fn build_metric_history_query_ph_s441() {
        let q = build_metric_history_query(
            "cpu.usage",
            "2026-01-01T00:00:00Z",
            "2026-01-02T00:00:00Z",
            100,
        );
        assert!(q.starts_with("metric=cpu%2Eusage"));
        assert!(q.contains("start_time="));
        assert!(q.contains("limit=100"));
        assert!(!q.starts_with('/'));
    }

    #[test]
    fn build_metric_history_url_ph_s314() {
        let url = build_metric_history_url(
            "cpu.usage",
            "2026-01-01T00:00:00.000Z",
            "2026-01-02T00:00:00.000Z",
            200,
        );
        assert!(url.contains("cpu%2Eusage"));
        assert!(url.contains("start_time="));
        assert!(url.contains("limit=200"));
    }

    #[test]
    fn build_metrics_window_url_ph_s317() {
        let url =
            build_metrics_window_url("2026-01-01T00:00:00.000Z", "2026-01-02T00:00:00.000Z", 60);
        assert!(url.starts_with("/api/enterprise/monitoring/metrics?"));
        assert!(!url.contains("metric="));
        assert!(url.contains("limit=60"));
    }

    #[test]
    fn render_ml_pipeline_metrics_panel_html_ph_s450() {
        let html = render_ml_pipeline_metrics_panel_html(
            "[]",
            "ML Pipeline Step Metrics",
            "No ML pipeline step metrics yet",
            "Run the demo pipeline",
            r#"["Pipeline","Step","Kind","Status","Metrics"]"#,
            "Avg: ",
        );
        assert!(html.contains("ml-pipeline-metrics-panel"));
        assert!(html.contains("No ML pipeline step metrics yet"));
    }

    #[test]
    fn render_monitoring_alerts_panel_html_ph_s461() {
        let html = render_monitoring_alerts_panel_html(
            "[]",
            "N/A",
            "Acknowledged",
            "Active",
            "Acknowledge",
            "Severity",
            "Metric",
            "Current Value",
            "Threshold",
            "Triggered",
            "Status",
            "Actions",
            "Active Alerts",
            "No active alerts",
        );
        assert!(html.contains("No active alerts"));
    }

    #[test]
    fn render_monitoring_dashboards_panel_html_ph_s470() {
        let html = render_monitoring_dashboards_panel_html(
            r#"[{"name":"ops","description":"main","metrics":["cpu"],"is_public":true,"created_at":"2026-06-18"}]"#,
            "Name",
            "Description",
            "Metrics",
            "Public",
            "Created",
            "Dashboards",
            "—",
            "N/A",
            "Public",
            "Private",
            "{n} metrics",
            "No dashboards",
        );
        assert!(html.contains("ops"));
        assert!(html.contains("1 metrics"));
    }

    #[test]
    fn build_ml_pipelines_url_ph_s324() {
        assert_eq!(build_ml_pipelines_url(), "/api/enterprise/ai-ml/pipeline");
    }

    #[test]
    fn build_ml_pipeline_demo_url_ph_s327() {
        assert_eq!(
            build_ml_pipeline_demo_url(),
            "/api/enterprise/ai-ml/pipeline/demo"
        );
    }

    #[test]
    fn build_monitoring_alerts_url_ph_s344() {
        assert_eq!(
            build_monitoring_alerts_url(20, None),
            "/api/enterprise/monitoring/alerts?limit=20"
        );
        assert_eq!(
            build_monitoring_alerts_url(5, Some(false)),
            "/api/enterprise/monitoring/alerts?limit=5&acknowledged=false"
        );
    }

    #[test]
    fn build_monitoring_active_alerts_url_ph_s355() {
        assert_eq!(
            build_monitoring_active_alerts_url(20),
            "/api/enterprise/monitoring/alerts?limit=20&acknowledged=false"
        );
    }

    #[test]
    fn build_alert_rules_url_ph_s347() {
        assert_eq!(
            build_alert_rules_url(),
            "/api/enterprise/monitoring/alert-rules"
        );
    }

    #[test]
    fn build_monitoring_dashboards_url_wasm_glue() {
        assert_eq!(
            build_monitoring_dashboards_url(),
            "/api/enterprise/monitoring/dashboards"
        );
    }

    #[test]
    fn build_monitoring_alert_acknowledge_url_wasm_glue() {
        assert_eq!(
            build_monitoring_alert_acknowledge_url("alert/1"),
            "/api/enterprise/monitoring/alerts/alert%2F1/acknowledge"
        );
    }

    #[test]
    fn sanitize_chart_id_ph_s297() {
        assert_eq!(sanitize_chart_id("cpu.usage"), "cpu_usage");
        assert_eq!(sanitize_chart_id("a-b_c"), "a-b_c");
    }

    #[test]
    fn render_metrics_chart_grid_html_ph_s294() {
        let html = render_metrics_chart_grid_html(
            "Metrics",
            &["<div class=\"metric-chart-container\">x</div>".into()],
        );
        assert!(html.contains("admin-card"));
        assert!(html.contains("metrics-charts-grid"));
        assert!(html.contains("metric-chart-container"));
        assert!(render_metrics_chart_grid_html("Empty", &[]).is_empty());
    }

    #[test]
    fn build_audit_events_url_ph_s375() {
        assert_eq!(
            build_audit_events_url(10),
            "/api/enterprise/audit/events?limit=10"
        );
    }

    #[test]
    fn build_dashboard_metrics_window_url_ph_s386() {
        let url = build_dashboard_metrics_window_url(1, 60, "2026-01-02T12:00:00.000Z");
        assert!(url.starts_with("/api/enterprise/monitoring/metrics?"));
        assert!(url.contains("limit=60"));
    }

    #[test]
    fn build_admin_overview_url_ph_s376() {
        assert_eq!(build_admin_overview_url(), "/api/v1/admin/overview");
    }
}
