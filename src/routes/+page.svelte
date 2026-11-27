<script lang="ts">
  import { analyticsStore } from '$lib/stores/analytics.svelte';
  import { formatCurrency, formatModelLabel, formatTokens } from '$lib/format';
  import ChartCanvas from '../components/ChartCanvas.svelte';
  import GitHubGrass from '../components/GitHubGrass.svelte';
  import { Coins, Flame, Layers, ShieldCheck, ArrowRight } from 'lucide-svelte';
  import type { ChartConfiguration } from 'chart.js';

  let chartMode = $state<'cost' | 'tokens'>('cost');

  let kpis = $derived(analyticsStore.filteredKpis);
  let timeline = $derived(analyticsStore.dailyTimeline);
  let topModels = $derived(analyticsStore.filteredModels.slice(0, 6));

  let trendChartData = $derived.by((): ChartConfiguration['data'] => {
    const labels = timeline.map((p) => p.date);
    if (chartMode === 'cost') {
      return {
        labels,
        datasets: [
          {
            label: 'Daily Cost ($)',
            data: timeline.map((p) => Number(p.cost.toFixed(4))),
            borderColor: '#22C55E',
            backgroundColor: 'rgba(34, 197, 94, 0.16)',
            fill: true,
            tension: 0.25,
            pointRadius: timeline.length > 45 ? 0 : 3,
            pointHoverRadius: 5,
          },
        ],
      };
    }

    return {
      labels,
      datasets: [
        {
          label: 'Input',
          data: timeline.map((p) => p.input),
          backgroundColor: '#38BDF8',
          stack: 'tokens',
        },
        {
          label: 'Output',
          data: timeline.map((p) => p.output),
          backgroundColor: '#A78BFA',
          stack: 'tokens',
        },
        {
          label: 'Cache Read',
          data: timeline.map((p) => p.cacheRead),
          backgroundColor: '#F59E0B',
          stack: 'tokens',
        },
        {
          label: 'Cache Creation',
          data: timeline.map((p) => p.cacheCreation),
          backgroundColor: '#F43F5E',
          stack: 'tokens',
        },
      ],
    };
  });

  let trendChartOptions = $derived.by((): ChartConfiguration['options'] => ({
    interaction: { mode: 'index', intersect: false },
    plugins: {
      legend: {
        display: chartMode === 'tokens',
        labels: { color: '#94A3B8', boxWidth: 10, font: { family: 'Fira Code', size: 11 } },
      },
      tooltip: {
        backgroundColor: '#0F172A',
        borderColor: '#475569',
        borderWidth: 1,
        titleColor: '#F8FAFC',
        bodyColor: '#CBD5E1',
        callbacks: {
          label: (ctx) => {
            const val = Number(ctx.raw ?? 0);
            return chartMode === 'cost'
              ? ` ${ctx.dataset.label}: ${formatCurrency(val)}`
              : ` ${ctx.dataset.label}: ${formatTokens(val)}`;
          },
        },
      },
    },
    scales: {
      x: {
        stacked: chartMode === 'tokens',
        grid: { color: 'rgba(148, 163, 184, 0.08)' },
        ticks: { color: '#94A3B8', maxTicksLimit: 10, font: { family: 'Fira Code', size: 10 } },
      },
      y: {
        stacked: chartMode === 'tokens',
        grid: { color: 'rgba(148, 163, 184, 0.08)' },
        ticks: {
          color: '#94A3B8',
          font: { family: 'Fira Code', size: 10 },
          callback: (v) =>
            chartMode === 'cost' ? formatCurrency(Number(v)) : formatTokens(Number(v)),
        },
      },
    },
  }));

  let topModelsChartData = $derived.by((): ChartConfiguration['data'] => ({
    labels: topModels.map((m) => formatModelLabel(m.name)),
    datasets: [
      {
        label: 'Cost ($)',
        data: topModels.map((m) => Number(m.cost.toFixed(4))),
        backgroundColor: ['#22C55E', '#38BDF8', '#A78BFA', '#F59E0B', '#F43F5E', '#64748B'],
        borderRadius: 6,
      },
    ],
  }));

  let topModelsChartOptions = $derived.by((): ChartConfiguration['options'] => ({
    indexAxis: 'y',
    layout: {
      padding: { left: 4, right: 8 },
    },
    plugins: {
      legend: { display: false },
      tooltip: {
        backgroundColor: '#0F172A',
        borderColor: '#475569',
        borderWidth: 1,
        callbacks: {
          title: (items) => {
            const idx = items[0]?.dataIndex ?? -1;
            const raw = topModels[idx]?.name;
            return raw ? `${formatModelLabel(raw)} (${raw})` : '';
          },
          label: (ctx) => ` Cost: ${formatCurrency(Number(ctx.raw ?? 0))}`,
        },
      },
    },
    scales: {
      x: {
        grid: { color: 'rgba(148, 163, 184, 0.08)' },
        ticks: {
          color: '#94A3B8',
          font: { family: 'Fira Code', size: 10 },
          callback: (v) => formatCurrency(Number(v)),
        },
      },
      y: {
        grid: { display: false },
        ticks: {
          color: '#E2E8F0',
          autoSkip: false,
          font: { family: 'Fira Sans', size: 11 },
        },
      },
    },
  }));
</script>

