<script lang="ts">
  import { analyticsStore } from '$lib/stores/analytics.svelte';
  import {
    downloadFile,
    escapeCsvCell,
    formatCurrency,
    formatModelLabel,
    formatRelativeTime,
    formatTokens,
  } from '$lib/format';
  import type { SessionAnalyticsItem } from '$lib/types';
  import SessionDetailDrawer from '../../components/SessionDetailDrawer.svelte';
  import { ArrowDown, ArrowUp, Download, Search } from 'lucide-svelte';

  type SortField = 'last_activity' | 'total_tokens' | 'total_cost' | 'cache_read_tokens';

  let searchQuery = $state('');
  let selectedModel = $state('all');
  let sortField = $state<SortField>('last_activity');
  let sortDir = $state<'asc' | 'desc'>('desc');
  let activeSession = $state<SessionAnalyticsItem | null>(null);

  let visibleSessions = $derived.by((): SessionAnalyticsItem[] => {
    const q = searchQuery.trim().toLowerCase();
    const filtered = analyticsStore.filteredSessions.filter((s) => {
      if (selectedModel !== 'all' && !s.models_used.includes(selectedModel)) return false;
      if (q) {
        const matchId = s.id.toLowerCase().includes(q);
        const matchAgent = s.agent.toLowerCase().includes(q);
        const matchModels = s.models_used.some((m) => m.toLowerCase().includes(q));
        if (!matchId && !matchAgent && !matchModels) return false;
      }
      return true;
    });

    return [...filtered].sort((a, b) => {
      let cmp = 0;
      if (sortField === 'last_activity') {
        cmp = a.last_activity.localeCompare(b.last_activity);
      } else {
        cmp = a[sortField] - b[sortField];
      }
      return sortDir === 'asc' ? cmp : -cmp;
    });
  });

  function toggleSort(field: SortField) {
    if (sortField === field) {
      sortDir = sortDir === 'desc' ? 'asc' : 'desc';
    } else {
      sortField = field;
      sortDir = 'desc';
    }
  }

  function exportCsv() {
    const headers = [
      'id',
      'agent',
      'last_activity',
      'input_tokens',
      'output_tokens',
      'cache_read_tokens',
      'cache_creation_tokens',
      'total_tokens',
      'total_cost',
      'models_used',
    ];
    const rows = visibleSessions.map((s) =>
      [
        s.id,
        s.agent,
        s.last_activity,
        s.input_tokens,
        s.output_tokens,
        s.cache_read_tokens,
        s.cache_creation_tokens,
        s.total_tokens,
        s.total_cost.toFixed(6),
        s.models_used.join('; '),
      ]
        .map(escapeCsvCell)
        .join(',')
    );
    const csv = [headers.join(','), ...rows].join('\n');
    downloadFile('aiusage-sessions.csv', csv, 'text/csv;charset=utf-8');
  }

  function exportJson() {
    downloadFile(
      'aiusage-sessions.json',
      JSON.stringify(visibleSessions, null, 2),
      'application/json;charset=utf-8'
    );
  }
</script>

