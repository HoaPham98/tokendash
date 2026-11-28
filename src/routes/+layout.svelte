<script lang="ts">
  import { onMount } from 'svelte';
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import '../app.css';
  import { analyticsStore } from '$lib/stores/analytics.svelte';
  import { fetchAppUpdateStatus } from '$lib/api';
  import { formatRelativeTime } from '$lib/format';
  import type { DatePreset } from '$lib/types';
  import {
    Activity,
    BarChart3,
    ChevronLeft,
    ChevronRight,
    Cpu,
    Menu,
    RefreshCw,
    Server,
    Terminal,
    X,
  } from 'lucide-svelte';

  let { children } = $props();

  let sidebarCollapsed = $state(false);
  let mobileMenuOpen = $state(false);
  let appUpdateAvailable = $state(false);

  const navItems = [
    { href: '/', label: 'Overview', icon: Activity },
    { href: '/trends', label: 'Trends', icon: BarChart3 },
    { href: '/models', label: 'Models & Cost', icon: Cpu },
    { href: '/sessions', label: 'Sessions', icon: Terminal },
    { href: '/system', label: 'System & API', icon: Server },
  ];

  const datePresets: { id: DatePreset; label: string }[] = [
    { id: '7d', label: '7D' },
    { id: '30d', label: '30D' },
    { id: '90d', label: '90D' },
    { id: 'all', label: 'All' },
    { id: 'custom', label: 'Custom' },
  ];

  function isActiveRoute(href: string): boolean {
    const pathname = page.url.pathname;
    if (href === '/') return pathname === '/';
    return pathname.startsWith(href);
  }

  onMount(() => {
    // Translate legacy Windows Widget deep-links (#screen=...) to real routes
    const applyLegacyDeepLink = () => {
      const hash = window.location.hash.toLowerCase();
      const search = window.location.search.toLowerCase();
      if (hash.includes('economics') || search.includes('economics')) {
        void goto('/models', { replaceState: true });
      } else if (hash.includes('sessions') || search.includes('sessions')) {
        void goto('/sessions', { replaceState: true });
      } else if (hash.includes('dashboard') || search.includes('dashboard')) {
        void goto('/', { replaceState: true });
      }
    };

    applyLegacyDeepLink();
    window.addEventListener('hashchange', applyLegacyDeepLink);

    void analyticsStore.load(false);
    const stopPolling = analyticsStore.startVisibilityAwarePolling(60_000);

    const checkCachedAppUpdate = () => {
      void fetchAppUpdateStatus(false)
        .then((status) => {
          appUpdateAvailable = Boolean(status?.update_available);
        })
        .catch(() => {});
    };

    checkCachedAppUpdate();
    const delayedAppUpdateTimer = window.setTimeout(checkCachedAppUpdate, 6500);

    return () => {
      window.removeEventListener('hashchange', applyLegacyDeepLink);
      window.clearTimeout(delayedAppUpdateTimer);
      stopPolling();
    };
  });
</script>

