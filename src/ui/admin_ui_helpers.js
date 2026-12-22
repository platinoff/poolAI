// TC-6 (2026-12-22): the browser wasm UI module was removed - canon 2027 keeps
// wasm for compute only. This plain-JS object keeps the legacy admin call sites
// (`window.poolaiUiWasm.*`) working until their pages migrate to Topcoat.
// It is NOT WebAssembly: no module is loaded and no .wasm is served.
(function () {
  var h = (window.poolaiUiWasm = window.poolaiUiWasm || {});
  h.ready = true;

  function pad(n, w) {
    n = String(n);
    while (n.length < w) n = '0' + n;
    return n;
  }
  function utcDate(d) {
    return d.getUTCFullYear() + '-' + pad(d.getUTCMonth() + 1, 2) + '-' + pad(d.getUTCDate(), 2);
  }
  function utcTime(d) {
    return pad(d.getUTCHours(), 2) + ':' + pad(d.getUTCMinutes(), 2) + ':' + pad(d.getUTCSeconds(), 2);
  }
  function utcDisplay(d) {
    return utcDate(d) + ' ' + utcTime(d) + ' UTC';
  }

  // Mirrors poolai_ui_core::pricing::format_usd_micro.
  if (!h.formatUsdMicro) h.formatUsdMicro = function (usdMicro) {
    var n = Number(usdMicro);
    if (usdMicro == null || !isFinite(n)) return '—';
    return (n / 1e6).toFixed(6) + ' USD';
  };

  // Mirrors poolai_ui_core::pricing::format_unix_secs.
  if (!h.formatUnixSecs) h.formatUnixSecs = function (secs) {
    var n = Number(secs);
    if (secs == null || !isFinite(n) || n <= 0) return '—';
    var d = new Date(Math.trunc(n) * 1000);
    if (isNaN(d.getTime())) return String(Math.trunc(n));
    return utcDate(d) + 'T' + utcTime(d) + 'Z';
  };

  // Mirrors poolai_ui_core::format::format_bytes.
  if (!h.formatBytes) h.formatBytes = function (bytes) {
    var b = Number(bytes) || 0;
    if (b === 0) return '0 B';
    var sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
    var i = Math.min(Math.floor(Math.log(b) / Math.log(1024)), sizes.length - 1);
    return (b / Math.pow(1024, i)).toFixed(2) + ' ' + sizes[i];
  };

  // Mirrors poolai_ui_core::format::format_topology_timestamp.
  if (!h.formatTopologyTimestamp) h.formatTopologyTimestamp = function (iso) {
    var s = iso == null ? '' : String(iso).trim();
    if (!s) return '-';
    var d = new Date(s);
    return isNaN(d.getTime()) ? '-' : utcDisplay(d);
  };

  // Mirrors poolai_ui_core::format::format_load_fraction.
  if (!h.formatLoadFraction) h.formatLoadFraction = function (x) {
    var n = Number(x);
    if (!isFinite(n)) return '-';
    return (n * 100).toFixed(1) + '%';
  };

  // Mirrors poolai_ui_core::format::format_latency_ms.
  if (!h.formatLatencyMs) h.formatLatencyMs = function (latency) {
    var n = Number(latency);
    if (!isFinite(n)) return latency + ' ms';
    return n.toFixed(2) + ' ms';
  };

  // Mirrors the former wasm leaseStateLabel: "active" | "expired" | "none".
  if (!h.leaseStateLabel) h.leaseStateLabel = function (expiresAt, nowRfc3339) {
    var raw = String(expiresAt || '');
    if (!raw) return 'none';
    var expires = Date.parse(raw);
    if (isNaN(expires)) return 'none';
    var now = Date.parse(String(nowRfc3339 || ''));
    if (isNaN(now)) now = Date.now();
    return now < expires ? 'active' : 'expired';
  };

  // Mirrors the former wasm compatStatusLabel.
  if (!h.compatStatusLabel) h.compatStatusLabel = function (status) {
    switch (String(status || '').trim().toLowerCase()) {
      case 'accepted':
        return 'Accepted';
      case 'upgrade_required':
        return 'Upgrade required';
      case 'unsupported':
        return 'Unsupported';
      default:
        return '—';
    }
  };

  // Mirrors the former wasm protocolVersionLabel.
  if (!h.protocolVersionLabel) h.protocolVersionLabel = function (raw) {
    var trimmed = String(raw || '').trim();
    if (!trimmed) return '—';
    var core = trimmed.split(/\s+/)[0] || trimmed;
    var versionPart = core.split('-')[0] || core;
    return versionPart.indexOf('.') >= 0 ? versionPart : trimmed;
  };

  // Mirrors poolai_ui_core::format::format_iso_datetime_display.
  if (!h.formatIsoDatetime) h.formatIsoDatetime = function (raw) {
    var s = raw == null ? '' : String(raw).trim();
    if (!s) return '—';
    var d = new Date(s);
    if (!isNaN(d.getTime())) return utcDisplay(d);
    if (/^-?\d+$/.test(s)) {
      var sd = new Date(parseInt(s, 10) * 1000);
      if (!isNaN(sd.getTime())) return utcDisplay(sd);
    }
    return s;
  };
})();
