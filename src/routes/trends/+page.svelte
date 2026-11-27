<script lang="ts">
  import { analyticsStore } from '$lib/stores/analytics.svelte';
  import { formatCurrency, formatModelLabel, formatTokens } from '$lib/format';
  import ChartCanvas from '../../components/ChartCanvas.svelte';
  import type { ChartConfiguration } from 'chart.js';

  let granularity = $state<'daily' | 'monthly'>('daily');
  let breakdownBy = $state<'agent' | 'model'>('agent');

  const SERIES_PALETTE = [
    '#22C55E',
    '#38BDF8',
    '#A78BFA',
    '#F59E0B',
    '#F43F5E',
    '#14B8A6',
    '#E879F9',
    '#64748B',
  ];

  // Build stacked series data grouped by period (date or YYYY-MM) and dimension (agent or top models)
  let stackedData = $derived.by(() => {
    const records =
      granularity === 'daily' ? analyticsStore.filteredDaily : analyticsStore.filteredMonthly;
    const periodKey = (r: (typeof records)[number]) => ('date' in r ? r.date : r.period);

    const periodSet = new Set<string>();
    const seriesTotals = new Map<string, number>();

    for (const r of records) {
      periodSet.add(periodKey(r));
      if (breakdownBy === 'agent') {
        seriesTotals.set(r.agent, (seriesTotals.get(r.agent) ?? 0) + r.total_cost);
      } else {
        for (const mb of r.model_breakdowns) {
          seriesTotals.set(mb.modelName, (seriesTotals.get(mb.modelName) ?? 0) + mb.cost);
        }
      }
    }

    const periods = Array.from(periodSet).sort();
    const topSeries = Array.from(seriesTotals.entries())
      .sort((a, b) => b[1] - a[1])
      .slice(0, 6)
      .map(([name]) => name);

    const matrix = new Map<string, Map<string, number>>();
    for (const p of periods) {
      matrix.set(p, new Map());
    }

    for (const r of records) {
      const p = periodKey(r);
      const bucket = matrix.get(p)!;
      if (breakdownBy === 'agent') {
        const key = topSeries.includes(r.agent) ? r.agent : 'Other';
        bucket.set(key, (bucket.get(key) ?? 0) + r.total_cost);
      } else {
        for (const mb of r.model_breakdowns) {
          const key = topSeries.includes(mb.modelName) ? mb.modelName : 'Other';
          bucket.set(key, (bucket.get(key) ?? 0) + mb.cost);
        }
      }
    }

    const seriesNames = [...topSeries];
    const hasOther = Array.from(matrix.values()).some((m) => (m.get('Other') ?? 0) > 0);
    if (hasOther) seriesNames.push('Other');

    return {
      periods,
      datasets: seriesNames.map((name, idx) => ({
        label: breakdownBy === 'model' && name !== 'Other' ? formatModelLabel(name) : name,
        data: periods.map((p) => Number((matrix.get(p)?.get(name) ?? 0).toFixed(4))),
        backgroundColor: SERIES_PALETTE[idx % SERIES_PALETTE.length],
        stack: 'cost',
      })),
    };
  });

  // Aggregated rows for comparison table & period-over-period delta
  let periodRows = $derived.by(() => {
    const records =
      granularity === 'daily' ? analyticsStore.filteredDaily : analyticsStore.filteredMonthly;
    const map = new Map<
      string,
      {
        period: string;
        cost: number;
        tokens: number;
        input: number;
        output: number;
        cacheRead: number;
      }
    >();

    for (const r of records) {
      const p = 'date' in r ? r.date : r.period;
      const cur = map.get(p) ?? {
        period: p,
        cost: 0,
        tokens: 0,
        input: 0,
        output: 0,
        cacheRead: 0,
      };
      cur.cost += r.total_cost;
      cur.tokens += r.total_tokens;
      cur.input += r.input_tokens;
      cur.output += r.output_tokens;
      cur.cacheRead += r.cache_read_tokens;
      map.set(p, cur);
    }

    return Array.from(map.values()).sort((a, b) => a.period.localeCompare(b.period));
  });

  let periodDelta = $derived.by(() => {
    if (periodRows.length < 2) {
      return {
        latest: periodRows[periodRows.length - 1] ?? null,
        previous: null,
        costDiff: 0,
        costPct: 0,
        tokensDiff: 0,
      };
    }
    const latest = periodRows[periodRows.length - 1];
    const previous = periodRows[periodRows.length - 2];
    const costDiff = latest.cost - previous.cost;
    const costPct = previous.cost > 0 ? (costDiff / previous.cost) * 100 : 0;
    const tokensDiff = latest.tokens - previous.tokens;
    return { latest, previous, costDiff, costPct, tokensDiff };
  });

  let chartConfigData = $derived<ChartConfiguration['data']>({
    labels: stackedData.periods,
    datasets: stackedData.datasets,
  });

  const chartOptions: ChartConfiguration['options'] = {
    interaction: { mode: 'index', intersect: false },
    plugins: {
      legend: {
        labels: { color: '#94A3B8', boxWidth: 10, font: { family: 'Fira Code', size: 11 } },
      },
      tooltip: {
        backgroundColor: '#0F172A',
        borderColor: '#475569',
        borderWidth: 1,
        callbacks: {
          label: (ctx) => ` ${ctx.dataset.label}: ${formatCurrency(Number(ctx.raw ?? 0))}`,
        },
      },
    },
    scales: {
      x: {
        stacked: true,
        grid: { color: 'rgba(148, 163, 184, 0.08)' },
        ticks: { color: '#94A3B8', font: { family: 'Fira Code', size: 10 } },
      },
      y: {
        stacked: true,
        grid: { color: 'rgba(148, 163, 184, 0.08)' },
        ticks: {
          color: '#94A3B8',
          font: { family: 'Fira Code', size: 10 },
          callback: (v) => formatCurrency(Number(v)),
        },
      },
    },
  };
