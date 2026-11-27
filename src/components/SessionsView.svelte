<script lang="ts">
  import type { SessionsReport } from '$lib/types';
  import { RotateCw, Terminal, Clock, Cpu, Coins, ChevronRight } from 'lucide-svelte';

  let {
    sessionsReport,
    loading = false,
    onrefresh,
  }: {
    sessionsReport: SessionsReport;
    loading: boolean;
    onrefresh: () => void;
  } = $props();

  function formatLarge(n: number): string {
    if (n >= 1e9) return (n / 1e9).toFixed(1) + 'B';
    if (n >= 1e6) return (n / 1e6).toFixed(1) + 'M';
    if (n >= 1e3) return (n / 1e3).toFixed(1) + 'K';
    return n.toLocaleString();
  }

  function formatRelativeTime(isoStr: string): string {
    if (!isoStr) return 'Vừa xong';
    const date = new Date(isoStr);
    const diffMs = Date.now() - date.getTime();
    if (isNaN(diffMs) || diffMs < 0) return 'Vừa xong';
    const diffMins = Math.floor(diffMs / 60000);
    if (diffMins < 1) return 'Vừa xong';
    if (diffMins < 60) return `${diffMins}m trước`;
    const diffHours = Math.floor(diffMins / 60);
    if (diffHours < 24) return `${diffHours}h trước`;
    const diffDays = Math.floor(diffHours / 24);
    return `${diffDays}d trước`;
  }

  let latestSession = $derived(sessionsReport.sessions[0] ?? null);
  let avgCost = $derived(
    sessionsReport.total_sessions > 0
      ? sessionsReport.total_cost / sessionsReport.total_sessions
      : 0
  );
</script>

