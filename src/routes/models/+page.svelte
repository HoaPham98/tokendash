<script lang="ts">
  import { analyticsStore, type AggregatedModelRow } from '$lib/stores/analytics.svelte';
  import { formatCurrency, formatModelLabel, formatTokens } from '$lib/format';
  import ChartCanvas from '../../components/ChartCanvas.svelte';
  import { ArrowDown, ArrowUp, ShieldCheck } from 'lucide-svelte';
  import type { ChartConfiguration } from 'chart.js';

  type SortField = 'cost' | 'tokens' | 'costSharePct' | 'effectiveCostPer1M' | 'name';

  let sortField = $state<SortField>('cost');
  let sortDir = $state<'asc' | 'desc'>('desc');

  let kpis = $derived(analyticsStore.filteredKpis);

  let sortedModels = $derived.by((): AggregatedModelRow[] => {
    const list = [...analyticsStore.filteredModels];
    list.sort((a, b) => {
      let cmp = 0;
      if (sortField === 'name') {
        cmp = a.name.localeCompare(b.name);
      } else {
        cmp = a[sortField] - b[sortField];
      }
      return sortDir === 'asc' ? cmp : -cmp;
    });
    return list;
  });

  function toggleSort(field: SortField) {
    if (sortField === field) {
      sortDir = sortDir === 'desc' ? 'asc' : 'desc';
    } else {
      sortField = field;
      sortDir = field === 'name' ? 'asc' : 'desc';
    }
  }

  let rankingChartData = $derived.by((): ChartConfiguration['data'] => {
    const top = analyticsStore.filteredModels.slice(0, 8);
    return {
      labels: top.map((m) => formatModelLabel(m.name)),
      datasets: [
        {
          label: 'Total Cost ($)',
          data: top.map((m) => Number(m.cost.toFixed(4))),
          backgroundColor: '#22C55E',
          borderRadius: 6,
        },
      ],
    };
  });

  let rankingChartOptions = $derived.by((): ChartConfiguration['options'] => ({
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
            const raw = analyticsStore.filteredModels[idx]?.name;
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
  <div>
    <h1 class="text-xl font-bold tracking-tight text-slate-50">Models & Cost</h1>
    <p class="text-xs text-slate-400">
      Unit economics, provider distribution, and Prompt Caching efficiency
    </p>
  </div>

  <!-- Prompt Caching ROI Panel -->
  <section class="p-5 rounded-xl bg-gradient-to-r from-[#1B2336] to-[#1E293B] border border-violet-500/30 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
    <div class="space-y-1">
      <div class="flex items-center gap-2 text-xs font-mono uppercase text-violet-300 font-semibold">
        <ShieldCheck class="w-4 h-4" aria-hidden="true" />
        <span>Prompt Caching ROI</span>
      </div>
      <div class="text-3xl font-bold font-mono text-slate-50">
        ~{formatCurrency(kpis.estimatedSavings)}
        <span class="text-xs font-normal text-emerald-400 ml-1">estimated savings</span>
      </div>
      <p class="text-xs font-mono text-slate-400">
        {formatTokens(kpis.cacheReadTokens)} cache-read tokens out of {formatTokens(kpis.totalTokens)} total tokens
      </p>
    </div>

    <div class="px-5 py-3 rounded-xl bg-[#0F172A] border border-slate-700/50 text-center">
      <div class="text-[11px] font-mono uppercase text-slate-400">Cache Hit Rate</div>
      <div class="text-2xl font-bold font-mono text-violet-300 mt-0.5">
        {kpis.cacheHitPct.toFixed(1)}%
      </div>
    </div>
  </section>

  <!-- Ranking Chart -->
  <section class="p-4 sm:p-5 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-3">
    <h2 class="text-sm font-semibold text-slate-100">Model Cost Ranking</h2>
    {#if analyticsStore.filteredModels.length === 0}
      <div class="h-[240px] flex items-center justify-center text-xs font-mono text-slate-400">
        No model usage data in current filter.
      </div>
    {:else}
      <ChartCanvas
        type="bar"
        data={rankingChartData}
        options={rankingChartOptions}
        height={240}
        ariaLabel="Model cost ranking chart"
      />
    {/if}
  </section>

  <!-- Sortable Comparison Table -->
  <section class="p-4 sm:p-5 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-3">
    <div class="flex items-center justify-between">
      <h2 class="text-sm font-semibold text-slate-100">Model Comparison ({sortedModels.length})</h2>
      <span class="text-xs font-mono text-slate-400">Click column headers to sort</span>
    </div>

    <div class="overflow-x-auto">
      <table class="w-full text-left text-xs font-mono">
        <thead>
          <tr class="text-slate-400 border-b border-slate-700/50">
            <th class="py-2.5 pr-4">
              <button
                type="button"
                onclick={() => toggleSort('name')}
                class="inline-flex items-center gap-1 hover:text-white cursor-pointer"
              >
                <span>Model</span>
                {#if sortField === 'name'}
                  {#if sortDir === 'asc'}<ArrowUp class="w-3 h-3" />{:else}<ArrowDown class="w-3 h-3" />{/if}
                {/if}
              </button>
            </th>
            <th class="py-2.5 px-3">Provider</th>
            <th class="py-2.5 px-3 text-right">Input</th>
            <th class="py-2.5 px-3 text-right">Output</th>
            <th class="py-2.5 px-3 text-right">Cache Read</th>
            <th class="py-2.5 px-3 text-right">
              <button
                type="button"
                onclick={() => toggleSort('tokens')}
                class="inline-flex items-center gap-1 hover:text-white cursor-pointer"
              >
                <span>Total Tokens</span>
                {#if sortField === 'tokens'}
                  {#if sortDir === 'asc'}<ArrowUp class="w-3 h-3" />{:else}<ArrowDown class="w-3 h-3" />{/if}
                {/if}
              </button>
            </th>
            <th class="py-2.5 px-3 text-right">
              <button
                type="button"
                onclick={() => toggleSort('effectiveCostPer1M')}
                class="inline-flex items-center gap-1 hover:text-white cursor-pointer"
              >
                <span>$/1M Tokens</span>
                {#if sortField === 'effectiveCostPer1M'}
                  {#if sortDir === 'asc'}<ArrowUp class="w-3 h-3" />{:else}<ArrowDown class="w-3 h-3" />{/if}
                {/if}
              </button>
            </th>
            <th class="py-2.5 px-3 text-right">
              <button
                type="button"
                onclick={() => toggleSort('costSharePct')}
                class="inline-flex items-center gap-1 hover:text-white cursor-pointer"
              >
                <span>Share</span>
                {#if sortField === 'costSharePct'}
                  {#if sortDir === 'asc'}<ArrowUp class="w-3 h-3" />{:else}<ArrowDown class="w-3 h-3" />{/if}
                {/if}
              </button>
            </th>
            <th class="py-2.5 pl-3 text-right">
              <button
                type="button"
                onclick={() => toggleSort('cost')}
                class="inline-flex items-center gap-1 hover:text-white cursor-pointer"
              >
                <span>Total Cost</span>
                {#if sortField === 'cost'}
                  {#if sortDir === 'asc'}<ArrowUp class="w-3 h-3" />{:else}<ArrowDown class="w-3 h-3" />{/if}
                {/if}
              </button>
            </th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-800/70">
          {#each sortedModels as m}
            <tr class="hover:bg-slate-800/40 transition-colors">
              <td class="py-2.5 pr-4" title={m.name}>
                <div class="font-sans font-semibold text-slate-100">{formatModelLabel(m.name)}</div>
                <div class="text-[11px] text-slate-400">{m.name}</div>
              </td>
              <td class="py-2.5 px-3">
                <span class="px-2 py-0.5 rounded bg-slate-800 border border-slate-700 text-slate-300 text-[11px]">
                  {m.provider}
                </span>
              </td>
              <td class="py-2.5 px-3 text-right text-sky-300">{formatTokens(m.inputTokens)}</td>
              <td class="py-2.5 px-3 text-right text-violet-300">{formatTokens(m.outputTokens)}</td>
              <td class="py-2.5 px-3 text-right text-amber-300">{formatTokens(m.cacheReadTokens)}</td>
              <td class="py-2.5 px-3 text-right text-slate-200">{formatTokens(m.tokens)}</td>
              <td class="py-2.5 px-3 text-right text-violet-300">
                ${m.effectiveCostPer1M.toFixed(3)}
              </td>
              <td class="py-2.5 px-3 text-right text-slate-300">{m.costSharePct.toFixed(1)}%</td>
              <td class="py-2.5 pl-3 text-right font-bold text-emerald-400">
                {formatCurrency(m.cost)}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>
</div>
