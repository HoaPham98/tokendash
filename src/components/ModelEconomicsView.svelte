<script lang="ts">
  import type { DashboardSummary } from '$lib/types';
  import { Zap, Coins, ArrowUpRight, ShieldCheck, Sparkles } from 'lucide-svelte';

  let { summary }: { summary: DashboardSummary } = $props();

  function formatLarge(n: number): string {
    if (n >= 1e9) return (n / 1e9).toFixed(2) + 'B';
    if (n >= 1e6) return (n / 1e6).toFixed(1) + 'M';
    if (n >= 1e3) return (n / 1e3).toFixed(1) + 'K';
    return n.toLocaleString();
  }

  // Calculate estimated savings from prompt caching (avg $1.20 saved per 1M cache-read tokens across mixed models)
  let estimatedSavings = $derived(
    ((summary.cache_read_tokens || 0) / 1_000_000) * 1.2
  );

  let sortedModels = $derived(
    [...summary.models].sort((a, b) => b.cost - a.cost)
  );

  let maxModelCost = $derived(
    Math.max(...summary.models.map((m) => m.cost), 0.01)
  );
</script>

<div class="flex flex-col bg-black text-slate-100 select-none space-y-4">
  <!-- Top Navigation & Status Bar -->
  <div class="flex justify-between items-center text-xs tracking-wider pb-3 border-b border-zinc-900/80">
    <div class="flex items-center gap-2">
      <span class="inline-flex items-center gap-1.5 px-2 py-0.5 rounded-full bg-purple-500/15 border border-purple-500/30 text-purple-400 font-mono text-[11px] font-semibold">
        <Sparkles class="w-3 h-3 text-purple-400" />
        ECONOMICS
      </span>
      <span class="px-2 py-0.5 rounded-md bg-zinc-900/80 border border-zinc-800 text-zinc-400 font-mono text-[10px]">
        {summary.models.length} MODELS GHI NHẬN
      </span>
    </div>

    <div class="text-[11px] font-mono text-zinc-400">
      <span class="text-emerald-400 font-bold">{summary.cache_hit_pct.toFixed(1)}%</span> Cache Hit Rate
    </div>
  </div>

  <!-- Prompt Caching Efficiency Hero Card -->
  <div class="p-4 rounded-2xl bg-gradient-to-br from-zinc-950 via-zinc-950 to-purple-950/20 border border-purple-500/20 relative overflow-hidden">
    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
      <div>
        <div class="flex items-center gap-2 text-[11px] font-mono text-purple-400 font-semibold uppercase tracking-wider mb-1">
          <ShieldCheck class="w-4 h-4 text-purple-400" />
          <span>PROMPT CACHING SAVINGS</span>
        </div>
        <div class="text-3xl sm:text-4xl font-extrabold font-mono text-white tabular-nums tracking-tight">
          ~${estimatedSavings.toFixed(2)}
          <span class="text-xs font-normal text-emerald-400 font-sans ml-1.5">TIẾT KIỆM ĐƯỢC</span>
        </div>
        <p class="text-[11px] text-zinc-400 mt-1 font-mono">
          Nhờ <strong class="text-zinc-200">{formatLarge(summary.cache_read_tokens)}</strong> tokens được tái sử dụng từ Cache
        </p>
      </div>

      <!-- Quick Ratio Pill -->
      <div class="bg-zinc-900/90 border border-zinc-800 rounded-xl p-3 flex sm:flex-col items-center justify-between gap-2 text-center min-w-[130px]">
        <div class="text-[10px] font-mono text-zinc-500 uppercase">CACHE EFFICIENCY</div>
        <div class="text-xl font-bold font-mono text-purple-400 tabular-nums">
          {summary.cache_hit_pct.toFixed(1)}%
        </div>
        <div class="text-[9px] text-zinc-400 font-mono">
          {formatLarge(summary.cache_read_tokens)} / {formatLarge(summary.total_tokens)}
        </div>
      </div>
    </div>
  </div>

  <!-- Models Breakdown Table -->
  <div class="space-y-2">
    <div class="text-[11px] font-mono uppercase tracking-wider text-zinc-500 flex justify-between items-center">
      <span>PHÂN BỔ CHI PHÍ & TỶ TRỌNG THEO MODEL</span>
      <span class="text-[10px] text-zinc-600">Cuộn để xem {sortedModels.length} models</span>
    </div>

    {#if sortedModels.length === 0}
      <div class="p-6 rounded-2xl bg-zinc-950 border border-zinc-900 text-center text-xs text-zinc-500 font-mono">
        Chưa có dữ liệu phân bổ theo model.
      </div>
    {:else}
      <div class="max-h-64 sm:max-h-72 overflow-y-auto space-y-2 pr-1 font-mono text-xs">
        {#each sortedModels as m}
          {@const costShare = summary.total_cost > 0 ? (m.cost / summary.total_cost) * 100 : 0}
          {@const unitCost1M = m.tokens > 0 ? (m.cost / m.tokens) * 1_000_000 : 0}
          <div class="p-3 rounded-xl bg-zinc-950/90 border border-zinc-900 hover:border-zinc-800 transition-colors space-y-2">
            <div class="flex items-center justify-between gap-2">
              <div class="flex items-center gap-2 min-w-0">
                <span class="px-1.5 py-0.5 rounded text-[10px] font-bold uppercase shrink-0 {m.provider === 'Anthropic' ? 'bg-amber-500/20 text-amber-300 border border-amber-500/30' : m.provider === 'DeepSeek' ? 'bg-blue-500/20 text-blue-300 border border-blue-500/30' : m.provider === 'xAI' ? 'bg-red-500/20 text-red-300 border border-red-500/30' : 'bg-zinc-800 text-zinc-300'}">
                  {m.provider}
                </span>
                <span class="font-bold text-white text-xs truncate">{m.name}</span>
              </div>

              <div class="text-right shrink-0">
                <span class="text-emerald-400 font-bold text-sm tabular-nums">${m.cost.toFixed(2)}</span>
                <span class="text-[10px] text-zinc-500 ml-1.5">({costShare.toFixed(1)}%)</span>
              </div>
            </div>

            <!-- Mini Progress bar representing cost share -->
            <div class="w-full h-1.5 bg-zinc-900 rounded-full overflow-hidden flex">
              <div
                style="width: {costShare}%"
                class="h-full bg-purple-500/80 rounded-full transition-all duration-300"
              ></div>
            </div>

            <div class="flex items-center justify-between text-[10px] text-zinc-400 pt-0.5">
              <div>
                <span class="text-zinc-500">TOKENS:</span> <strong class="text-zinc-200">{formatLarge(m.tokens)}</strong>
                <span class="text-zinc-500 ml-1">({m.percentage.toFixed(1)}%)</span>
              </div>
              <div>
                <span class="text-zinc-500">ĐƠN GIÁ:</span>
                <strong class="text-purple-300">${unitCost1M.toFixed(3)}</strong>
                <span class="text-zinc-600">/ 1M tokens</span>
              </div>
            </div>
          </div>
        {/each}
      </div>
    {/if}
  </div>
</div>