<div class="space-y-5">
  <!-- Header & Export -->
  <div class="flex flex-wrap items-center justify-between gap-3">
    <div>
      <h1 class="text-xl font-bold tracking-tight text-slate-50">Sessions</h1>
      <p class="text-xs text-slate-400">
        Search, filter, and inspect per-session model breakdowns ({visibleSessions.length} shown)
      </p>
    </div>

    <div class="flex items-center gap-2 text-xs font-mono">
      <button
        type="button"
        onclick={exportCsv}
        disabled={visibleSessions.length === 0}
        class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-[#1B2336] hover:bg-[#272F42] border border-slate-700/60 text-slate-200 cursor-pointer disabled:opacity-50"
      >
        <Download class="w-3.5 h-3.5 text-emerald-400" aria-hidden="true" />
        <span>Export CSV</span>
      </button>
      <button
        type="button"
        onclick={exportJson}
        disabled={visibleSessions.length === 0}
        class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-[#1B2336] hover:bg-[#272F42] border border-slate-700/60 text-slate-200 cursor-pointer disabled:opacity-50"
      >
        <Download class="w-3.5 h-3.5 text-sky-400" aria-hidden="true" />
        <span>Export JSON</span>
      </button>
    </div>
  </div>

  <!-- Search & Model Filter Bar -->
  <div class="flex flex-wrap items-center gap-3">
    <div class="relative flex-1 min-w-[220px]">
      <Search
        class="w-4 h-4 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none"
        aria-hidden="true"
      />
      <input
        type="search"
        bind:value={searchQuery}
        placeholder="Search by session ID, agent, or model..."
        aria-label="Search sessions"
        class="w-full pl-9 pr-3 py-2 rounded-lg bg-[#1B2336] border border-slate-700/60 text-xs font-mono text-slate-100 placeholder:text-slate-500"
      />
    </div>

    <select
      bind:value={selectedModel}
      aria-label="Filter sessions by model"
      class="bg-[#1B2336] border border-slate-700/60 rounded-lg px-3 py-2 text-xs font-mono text-slate-200 cursor-pointer"
    >
      <option value="all">All Models ({analyticsStore.report.models.length})</option>
      {#each analyticsStore.report.models as m}
        <option value={m}>{formatModelLabel(m)} ({m})</option>
      {/each}
    </select>
  </div>

  <!-- Sessions Table -->
  <section class="p-4 sm:p-5 rounded-xl bg-[#1B2336] border border-slate-700/40">
    {#if visibleSessions.length === 0}
      <div class="py-12 text-center text-xs font-mono text-slate-400">
        No sessions match your current search or filter criteria.
      </div>
    {:else}
      <div class="overflow-x-auto">
        <table class="w-full text-left text-xs font-mono">
          <thead>
            <tr class="text-slate-400 border-b border-slate-700/50">
              <th class="py-2.5 pr-4 font-medium">Agent</th>
              <th class="py-2.5 px-3 font-medium">Session ID</th>
              <th class="py-2.5 px-3 font-medium">Models</th>
              <th class="py-2.5 px-3 text-right">
                <button
                  type="button"
                  onclick={() => toggleSort('last_activity')}
                  class="inline-flex items-center gap-1 hover:text-white cursor-pointer"
                >
                  <span>Last Activity</span>
                  {#if sortField === 'last_activity'}
                    {#if sortDir === 'asc'}<ArrowUp class="w-3 h-3" />{:else}<ArrowDown class="w-3 h-3" />{/if}
                  {/if}
                </button>
              </th>
              <th class="py-2.5 px-3 text-right">
                <button
                  type="button"
                  onclick={() => toggleSort('cache_read_tokens')}
                  class="inline-flex items-center gap-1 hover:text-white cursor-pointer"
                >
                  <span>Cache Read</span>
                  {#if sortField === 'cache_read_tokens'}
                    {#if sortDir === 'asc'}<ArrowUp class="w-3 h-3" />{:else}<ArrowDown class="w-3 h-3" />{/if}
                  {/if}
                </button>
              </th>
              <th class="py-2.5 px-3 text-right">
                <button
                  type="button"
                  onclick={() => toggleSort('total_tokens')}
                  class="inline-flex items-center gap-1 hover:text-white cursor-pointer"
                >
                  <span>Tokens</span>
                  {#if sortField === 'total_tokens'}
                    {#if sortDir === 'asc'}<ArrowUp class="w-3 h-3" />{:else}<ArrowDown class="w-3 h-3" />{/if}
                  {/if}
                </button>
              </th>
              <th class="py-2.5 pl-3 text-right">
                <button
                  type="button"
                  onclick={() => toggleSort('total_cost')}
                  class="inline-flex items-center gap-1 hover:text-white cursor-pointer"
                >
                  <span>Cost</span>
                  {#if sortField === 'total_cost'}
                    {#if sortDir === 'asc'}<ArrowUp class="w-3 h-3" />{:else}<ArrowDown class="w-3 h-3" />{/if}
                  {/if}
                </button>
              </th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-800/70">
            {#each visibleSessions as s}
              <tr
                onclick={() => (activeSession = s)}
                class="hover:bg-slate-800/50 transition-colors cursor-pointer"
              >
                <td class="py-2.5 pr-4">
                  <span class="px-2 py-0.5 rounded bg-sky-500/15 border border-sky-500/30 text-sky-300 text-[11px] uppercase font-semibold">
                    {s.agent}
                  </span>
                </td>
                <td class="py-2.5 px-3 text-slate-100 max-w-[220px] truncate" title={s.id}>
                  {s.id}
                </td>
                <td class="py-2.5 px-3 text-slate-300 max-w-[240px] truncate" title={s.models_used.join(', ')}>
                  {s.models_used.map(formatModelLabel).join(', ') || '—'}
                </td>
                <td class="py-2.5 px-3 text-right text-slate-400">
                  {formatRelativeTime(s.last_activity)}
                </td>
                <td class="py-2.5 px-3 text-right text-amber-300">
                  {formatTokens(s.cache_read_tokens)}
                </td>
                <td class="py-2.5 px-3 text-right text-slate-200">
                  {formatTokens(s.total_tokens)}
                </td>
                <td class="py-2.5 pl-3 text-right font-bold text-emerald-400">
                  {formatCurrency(s.total_cost)}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>
</div>

<SessionDetailDrawer session={activeSession} onclose={() => (activeSession = null)} />
