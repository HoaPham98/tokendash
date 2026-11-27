<script lang="ts">
  import { onDestroy } from 'svelte';
  import {
    Chart,
    BarController,
    BarElement,
    LineController,
    LineElement,
    PointElement,
    DoughnutController,
    ArcElement,
    CategoryScale,
    LinearScale,
    Tooltip,
    Legend,
    Filler,
    type ChartConfiguration,
    type ChartType,
  } from 'chart.js';

  Chart.register(
    BarController,
    BarElement,
    LineController,
    LineElement,
    PointElement,
    DoughnutController,
    ArcElement,
    CategoryScale,
    LinearScale,
    Tooltip,
    Legend,
    Filler
  );

  let {
    type,
    data,
    options = {},
    height = 280,
    ariaLabel = 'Analytics chart',
  }: {
    type: ChartType;
    data: ChartConfiguration['data'];
    options?: ChartConfiguration['options'];
    height?: number;
    ariaLabel?: string;
  } = $props();

  let canvasEl: HTMLCanvasElement | undefined = $state();
  let chartInstance: Chart | null = null;

  $effect(() => {
    if (!canvasEl) return;
    const reducedMotion =
      typeof window !== 'undefined' &&
      window.matchMedia('(prefers-reduced-motion: reduce)').matches;

    const plainData = $state.snapshot(data) as ChartConfiguration['data'];
    const plainOptions = $state.snapshot(options) as ChartConfiguration['options'];

    const mergedOptions: ChartConfiguration['options'] = {
      responsive: true,
      maintainAspectRatio: false,
      animation: reducedMotion ? false : { duration: 220 },
      ...plainOptions,
    };

    if (chartInstance) {
      chartInstance.destroy();
      chartInstance = null;
    }

    chartInstance = new Chart(canvasEl, {
      type,
      data: plainData,
      options: mergedOptions,
    });

    return () => {
      chartInstance?.destroy();
      chartInstance = null;
    };
  });

  onDestroy(() => {
    chartInstance?.destroy();
    chartInstance = null;
  });
</script>

<div class="relative w-full" style="height: {height}px;">
  <canvas bind:this={canvasEl} aria-label={ariaLabel}></canvas>
</div>