</script>

<div class="space-y-5">
  <!-- Header & Controls -->
  <div class="flex flex-wrap items-center justify-between gap-3">
    <div>
      <h1 class="text-xl font-bold tracking-tight text-slate-50">Trends</h1>
      <p class="text-xs text-slate-400">
        Compare daily vs monthly spend and inspect breakdown across agents or models
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <div class="inline-flex bg-[#1B2336] border border-slate-700/50 rounded-lg p-0.5 text-xs font-mono">
        <button
          type="button"
          onclick={() => (granularity = 'daily')}
          class="px-2.5 py-1 rounded-md cursor-pointer {granularity === 'daily'
            ? 'bg-emerald-500/20 text-emerald-400 font-semibold'
            : 'text-slate-400 hover:text-slate-100'}"
        >
          Daily
        </button>
        <button
          type="button"
          onclick={() => (granularity = 'monthly')}
          class="px-2.5 py-1 rounded-md cursor-pointer {granularity === 'monthly'
            ? 'bg-emerald-500/20 text-emerald-400 font-semibold'
            : 'text-slate-400 hover:text-slate-100'}"
        >
          Monthly
        </button>
      </div>

      <div class="inline-flex bg-[#1B2336] border border-slate-700/50 rounded-lg p-0.5 text-xs font-mono">
        <button
          type="button"
          onclick={() => (breakdownBy = 'agent')}
          class="px-2.5 py-1 rounded-md cursor-pointer {breakdownBy === 'agent'
            ? 'bg-sky-500/20 text-sky-400 font-semibold'
            : 'text-slate-400 hover:text-slate-100'}"
        >
          By Agent
        </button>
        <button
          type="button"
          onclick={() => (breakdownBy = 'model')}
          class="px-2.5 py-1 rounded-md cursor-pointer {breakdownBy === 'model'
            ? 'bg-sky-500/20 text-sky-400 font-semibold'
            : 'text-slate-400 hover:text-slate-100'}"
        >
          By Model
        </button>
      </div>
    </div>
  </div>

  <!-- Period-over-Period Delta Cards -->
  <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
    <div class="p-4 rounded-xl bg-[#1B2336] border border-slate-700/40">
      <div class="text-[11px] font-mono uppercase text-slate-400">Latest Period</div>
      <div class="text-xl font-bold font-mono text-slate-100 mt-1">
        {periodDelta.latest ? periodDelta.latest.period : '—'}
      </div>
      <div class="text-xs font-mono text-emerald-400 mt-1">
        {periodDelta.latest ? formatCurrency(periodDelta.latest.cost) : '$0.00'}
      </div>
    </div>

    <div class="p-4 rounded-xl bg-[#1B2336] border border-slate-700/40">
      <div class="text-[11px] font-mono uppercase text-slate-400">Previous Period</div>
      <div class="text-xl font-bold font-mono text-slate-100 mt-1">
        {periodDelta.previous ? periodDelta.previous.period : '—'}
      </div>
      <div class="text-xs font-mono text-slate-400 mt-1">
        {periodDelta.previous ? formatCurrency(periodDelta.previous.cost) : '$0.00'}
      </div>
    </div>

    <div class="p-4 rounded-xl bg-[#1B2336] border border-slate-700/40">
      <div class="text-[11px] font-mono uppercase text-slate-400">Period-over-Period Delta</div>
      <div
        class="text-xl font-bold font-mono mt-1 {periodDelta.costDiff > 0
          ? 'text-amber-400'
          : 'text-emerald-400'}"
      >
        {periodDelta.costDiff >= 0 ? '+' : ''}{formatCurrency(periodDelta.costDiff)}
        <span class="text-xs font-normal">({periodDelta.costPct.toFixed(1)}%)</span>
      </div>
      <div class="text-xs font-mono text-slate-400 mt-1">
        {periodDelta.tokensDiff >= 0 ? '+' : ''}{formatTokens(periodDelta.tokensDiff)} tokens
      </div>
    </div>
  </div>

  <!-- Stacked Breakdown Chart -->
  <section class="p-4 sm:p-5 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-3">
    <h2 class="text-sm font-semibold text-slate-100">
      {granularity === 'daily' ? 'Daily' : 'Monthly'} Spend Breakdown ({breakdownBy === 'agent'
        ? 'by Agent'
        : 'by Top Models'})
    </h2>
    {#if stackedData.periods.length === 0}
      <div class="h-[320px] flex items-center justify-center text-xs font-mono text-slate-400">
        No records available for the selected filters.
      </div>
    {:else}
      <ChartCanvas
        type="bar"
        data={chartConfigData}
        options={chartOptions}
        height={320}
        ariaLabel="Stacked spend breakdown chart"
      />
    {/if}
  </section>

  <!-- Period Summary Table -->
  <section class="p-4 sm:p-5 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-3">
    <h2 class="text-sm font-semibold text-slate-100">Period Breakdown Table</h2>
    <div class="overflow-x-auto">
      <table class="w-full text-left text-xs font-mono">
        <thead>
          <tr class="text-slate-400 border-b border-slate-700/50">
            <th class="py-2 pr-4 font-medium">Period</th>
            <th class="py-2 px-3 font-medium text-right">Input</th>
            <th class="py-2 px-3 font-medium text-right">Output</th>
            <th class="py-2 px-3 font-medium text-right">Cache Read</th>
            <th class="py-2 px-3 font-medium text-right">Total Tokens</th>
            <th class="py-2 pl-3 font-medium text-right">Cost</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-800/70">
          {#each [...periodRows].reverse() as row}
            <tr class="hover:bg-slate-800/40 transition-colors">
              <td class="py-2.5 pr-4 text-slate-100 font-semibold">{row.period}</td>
              <td class="py-2.5 px-3 text-right text-sky-300">{formatTokens(row.input)}</td>
              <td class="py-2.5 px-3 text-right text-violet-300">{formatTokens(row.output)}</td>
              <td class="py-2.5 px-3 text-right text-amber-300">{formatTokens(row.cacheRead)}</td>
              <td class="py-2.5 px-3 text-right text-slate-200">{formatTokens(row.tokens)}</td>
              <td class="py-2.5 pl-3 text-right text-emerald-400 font-bold">
                {formatCurrency(row.cost)}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>
</div>