<div class="space-y-5">
  <!-- Header -->
  <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
    <div>
      <h1 class="text-xl font-bold tracking-tight text-slate-50">Overview</h1>
      <p class="text-xs text-slate-400">
        Aggregated AI spend, token composition, and activity across {kpis.activeDays} active days
      </p>
    </div>
    <div class="text-xs font-mono text-slate-400">
      {kpis.sessionCount} sessions in current filter
    </div>
  </div>

  {#if analyticsStore.loading}
    <div class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4">
      {#each [1, 2, 3, 4] as _}
        <div class="h-28 rounded-xl bg-[#1B2336] border border-slate-700/40 animate-pulse"></div>
      {/each}
    </div>
  {:else}
    <!-- 4 KPI Summary Cards -->
    <section class="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-4" aria-label="Key metrics">
      <div class="p-4 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-1.5">
        <div class="flex items-center justify-between text-xs font-mono text-slate-400 uppercase">
          <span>Total Cost</span>
          <Coins class="w-4 h-4 text-emerald-400" aria-hidden="true" />
        </div>
        <div class="text-2xl font-bold font-mono text-emerald-400 tabular-nums">
          {formatCurrency(kpis.totalCost)}
        </div>
        <div class="text-xs font-mono text-slate-400">
          Across {kpis.activeDays} active days
        </div>
      </div>

      <div class="p-4 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-1.5">
        <div class="flex items-center justify-between text-xs font-mono text-slate-400 uppercase">
          <span>Avg Daily Burn</span>
          <Flame class="w-4 h-4 text-amber-400" aria-hidden="true" />
        </div>
        <div class="text-2xl font-bold font-mono text-slate-50 tabular-nums">
          {formatCurrency(kpis.avgDailyBurn)}
          <span class="text-xs font-normal text-slate-400">/ day</span>
        </div>
        <div class="text-xs font-mono text-slate-400">
          {kpis.sessionCount} recorded sessions
        </div>
      </div>

      <div class="p-4 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-1.5">
        <div class="flex items-center justify-between text-xs font-mono text-slate-400 uppercase">
          <span>Total Tokens</span>
          <Layers class="w-4 h-4 text-sky-400" aria-hidden="true" />
        </div>
        <div class="text-2xl font-bold font-mono text-slate-50 tabular-nums">
          {formatTokens(kpis.totalTokens)}
        </div>
        <div class="text-xs font-mono text-slate-400">
          In {formatTokens(kpis.inputTokens)} · Out {formatTokens(kpis.outputTokens)}
        </div>
      </div>

      <div class="p-4 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-1.5">
        <div class="flex items-center justify-between text-xs font-mono text-slate-400 uppercase">
          <span>Cache Efficiency</span>
          <ShieldCheck class="w-4 h-4 text-violet-400" aria-hidden="true" />
        </div>
        <div class="text-2xl font-bold font-mono text-violet-300 tabular-nums">
          {kpis.cacheHitPct.toFixed(1)}%
        </div>
        <div class="text-xs font-mono text-emerald-400">
          ~{formatCurrency(kpis.estimatedSavings)} est. saved
        </div>
      </div>
    </section>

    <!-- Charts Row -->
    <div class="grid grid-cols-1 xl:grid-cols-3 gap-4">
      <!-- Primary Trend Chart -->
      <section class="xl:col-span-2 p-4 sm:p-5 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-4">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 class="text-sm font-semibold text-slate-100">Usage & Spend Trajectory</h2>
            <p class="text-xs text-slate-400">Daily trend for the active date range and agent filter</p>
          </div>

          <div
            class="inline-flex bg-[#0F172A] border border-slate-700/50 rounded-lg p-0.5 text-xs font-mono"
            role="group"
            aria-label="Chart metric mode"
          >
            <button
              type="button"
              onclick={() => (chartMode = 'cost')}
              class="px-2.5 py-1 rounded-md transition-colors cursor-pointer {chartMode === 'cost'
                ? 'bg-emerald-500/20 text-emerald-400 font-semibold'
                : 'text-slate-400 hover:text-slate-100'}"
            >
              Cost ($)
            </button>
            <button
              type="button"
              onclick={() => (chartMode = 'tokens')}
              class="px-2.5 py-1 rounded-md transition-colors cursor-pointer {chartMode === 'tokens'
                ? 'bg-sky-500/20 text-sky-400 font-semibold'
                : 'text-slate-400 hover:text-slate-100'}"
            >
              Tokens (Stacked)
            </button>
          </div>
        </div>

        {#if timeline.length === 0}
          <div class="h-[280px] flex items-center justify-center text-xs font-mono text-slate-400">
            No usage records match the selected filters.
          </div>
        {:else}
          <ChartCanvas
            type={chartMode === 'cost' ? 'line' : 'bar'}
            data={trendChartData}
            options={trendChartOptions}
            height={280}
            ariaLabel="Daily usage and spend trajectory chart"
          />
        {/if}
      </section>

      <!-- Top Models Ranking -->
      <section class="p-4 sm:p-5 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-4">
        <div class="flex items-center justify-between">
          <div>
            <h2 class="text-sm font-semibold text-slate-100">Top Models by Spend</h2>
            <p class="text-xs text-slate-400">Highest cost contributors</p>
          </div>
          <a
            href="/models"
            class="inline-flex items-center gap-1 text-xs font-mono text-emerald-400 hover:text-emerald-300"
          >
            <span>All</span>
            <ArrowRight class="w-3.5 h-3.5" aria-hidden="true" />
          </a>
        </div>

        {#if topModels.length === 0}
          <div class="h-[280px] flex items-center justify-center text-xs font-mono text-slate-400">
            No model breakdown data available.
          </div>
        {:else}
          <ChartCanvas
            type="bar"
            data={topModelsChartData}
            options={topModelsChartOptions}
            height={280}
            ariaLabel="Top models by spend chart"
          />
        {/if}
      </section>
    </div>

    <!-- Activity Heatmap -->
    <section class="p-4 sm:p-5 rounded-xl bg-[#1B2336] border border-slate-700/40">
      <GitHubGrass grass={analyticsStore.report.grass} />
    </section>
  {/if}
</div>