<div class="min-h-screen lg:h-screen lg:overflow-hidden bg-[#0F172A] text-[#F8FAFC] flex flex-col lg:flex-row">
  <!-- Mobile Drawer Overlay -->
  {#if mobileMenuOpen}
    <div
      class="fixed inset-0 z-40 bg-black/60 backdrop-blur-xs lg:hidden"
      role="presentation"
      onclick={() => (mobileMenuOpen = false)}
    ></div>
  {/if}

  <!-- Sidebar Navigation -->
  <aside
    class="fixed inset-y-0 left-0 z-50 lg:static flex flex-col bg-[#11192B] border-r border-slate-700/40 transition-all duration-200 {mobileMenuOpen
      ? 'translate-x-0'
      : '-translate-x-full lg:translate-x-0'} {sidebarCollapsed ? 'lg:w-[72px]' : 'w-60'}"
  >
    <!-- Brand Header -->
    <div class="h-14 px-4 flex items-center justify-between border-b border-slate-700/40 shrink-0">
      <a href="/" class="flex items-center gap-2.5 min-w-0">
        <img src="/icon.svg" alt="TokenDash" class="w-8 h-8 rounded-lg shrink-0" />
        {#if !sidebarCollapsed}
          <div class="truncate">
            <div class="text-sm font-bold tracking-tight text-slate-50 leading-none">TokenDash</div>
            <div class="text-[11px] font-mono text-slate-400 mt-0.5">AI Usage Analytics</div>
          </div>
        {/if}
      </a>

      <button
        type="button"
        onclick={() => (sidebarCollapsed = !sidebarCollapsed)}
        class="hidden lg:inline-flex p-1.5 rounded-lg text-slate-400 hover:text-slate-100 hover:bg-slate-800/80 transition-colors cursor-pointer"
        aria-label={sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'}
      >
        {#if sidebarCollapsed}
          <ChevronRight class="w-4 h-4" />
        {:else}
          <ChevronLeft class="w-4 h-4" />
        {/if}
      </button>

      <button
        type="button"
        onclick={() => (mobileMenuOpen = false)}
        class="lg:hidden p-1.5 rounded-lg text-slate-400 hover:text-slate-100 hover:bg-slate-800/80 cursor-pointer"
        aria-label="Close navigation"
      >
        <X class="w-4 h-4" />
      </button>
    </div>

    <!-- Navigation Links -->
    <nav class="flex-1 p-3 space-y-1" aria-label="Primary navigation">
      {#each navItems as item}
        {@const active = isActiveRoute(item.href)}
        {@const Icon = item.icon}
        <a
          href={item.href}
          onclick={() => (mobileMenuOpen = false)}
          title={sidebarCollapsed ? item.label : undefined}
          class="relative flex items-center gap-3 px-3 py-2 rounded-lg text-sm font-medium transition-colors {active
            ? 'bg-emerald-500/15 text-emerald-400 border border-emerald-500/30'
            : 'text-slate-300 hover:text-white hover:bg-slate-800/60 border border-transparent'}"
        >
          <Icon class="w-4 h-4 shrink-0" aria-hidden="true" />
          {#if !sidebarCollapsed}
            <span class="truncate">{item.label}</span>
            {#if item.href === '/system' && appUpdateAvailable}
              <span
                class="ml-auto inline-flex h-2 w-2 shrink-0 rounded-full bg-amber-400"
                title="TokenDash update available"
                aria-label="TokenDash update available"
              ></span>
            {/if}
          {:else if item.href === '/system' && appUpdateAvailable}
            <span
              class="absolute top-1.5 right-1.5 h-2 w-2 rounded-full bg-amber-400"
              title="TokenDash update available"
              aria-label="TokenDash update available"
            ></span>
          {/if}
        </a>
      {/each}
    </nav>

    <!-- Daemon Status Footer -->
    <div class="p-3 border-t border-slate-700/40 text-xs font-mono text-slate-400">
      {#if !sidebarCollapsed}
        <div class="p-2.5 rounded-lg bg-[#1B2336] border border-slate-700/40 space-y-1">
          <div class="flex items-center justify-between">
            <span class="text-slate-400">Daemon</span>
            <span class="inline-flex items-center gap-1.5 text-emerald-400">
              <span class="w-1.5 h-1.5 rounded-full bg-emerald-400"></span>
              :{analyticsStore.network.port}
            </span>
          </div>
          <div class="text-[11px] text-slate-400 truncate" title={analyticsStore.network.url}>
            {analyticsStore.network.url}
          </div>
        </div>
      {:else}
        <div class="flex justify-center" title="Daemon :{analyticsStore.network.port}">
          <span class="w-2.5 h-2.5 rounded-full bg-emerald-400"></span>
        </div>
      {/if}
    </div>
  </aside>

  <!-- Main Workspace -->
  <div class="flex-1 flex flex-col min-w-0 lg:h-screen lg:overflow-y-auto">
    <!-- Sticky Top Filter Bar -->
    <header
      class="sticky top-0 z-30 bg-[#0F172A]/90 backdrop-blur-md border-b border-slate-700/40 px-4 sm:px-6 py-2.5 flex flex-wrap items-center justify-between gap-3"
    >
      <div class="flex items-center gap-2.5 flex-wrap">
        <button
          type="button"
          onclick={() => (mobileMenuOpen = true)}
          class="lg:hidden p-2 rounded-lg bg-[#1B2336] border border-slate-700/50 text-slate-300 hover:text-white cursor-pointer"
          aria-label="Open navigation"
        >
          <Menu class="w-4 h-4" />
        </button>

        <!-- Date Range Preset Pills -->
        <div
          class="inline-flex items-center bg-[#1B2336] border border-slate-700/50 rounded-lg p-0.5 text-xs font-mono"
          role="group"
          aria-label="Date range filter"
        >
          {#each datePresets as preset}
            <button
              type="button"
              onclick={() => (analyticsStore.datePreset = preset.id)}
              class="px-2.5 py-1 rounded-md transition-colors cursor-pointer {analyticsStore.datePreset ===
              preset.id
                ? 'bg-emerald-500/20 text-emerald-400 font-semibold'
                : 'text-slate-400 hover:text-slate-100'}"
            >
              {preset.label}
            </button>
          {/each}
        </div>

        {#if analyticsStore.datePreset === 'custom'}
          <div class="flex items-center gap-1.5 text-xs font-mono">
            <input
              type="date"
              bind:value={analyticsStore.customStart}
              aria-label="Start date"
              class="bg-[#1B2336] border border-slate-700/60 rounded-lg px-2 py-1 text-slate-100 text-xs"
            />
            <span class="text-slate-500">to</span>
            <input
              type="date"
              bind:value={analyticsStore.customEnd}
              aria-label="End date"
              class="bg-[#1B2336] border border-slate-700/60 rounded-lg px-2 py-1 text-slate-100 text-xs"
            />
          </div>
        {/if}

        <!-- Agent Filter Dropdown -->
        <select
          id="global-agent-filter"
          name="agent"
          bind:value={analyticsStore.selectedAgent}
          aria-label="Filter by agent"
          class="bg-[#1B2336] border border-slate-700/50 rounded-lg px-2.5 py-1.5 text-xs font-mono text-slate-200 cursor-pointer"
        >
          <option value="all">All Agents ({analyticsStore.report.agents.length})</option>
          {#each analyticsStore.report.agents as agent}
            <option value={agent}>{agent}</option>
          {/each}
        </select>
      </div>

      <!-- Sync Status & Refresh -->
      <div class="flex items-center gap-3 text-xs font-mono">
        {#if analyticsStore.lastSyncedAt}
          <span class="text-slate-400 hidden sm:inline">
            Synced {formatRelativeTime(analyticsStore.lastSyncedAt.toISOString())}
          </span>
        {/if}

        <button
          type="button"
          onclick={() => analyticsStore.load(true)}
          disabled={analyticsStore.loading || analyticsStore.refreshing}
          class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-[#1B2336] hover:bg-[#272F42] border border-slate-700/60 text-slate-200 transition-colors cursor-pointer disabled:opacity-60"
        >
          <RefreshCw
            class="w-3.5 h-3.5 {analyticsStore.loading || analyticsStore.refreshing
              ? 'animate-spin text-emerald-400'
              : 'text-emerald-400'}"
            aria-hidden="true"
          />
          <span>{analyticsStore.refreshing ? 'Refreshing...' : 'Refresh'}</span>
        </button>
      </div>
    </header>

    <!-- Main Page Content -->
    <main class="flex-1 p-4 sm:p-6 max-w-7xl w-full mx-auto space-y-5">
      {#if analyticsStore.error}
        <div
          role="alert"
          class="bg-rose-500/10 border border-rose-500/30 text-rose-300 px-4 py-3 rounded-xl text-xs font-mono flex items-center justify-between gap-3"
        >
          <span>Error loading analytics: {analyticsStore.error}</span>
          <button
            type="button"
            onclick={() => analyticsStore.load(true)}
            class="px-2.5 py-1 rounded bg-rose-500/20 hover:bg-rose-500/30 text-rose-200 cursor-pointer"
          >
            Retry
          </button>
        </div>
      {/if}

      {@render children()}
    </main>
  </div>
</div>