<div class="flex flex-col bg-black text-slate-100 select-none space-y-4">
  <!-- Top Navigation & Status Bar -->
  <div class="flex justify-between items-center text-xs tracking-wider pb-3 border-b border-zinc-900/80">
    <div class="flex items-center gap-2">
      <span class="inline-flex items-center gap-1.5 px-2 py-0.5 rounded-full bg-blue-500/15 border border-blue-500/30 text-blue-400 font-mono text-[11px] font-semibold">
        <span class="w-1.5 h-1.5 rounded-full bg-blue-400 animate-pulse"></span>
        SESSIONS
      </span>
      <span class="px-2 py-0.5 rounded-md bg-zinc-900/80 border border-zinc-800 text-zinc-400 font-mono text-[10px]">
        {sessionsReport.total_sessions} PHIÊN GHI NHẬN
      </span>
    </div>

    <div class="flex items-center gap-3">
      <button
        onclick={onrefresh}
        disabled={loading}
        title="Làm mới danh sách sessions"
        class="hover:text-zinc-200 flex items-center gap-1.5 cursor-pointer transition-colors text-[11px] px-2.5 py-1 rounded bg-zinc-900/80 hover:bg-zinc-800 border border-zinc-800 font-mono"
      >
        <RotateCw class="w-3 h-3 {loading ? 'animate-spin text-blue-400' : ''}" />
        <span>refresh</span>
      </button>
    </div>
  </div>

  {#if loading && sessionsReport.sessions.length === 0}
    <!-- Skeleton loader -->
    <div class="p-6 rounded-2xl bg-zinc-950/60 border border-zinc-900 animate-pulse space-y-4">
      <div class="h-4 bg-zinc-900 rounded w-1/3"></div>
      <div class="h-8 bg-zinc-900 rounded w-2/3"></div>
      <div class="h-16 bg-zinc-900 rounded w-full"></div>
    </div>
  {:else if sessionsReport.sessions.length === 0}
    <!-- Empty State -->
    <div class="p-8 rounded-2xl bg-zinc-950/60 border border-zinc-900/80 flex flex-col items-center justify-center text-center space-y-3">
      <div class="w-12 h-12 rounded-2xl bg-zinc-900 flex items-center justify-center text-zinc-500">
        <Terminal class="w-6 h-6" />
      </div>
      <div>
        <h3 class="text-sm font-semibold text-zinc-300">Chưa có session nào được ghi nhận</h3>
        <p class="text-xs text-zinc-500 mt-1 max-w-sm">
          Bắt đầu một phiên làm việc với Claude Code hoặc OpenCode trên máy tính để theo dõi chi phí theo thời gian thực!
        </p>
      </div>
    </div>
  {:else}
    <!-- Latest Active Session Card -->
    {#if latestSession}
      <div class="p-4 rounded-2xl bg-zinc-950 border border-blue-500/20 relative overflow-hidden group">
        <div class="absolute -right-10 -top-10 w-32 h-32 bg-blue-500/5 rounded-full blur-2xl pointer-events-none"></div>

        <div class="flex items-center justify-between text-[11px] font-mono text-zinc-400 mb-2">
          <div class="flex items-center gap-2">
            <span class="px-2 py-0.5 rounded bg-blue-500/20 text-blue-400 border border-blue-500/30 font-bold uppercase tracking-wide">
              {latestSession.agent}
            </span>
            <span class="text-zinc-500 truncate max-w-[140px] sm:max-w-xs">{latestSession.id}</span>
          </div>
          <div class="flex items-center gap-1.5 text-zinc-400">
            <Clock class="w-3 h-3 text-zinc-500" />
            <span>{formatRelativeTime(latestSession.last_activity)}</span>
          </div>
        </div>

        <div class="grid grid-cols-2 sm:grid-cols-4 gap-3 my-2 pt-1">
          <div>
            <div class="text-[10px] font-mono text-zinc-500 uppercase">TOKENS PHIÊN</div>
            <div class="text-2xl font-extrabold font-mono text-white tabular-nums">
              {formatLarge(latestSession.total_tokens)}
            </div>
          </div>
          <div>
            <div class="text-[10px] font-mono text-zinc-500 uppercase">CHI PHÍ</div>
            <div class="text-2xl font-extrabold font-mono text-emerald-400 tabular-nums">
              ${latestSession.total_cost.toFixed(2)}
            </div>
          </div>
          <div>
            <div class="text-[10px] font-mono text-zinc-500 uppercase">CACHE READ</div>
            <div class="text-2xl font-extrabold font-mono text-amber-400 tabular-nums">
              {formatLarge(latestSession.cache_read_tokens)}
            </div>
          </div>
          <div>
            <div class="text-[10px] font-mono text-zinc-500 uppercase">MODELS SỬ DỤNG</div>
            <div class="text-xs font-mono text-zinc-300 truncate pt-1.5">
              {latestSession.models_used.join(', ') || 'None'}
            </div>
          </div>
        </div>
      </div>
    {/if}

    <!-- Summary KPI mini strip -->
    <div class="grid grid-cols-3 gap-2 text-center text-xs font-mono border-y border-zinc-900 py-2.5">
      <div>
        <span class="text-[10px] text-zinc-500 uppercase">TỔNG PHIÊN</span>
        <div class="text-base font-bold text-white">{sessionsReport.total_sessions}</div>
      </div>
      <div>
        <span class="text-[10px] text-zinc-500 uppercase">TỔNG CHI PHÍ</span>
        <div class="text-base font-bold text-emerald-400">${sessionsReport.total_cost.toFixed(2)}</div>
      </div>
      <div>
        <span class="text-[10px] text-zinc-500 uppercase">TB / PHIÊN</span>
        <div class="text-base font-bold text-blue-400">${avgCost.toFixed(2)}</div>
      </div>
    </div>

    <!-- Scrollable Sessions History Table -->
    <div class="space-y-2">
      <div class="text-[11px] font-mono uppercase tracking-wider text-zinc-500 flex justify-between items-center">
        <span>LỊCH SỬ CÁC PHIÊN GẦN ĐÂY</span>
        <span class="text-[10px] text-zinc-600">Cuộn để xem thêm</span>
      </div>

      <div class="max-h-56 overflow-y-auto space-y-1.5 pr-1 font-mono text-xs">
        {#each sessionsReport.sessions as s}
          <div class="p-2.5 rounded-xl bg-zinc-950/80 border border-zinc-900 hover:border-zinc-800 transition-colors flex items-center justify-between gap-3">
            <div class="flex items-center gap-2.5 min-w-0">
              <span class="px-1.5 py-0.5 rounded bg-zinc-900 border border-zinc-800 text-blue-400 text-[10px] uppercase font-bold shrink-0">
                {s.agent}
              </span>
              <div class="min-w-0">
                <div class="text-zinc-200 text-xs font-medium truncate max-w-[130px] sm:max-w-xs" title={s.id}>
                  {s.id}
                </div>
                <div class="text-[10px] text-zinc-500 flex items-center gap-2 mt-0.5">
                  <span>{formatRelativeTime(s.last_activity)}</span>
                  <span>·</span>
                  <span class="truncate max-w-[100px] text-zinc-400">{s.models_used.join(', ')}</span>
                </div>
              </div>
            </div>

            <div class="text-right shrink-0">
              <div class="text-zinc-100 font-bold tabular-nums">
                {formatLarge(s.total_tokens)} tokens
              </div>
              <div class="text-emerald-400 text-[11px] tabular-nums font-semibold">
                ${s.total_cost.toFixed(2)}
              </div>
            </div>
          </div>
        {/each}
      </div>
    </div>
  {/if}
</div>
