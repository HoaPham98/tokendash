<script lang="ts">
  import type { GrassDay } from '$lib/types';
  import { formatTokens } from '$lib/format';

  let { grass = [] }: { grass: GrassDay[] } = $props();

  const colorMap = [
    'bg-[#1E293B] border-slate-700/40',
    'bg-emerald-950 border-emerald-800/50',
    'bg-emerald-700 border-emerald-500/50',
    'bg-emerald-500 border-emerald-400/60',
    'bg-emerald-300 border-emerald-200',
  ];

  let columns = $derived.by(() => {
    const cols: GrassDay[][] = [];
    const targetCount = 26 * 7;
    let data = [...grass];
    if (data.length < targetCount) {
      const paddingCount = targetCount - data.length;
      const dummy: GrassDay[] = Array.from({ length: paddingCount }, () => ({
        date: '',
        tokens: 0,
        level: 0,
      }));
      data = [...dummy, ...data];
    } else if (data.length > targetCount) {
      data = data.slice(data.length - targetCount);
    }

    for (let i = 0; i < data.length; i += 7) {
      cols.push(data.slice(i, i + 7));
    }
    return cols.slice(-26);
  });
</script>

<div class="flex flex-col space-y-2.5">
  <div class="flex items-center justify-between text-xs font-mono text-slate-400">
    <span class="uppercase tracking-wider text-[11px]">Activity Heatmap (Last 26 Weeks)</span>
    <span class="flex items-center gap-1.5 text-[11px] text-slate-400">
      <span>Less</span>
      <span class="w-2.5 h-2.5 rounded-[2px] bg-[#1E293B] border border-slate-700/40"></span>
      <span class="w-2.5 h-2.5 rounded-[2px] bg-emerald-950"></span>
      <span class="w-2.5 h-2.5 rounded-[2px] bg-emerald-700"></span>
      <span class="w-2.5 h-2.5 rounded-[2px] bg-emerald-500"></span>
      <span class="w-2.5 h-2.5 rounded-[2px] bg-emerald-300"></span>
      <span>More</span>
    </span>
  </div>

  <div class="flex gap-1 p-3 rounded-xl bg-[#0F172A]/70 border border-slate-700/40 overflow-x-auto">
    {#each columns as col}
      <div class="flex flex-col gap-1 shrink-0">
        {#each col as day}
          <div
            title={day.date ? `${day.date}: ${formatTokens(day.tokens)} tokens` : 'No activity'}
            class="w-3 h-3 rounded-[3px] border {colorMap[day.level] || colorMap[0]} transition-transform duration-150 hover:scale-125"
          ></div>
        {/each}
      </div>
    {/each}
  </div>
</div>
