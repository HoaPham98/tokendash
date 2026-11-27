/**
 * AI Usage Wallpaper HUD Controller
 * Connects to local daemon (:3848..3852), renders compact metrics & 7-day mini bar chart.
 * Features: Click-to-refresh, auto-refresh on unpause/visibilitychange, 12s timeout resilience.
 */

(function () {
  'use strict';

  const PORTS = [3848, 3849, 3850, 3851, 3852];
  let activePort = 3848;
  let chartMetric = 'Cost ($)';
  let refreshIntervalSec = 60;
  let refreshTimer = null;
  let cachedSummary = null;
  let isFetching = false;

  function formatCost(cost) {
    if (cost === undefined || cost === null) return '$0.00';
    return '$' + Number(cost).toFixed(2);
  }

  function formatTokens(tokens) {
    if (!tokens || tokens === 0) return '0';
    if (tokens >= 1e9) return (tokens / 1e9).toFixed(1) + 'B';
    if (tokens >= 1e6) return (tokens / 1e6).toFixed(1) + 'M';
    if (tokens >= 1e3) return (tokens / 1e3).toFixed(1) + 'K';
    return tokens.toLocaleString();
  }

  function formatPct(pct) {
    if (pct === undefined || pct === null) return '0.0%';
    return Number(pct).toFixed(1) + '%';
  }

  function getDayInitial(dateStr) {
    if (!dateStr) return '';
    try {
      const d = new Date(dateStr);
      const days = ['Su', 'M', 'Tu', 'W', 'Th', 'F', 'Sa'];
      return days[d.getDay()] || '';
    } catch {
      return '';
    }
  }

  function updateDom(summary, isLive = true) {
    if (!summary) return;

    // Status Dot
    const dot = document.getElementById('hud-status-dot');
    if (dot) {
      dot.className = `status-dot ${isLive ? 'online' : 'offline'}`;
      dot.title = isLive ? `Connected (: ${activePort}) - Click HUD to refresh` : 'Daemon Offline (Cached)';
    }

    // Top metrics
    const costEl = document.getElementById('hud-today-cost');
    const tokensEl = document.getElementById('hud-today-tokens');
    const cacheEl = document.getElementById('hud-cache-hit');

    if (costEl) costEl.textContent = formatCost(summary.today_cost);
    if (tokensEl) tokensEl.textContent = formatTokens(summary.today_tokens);
    if (cacheEl) cacheEl.textContent = formatPct(summary.cache_hit_pct);

    // 7-day Mini Bar Chart
    render7DayChart(summary.timeline || [], chartMetric, summary.today_cost, summary.today_tokens);

    // Update timestamp badge
    const badge = document.getElementById('hud-updated-badge');
    if (badge) {
      const now = new Date();
      const timeStr = now.toLocaleTimeString('en-US', { hour12: false, hour: '2-digit', minute: '2-digit', second: '2-digit' });
      badge.textContent = `Updated ${timeStr}`;
    }
  }

  function render7DayChart(timeline, metric, todayCost, todayTokens) {
    const chartContainer = document.getElementById('hud-bar-chart');
    const deltaEl = document.getElementById('hud-delta-label');
    const chartLabel = document.getElementById('hud-chart-label');
    if (!chartContainer) return;

    if (chartLabel) {
      chartLabel.textContent = metric === 'Tokens' ? '7-DAY TOKENS' : '7-DAY COST';
    }

    // Extract last 7 days
    const recent = timeline.slice(-7);
    if (recent.length === 0) {
      chartContainer.innerHTML = '<div style="font-size:0.65rem; color:#64748b; margin:auto;">No history</div>';
      return;
    }

    // Day-over-day delta (yesterday vs today)
    if (deltaEl && recent.length >= 2) {
      const yesterday = recent[recent.length - 2];
      const isCost = metric === 'Cost ($)';
      const yVal = isCost ? (yesterday.cost || 0) : (yesterday.tokens || 0);
      const tVal = isCost ? todayCost : todayTokens;

      if (yVal > 0) {
        const diff = ((tVal - yVal) / yVal) * 100;
        const sign = diff >= 0 ? '+' : '';
        deltaEl.textContent = `${sign}${diff.toFixed(0)}% vs yest`;
        deltaEl.style.color = diff > 0 ? '#38bdf8' : '#34d399';
      } else {
        deltaEl.textContent = '--';
      }
    }

    // Calculate maximum for scaling
    const values = recent.map(p => metric === 'Tokens' ? (p.tokens || 0) : (p.cost || 0));
    const maxVal = Math.max(...values, 0.01);

    // Build bars
    chartContainer.innerHTML = '';
    recent.forEach((point, idx) => {
      const isToday = idx === recent.length - 1;
      const val = metric === 'Tokens' ? (point.tokens || 0) : (point.cost || 0);
      const heightPct = Math.max(Math.round((val / maxVal) * 100), 6); // at least 6% height

      const col = document.createElement('div');
      col.className = `bar-column ${isToday ? 'today' : ''}`;
      col.title = `${point.date}: ${metric === 'Tokens' ? formatTokens(val) : formatCost(val)}`;

      const fill = document.createElement('div');
      fill.className = 'bar-fill';
      fill.style.height = `${heightPct}%`;

      const label = document.createElement('span');
      label.className = 'bar-label';
      label.textContent = isToday ? 'Now' : getDayInitial(point.date);

      col.appendChild(fill);
      col.appendChild(label);
      chartContainer.appendChild(col);
    });
  }

  async function tryFetchPort(port) {
    const controller = new AbortController();
    // 12-second timeout gives ccusage enough time to run even during heavy disk reads
    const timeout = setTimeout(() => controller.abort(), 12000);
    try {
      const res = await fetch(`http://127.0.0.1:${port}/api/usage?_t=${Date.now()}`, {
        signal: controller.signal
      });
      clearTimeout(timeout);
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return await res.json();
    } catch (e) {
      clearTimeout(timeout);
      throw e;
    }
  }

  async function fetchSummary() {
    if (isFetching) return;
    isFetching = true;

    const dot = document.getElementById('hud-status-dot');
    if (dot) dot.classList.add('refreshing');

    let summary = null;

    // Try current active port first
    try {
      summary = await tryFetchPort(activePort);
    } catch {
      // Fallback: try remaining ports
      for (const p of PORTS) {
        if (p === activePort) continue;
        try {
          summary = await tryFetchPort(p);
          activePort = p;
          break;
        } catch {}
      }
    }

    if (dot) dot.classList.remove('refreshing');

    if (summary) {
      cachedSummary = summary;
      try {
        localStorage.setItem('aiusage_wallpaper_cache', JSON.stringify(summary));
      } catch {}
      updateDom(summary, true);
    } else {
      // Offline fallback: load from cache
      if (!cachedSummary) {
        try {
          const raw = localStorage.getItem('aiusage_wallpaper_cache');
          if (raw) cachedSummary = JSON.parse(raw);
        } catch {}
      }
      if (cachedSummary) {
        updateDom(cachedSummary, false);
      } else {
        if (dot) dot.className = 'status-dot offline';
      }
    }

    isFetching = false;
  }

  function startPolling() {
    if (refreshTimer) clearInterval(refreshTimer);
    fetchSummary();
    const intervalMs = Math.max(refreshIntervalSec, 15) * 1000;
    refreshTimer = setInterval(fetchSummary, intervalMs);
  }

  // Lively Properties listener (handles menu customization from Lively Wallpaper)
  window.livelyPropertyListener = function (name, val) {
    switch (name) {
      case 'hudVisible':
        document.documentElement.style.setProperty('--hud-visible', val ? 'flex' : 'none');
        break;
      case 'hudOpacity':
        document.documentElement.style.setProperty('--hud-opacity', (val / 100).toFixed(2));
        break;
      case 'hudOffsetTop':
        document.documentElement.style.setProperty('--hud-top', `${val}px`);
        break;
      case 'hudOffsetRight':
        document.documentElement.style.setProperty('--hud-right', `${val}px`);
        break;
      case 'chartMetric':
        // dropdown index or string value
        if (typeof val === 'number') {
          chartMetric = val === 1 ? 'Tokens' : 'Cost ($)';
        } else if (typeof val === 'string') {
          chartMetric = val.includes('Token') ? 'Tokens' : 'Cost ($)';
        }
        if (cachedSummary) {
          render7DayChart(cachedSummary.timeline || [], chartMetric, cachedSummary.today_cost, cachedSummary.today_tokens);
        }
        break;
      case 'refreshInterval':
        refreshIntervalSec = Number(val) || 60;
        startPolling();
        break;
    }
  };

  window.initAiUsageHud = function () {
    // Immediate render from localStorage if available to prevent layout popping
    try {
      const raw = localStorage.getItem('aiusage_wallpaper_cache');
      if (raw) {
        cachedSummary = JSON.parse(raw);
        updateDom(cachedSummary, false);
      }
    } catch {}

    // Allow user to click HUD card to instantly refresh
    const hudEl = document.getElementById('ai-usage-hud');
    if (hudEl) {
      hudEl.addEventListener('click', () => {
        fetchSummary();
      });
    }

    // Refresh automatically whenever the desktop becomes visible or focused
    document.addEventListener('visibilitychange', () => {
      if (document.visibilityState === 'visible') {
        fetchSummary();
      }
    });
    window.addEventListener('focus', () => {
      fetchSummary();
    });

    // Lively Wallpaper native playback unpause event
    window.livelyPlaybackChanged = function (isPlaying) {
      if (isPlaying) {
        fetchSummary();
      }
    };

    startPolling();
  };
})();
