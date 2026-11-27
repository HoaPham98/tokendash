<script lang="ts">
  import type { SessionAnalyticsItem } from '$lib/types';
  import { formatCurrency, formatModelLabel, formatRelativeTime, formatTokens, inferProvider } from '$lib/format';
  import { X, Clock, Cpu, Layers } from 'lucide-svelte';

  let {
    session = null,
    onclose,
  }: {
    session: SessionAnalyticsItem | null;
    onclose: () => void;
  } = $props();

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && session) {
      onclose();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if session}
  <div
    class="fixed inset-0 z-50 flex justify-end bg-black/60 backdrop-blur-xs"
    role="presentation"
    onclick={onclose}
  >
    <div
      role="dialog"
      aria-modal="true"
      aria-label="Session details"
      tabindex="-1"
      class="w-full max-w-lg bg-[#11192B] border-l border-slate-700/50 h-full overflow-y-auto p-6 space-y-6 shadow-2xl"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => e.stopPropagation()}
    >
      <!-- Header -->
      <div class="flex items-start justify-between gap-4 border-b border-slate-700/40 pb-4">
        <div class="min-w-0 space-y-1">
          <div class="flex items-center gap-2">
            <span
              class="px-2 py-0.5 rounded bg-sky-500/15 border border-sky-500/30 text-sky-300 text-xs font-mono uppercase font-semibold"
            >
              {session.agent}
            </span>
            <span class="text-xs font-mono text-slate-400 flex items-center gap-1">
              <Clock class="w-3.5 h-3.5" aria-hidden="true" />
              {formatRelativeTime(session.last_activity)}
            </span>
          </div>
          <h2 class="text-sm font-mono font-semibold text-slate-100 break-all pt-1">
            {session.id}
          </h2>
          {#if session.last_activity}
            <p class="text-xs font-mono text-slate-400">{session.last_activity}</p>
          {/if}
        </div>

        <button
          type="button"
          onclick={onclose}
          class="p-1.5 rounded-lg text-slate-400 hover:text-white hover:bg-slate-800 cursor-pointer shrink-0"
          aria-label="Close session drawer"
        >
          <X class="w-5 h-5" />
        </button>
      </div>

      <!-- KPI Grid -->
      <div class="grid grid-cols-2 gap-3">
        <div class="p-3.5 rounded-xl bg-[#1B2336] border border-slate-700/40">
          <div class="text-[11px] font-mono uppercase text-slate-400">Total Cost</div>
          <div class="text-2xl font-bold font-mono text-emerald-400 mt-1">
            {formatCurrency(session.total_cost)}
          </div>
        </div>
        <div class="p-3.5 rounded-xl bg-[#1B2336] border border-slate-700/40">
          <div class="text-[11px] font-mono uppercase text-slate-400">Total Tokens</div>
          <div class="text-2xl font-bold font-mono text-slate-100 mt-1">
            {formatTokens(session.total_tokens)}
          </div>
        </div>
      </div>

      <!-- Token Composition -->
      <div class="p-4 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-3">
        <div class="flex items-center gap-2 text-xs font-mono uppercase text-slate-400">
          <Layers class="w-3.5 h-3.5 text-sky-400" aria-hidden="true" />
          <span>Token Composition</span>
        </div>
        <div class="grid grid-cols-2 sm:grid-cols-4 gap-3 text-xs font-mono">
          <div>
            <div class="text-slate-400 text-[11px]">Input</div>
            <div class="text-sky-400 font-semibold text-sm mt-0.5">
              {formatTokens(session.input_tokens)}
            </div>
          </div>
          <div>
            <div class="text-slate-400 text-[11px]">Output</div>
            <div class="text-violet-400 font-semibold text-sm mt-0.5">
              {formatTokens(session.output_tokens)}
            </div>
          </div>
          <div>
            <div class="text-slate-400 text-[11px]">Cache Read</div>
            <div class="text-amber-400 font-semibold text-sm mt-0.5">
              {formatTokens(session.cache_read_tokens)}
            </div>
          </div>
          <div>
            <div class="text-slate-400 text-[11px]">Cache Create</div>
            <div class="text-rose-400 font-semibold text-sm mt-0.5">
              {formatTokens(session.cache_creation_tokens)}
            </div>
          </div>
        </div>
      </div>

      <!-- Model Breakdowns -->
      <div class="space-y-3">
        <div class="flex items-center gap-2 text-xs font-mono uppercase text-slate-400">
          <Cpu class="w-3.5 h-3.5 text-emerald-400" aria-hidden="true" />
          <span>Model Breakdowns ({session.model_breakdowns.length})</span>
        </div>

        {#if session.model_breakdowns.length === 0}
          <div class="p-4 rounded-xl bg-[#1B2336] border border-slate-700/40 text-xs font-mono text-slate-400">
            Models used: {session.models_used.map(formatModelLabel).join(', ') || 'None recorded'}
          </div>
        {:else}
          <div class="space-y-2">
            {#each session.model_breakdowns as mb}
              {@const mbTokens =
                mb.inputTokens + mb.outputTokens + mb.cacheReadTokens + mb.cacheCreationTokens}
              <div class="p-3.5 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-2">
                <div class="flex items-center justify-between gap-2">
                  <div class="min-w-0">
                    <div class="text-xs font-semibold text-slate-100 truncate" title={mb.modelName}>
                      {formatModelLabel(mb.modelName)}
                    </div>
                    <div class="text-[11px] font-mono text-slate-400 truncate">
                      {mb.modelName} · {inferProvider(mb.modelName)} · {formatTokens(mbTokens)} tokens
                    </div>
                  </div>
                  <div class="text-sm font-mono font-bold text-emerald-400 shrink-0">
                    {formatCurrency(mb.cost)}
                  </div>
                </div>
                <div class="grid grid-cols-4 gap-2 text-[11px] font-mono text-slate-400 pt-1 border-t border-slate-700/30">
                  <span>In: <strong class="text-sky-300">{formatTokens(mb.inputTokens)}</strong></span>
                  <span>Out: <strong class="text-violet-300">{formatTokens(mb.outputTokens)}</strong></span>
                  <span>CR: <strong class="text-amber-300">{formatTokens(mb.cacheReadTokens)}</strong></span>
                  <span>CC: <strong class="text-rose-300">{formatTokens(mb.cacheCreationTokens)}</strong></span>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}
