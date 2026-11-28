<script lang="ts">
  import { onMount } from 'svelte';
  import { analyticsStore } from '$lib/stores/analytics.svelte';
  import {
    fetchAppUpdateStatus,
    fetchEngineStatus,
    triggerAppUpdate,
    triggerEngineUpdate,
  } from '$lib/api';
  import type { AppUpdateStatus, EngineStatus } from '$lib/types';
  import { Check, Copy, Download, RefreshCw, Server, Terminal, ArrowUpCircle } from 'lucide-svelte';

  let appStatus = $state<AppUpdateStatus | null>(null);
  let loadingAppStatus = $state(false);
  let updatingApp = $state(false);
  let appUpdateMessage = $state('');

  let engineStatus = $state<EngineStatus | null>(null);
  let loadingStatus = $state(false);
  let updating = $state(false);
  let updateMessage = $state('');
  let copiedPath = $state('');

  const exposedEndpoints = [
    {
      method: 'GET',
      path: '/api/analytics',
      consumer: 'Web Analytics Dashboard',
      desc: 'Full daily/monthly/session records with model breakdowns and facets (?refresh=true)',
    },
    {
      method: 'GET',
      path: '/api/usage',
      consumer: 'Rainmeter, Lively Wallpaper, Custom Clients',
      desc: 'Compact summary payload (cached 15s TTL)',
    },
    {
      method: 'GET',
      path: '/api/sessions',
      consumer: 'Decor & Legacy Clients',
      desc: 'Compact session list summary',
    },
    {
      method: 'GET',
      path: '/api/refresh',
      consumer: 'Decor Clients',
      desc: 'Force refresh summary cache',
    },
    {
      method: 'GET',
      path: '/api/info',
      consumer: 'LAN Discovery',
      desc: 'Local IP, port, and base URL',
    },
    {
      method: 'GET',
      path: '/api/engine/status',
      consumer: 'System Console',
      desc: 'Installed and latest ccusage CLI versions',
    },
    {
      method: 'POST',
      path: '/api/engine/update',
      consumer: 'System Console',
      desc: 'Download and update embedded ccusage CLI binary',
    },
    {
      method: 'GET',
      path: '/api/app/status',
      consumer: 'System Console & Sidebar',
      desc: 'Check TokenDash app version and pending update (?check=1 to refresh)',
    },
    {
      method: 'POST',
      path: '/api/app/update',
      consumer: 'System Console',
      desc: 'Download, verify, and install signed TokenDash update',
    },
  ];

  async function loadAppStatus(forceCheck = false) {
    loadingAppStatus = true;
    if (forceCheck) {
      appUpdateMessage = '';
    }
    try {
      appStatus = await fetchAppUpdateStatus(forceCheck);
    } catch (err: unknown) {
      appUpdateMessage = err instanceof Error ? err.message : String(err);
    } finally {
      loadingAppStatus = false;
    }
  }

  async function handleAppUpdate() {
    updatingApp = true;
    appUpdateMessage = '';
    try {
      const res = await triggerAppUpdate();
      if (res.success) {
        appUpdateMessage = `Installed TokenDash v${res.updated_version ?? 'latest'}. Restarting daemon...`;
      } else {
        appUpdateMessage = res.error ?? 'App update failed';
      }
    } catch (err: unknown) {
      appUpdateMessage = err instanceof Error ? err.message : String(err);
    } finally {
      updatingApp = false;
      await loadAppStatus(false);
    }
  }

  async function loadStatus() {
    loadingStatus = true;
    try {
      engineStatus = await fetchEngineStatus();
    } catch (err: unknown) {
      updateMessage = err instanceof Error ? err.message : String(err);
    } finally {
      loadingStatus = false;
    }
  }

  async function handleUpdate() {
    updating = true;
    updateMessage = '';
    try {
      const res = await triggerEngineUpdate();
      if (res.success) {
        updateMessage = `Updated ccusage CLI to ${res.updated_version ?? 'latest'}`;
        await loadStatus();
      } else {
        updateMessage = res.error ?? 'Update failed';
      }
    } catch (err: unknown) {
      updateMessage = err instanceof Error ? err.message : String(err);
    } finally {
      updating = false;
    }
  }

  async function copyText(text: string) {
    try {
      await navigator.clipboard.writeText(text);
      copiedPath = text;
      setTimeout(() => {
        if (copiedPath === text) copiedPath = '';
      }, 1500);
    } catch {}
  }

  onMount(() => {
    void loadStatus();
    void loadAppStatus(false);
  });
</script>

<div class="space-y-5">
  <div>
    <h1 class="text-xl font-bold tracking-tight text-slate-50">System & API</h1>
    <p class="text-xs text-slate-400">
      Manage TokenDash app updates, the ccusage CLI engine, and local HTTP APIs exposed for decor apps
    </p>
  </div>

  <div class="grid grid-cols-1 lg:grid-cols-2 gap-4">
    <!-- TokenDash App Update Card -->
    <section class="p-5 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-4">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2 text-sm font-semibold text-slate-100">
          <Download class="w-4 h-4 text-amber-400" aria-hidden="true" />
          <span>TokenDash App</span>
        </div>
        <button
          type="button"
          onclick={() => loadAppStatus(true)}
          disabled={loadingAppStatus || updatingApp}
          class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-lg bg-[#0F172A] border border-slate-700/60 text-xs font-mono text-slate-300 hover:text-white cursor-pointer disabled:opacity-50"
        >
          <RefreshCw class="w-3 h-3 {loadingAppStatus ? 'animate-spin' : ''}" aria-hidden="true" />
          <span>Check</span>
        </button>
      </div>

      {#if appStatus}
        <div class="grid grid-cols-2 gap-3 text-xs font-mono">
          <div class="p-3 rounded-lg bg-[#0F172A] border border-slate-700/40">
            <div class="text-slate-400 text-[11px]">Installed Version</div>
            <div class="text-base font-bold text-slate-100 mt-0.5">
              v{appStatus.current_version}
            </div>
          </div>
          <div class="p-3 rounded-lg bg-[#0F172A] border border-slate-700/40">
            <div class="text-slate-400 text-[11px]">Latest Version</div>
            <div class="text-base font-bold {appStatus.update_available ? 'text-amber-400' : 'text-emerald-400'} mt-0.5">
              {appStatus.latest_version ? `v${appStatus.latest_version.replace(/^v/, '')}` : '—'}
            </div>
          </div>
        </div>

        {#if appStatus.body}
          <div class="p-2.5 rounded-lg bg-[#0F172A] border border-slate-700/40 text-xs text-slate-300 whitespace-pre-line max-h-24 overflow-y-auto">
            {appStatus.body}
          </div>
        {/if}

        <div class="flex flex-wrap items-center justify-between gap-3 pt-1">
          <span class="text-xs font-mono {appStatus.update_available ? 'text-amber-400' : 'text-emerald-400'}">
            {#if appStatus.downloading || updatingApp}
              Downloading & verifying update...
            {:else if appStatus.update_available}
              Update available
            {:else if appStatus.last_checked}
              TokenDash is up to date
            {:else}
              Not checked yet
            {/if}
          </span>

          <button
            type="button"
            onclick={handleAppUpdate}
            disabled={updatingApp || appStatus.downloading || !appStatus.update_available}
            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-amber-500/20 hover:bg-amber-500/30 border border-amber-500/40 text-amber-300 text-xs font-mono font-semibold cursor-pointer disabled:opacity-50"
          >
            <ArrowUpCircle class="w-4 h-4" aria-hidden="true" />
            <span>{updatingApp || appStatus.downloading ? 'Updating...' : 'Update & Restart'}</span>
          </button>
        </div>

        {#if appUpdateMessage || appStatus.error}
          <div class="p-2.5 rounded-lg bg-[#0F172A] border border-slate-700/50 text-xs font-mono text-slate-200">
            {appUpdateMessage || appStatus.error}
          </div>
        {/if}
      {:else}
        <div class="text-xs font-mono text-slate-400">Loading TokenDash update status...</div>
      {/if}
    </section>

    <!-- CLI Engine Card -->
    <section class="p-5 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-4">
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2 text-sm font-semibold text-slate-100">
          <Terminal class="w-4 h-4 text-emerald-400" aria-hidden="true" />
          <span>ccusage CLI Engine</span>
        </div>
        <button
          type="button"
          onclick={loadStatus}
          disabled={loadingStatus}
          class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-lg bg-[#0F172A] border border-slate-700/60 text-xs font-mono text-slate-300 hover:text-white cursor-pointer"
        >
          <RefreshCw class="w-3 h-3 {loadingStatus ? 'animate-spin' : ''}" aria-hidden="true" />
          <span>Check</span>
        </button>
      </div>

      {#if engineStatus}
        <div class="grid grid-cols-2 gap-3 text-xs font-mono">
          <div class="p-3 rounded-lg bg-[#0F172A] border border-slate-700/40">
            <div class="text-slate-400 text-[11px]">Installed Version</div>
            <div class="text-base font-bold text-slate-100 mt-0.5">
              {engineStatus.current_version ?? 'unknown'}
            </div>
          </div>
          <div class="p-3 rounded-lg bg-[#0F172A] border border-slate-700/40">
            <div class="text-slate-400 text-[11px]">Latest Version</div>
            <div class="text-base font-bold text-emerald-400 mt-0.5">
              {engineStatus.latest_version ?? '—'}
            </div>
          </div>
        </div>

        <div class="text-xs font-mono text-slate-400 break-all">
          Path: <span class="text-slate-300">{engineStatus.install_path}</span>
        </div>

        <div class="flex flex-wrap items-center justify-between gap-3 pt-1">
          <span class="text-xs font-mono {engineStatus.update_available ? 'text-amber-400' : 'text-emerald-400'}">
            {engineStatus.update_available ? 'Update available' : 'Engine is up to date'}
          </span>

          <button
            type="button"
            onclick={handleUpdate}
            disabled={updating || !engineStatus.update_available}
            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-emerald-500/20 hover:bg-emerald-500/30 border border-emerald-500/40 text-emerald-300 text-xs font-mono font-semibold cursor-pointer disabled:opacity-50"
          >
            <ArrowUpCircle class="w-4 h-4" aria-hidden="true" />
            <span>{updating ? 'Updating...' : 'Update CLI Engine'}</span>
          </button>
        </div>

        {#if updateMessage}
          <div class="p-2.5 rounded-lg bg-[#0F172A] border border-slate-700/50 text-xs font-mono text-slate-200">
            {updateMessage}
          </div>
        {/if}
      {:else}
        <div class="text-xs font-mono text-slate-400">Checking engine status...</div>
      {/if}
    </section>

    <!-- Local / LAN Daemon Card -->
    <section class="p-5 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-4">
      <div class="flex items-center gap-2 text-sm font-semibold text-slate-100">
        <Server class="w-4 h-4 text-sky-400" aria-hidden="true" />
        <span>Local & LAN Daemon</span>
      </div>

      <div class="space-y-3 text-xs font-mono">
        <div class="p-3 rounded-lg bg-[#0F172A] border border-slate-700/40 flex items-center justify-between gap-2">
          <div class="min-w-0">
            <div class="text-slate-400 text-[11px]">Base URL</div>
            <div class="text-slate-100 font-semibold truncate">{analyticsStore.network.url}</div>
          </div>
          <button
            type="button"
            onclick={() => copyText(analyticsStore.network.url)}
            class="p-2 rounded-lg bg-[#1B2336] hover:bg-[#272F42] border border-slate-700/60 text-slate-300 cursor-pointer shrink-0"
            aria-label="Copy base URL"
          >
            {#if copiedPath === analyticsStore.network.url}
              <Check class="w-3.5 h-3.5 text-emerald-400" />
            {:else}
              <Copy class="w-3.5 h-3.5" />
            {/if}
          </button>
        </div>

        <p class="text-slate-400 leading-relaxed font-sans">
          External desktop clients (such as the Rainmeter skin and Lively Wallpaper examples) consume
          the local HTTP daemon on port <code class="font-mono text-slate-200">{analyticsStore.network.port}</code>.
        </p>
      </div>
    </section>
  </div>

  <!-- Exposed API Reference -->
  <section class="p-5 rounded-xl bg-[#1B2336] border border-slate-700/40 space-y-3">
    <h2 class="text-sm font-semibold text-slate-100">Exposed HTTP Endpoints</h2>
    <div class="overflow-x-auto">
      <table class="w-full text-left text-xs font-mono">
        <thead>
          <tr class="text-slate-400 border-b border-slate-700/50">
            <th class="py-2 pr-3 font-medium">Method</th>
            <th class="py-2 px-3 font-medium">Endpoint</th>
            <th class="py-2 px-3 font-medium">Consumer</th>
            <th class="py-2 px-3 font-medium">Description</th>
            <th class="py-2 pl-3 text-right font-medium">Copy</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-800/70">
          {#each exposedEndpoints as ep}
            {@const fullUrl = `${analyticsStore.network.url}${ep.path}`}
            <tr class="hover:bg-slate-800/40 transition-colors">
              <td class="py-2.5 pr-3">
                <span class="px-2 py-0.5 rounded bg-emerald-500/15 text-emerald-300 border border-emerald-500/30">
                  {ep.method}
                </span>
              </td>
              <td class="py-2.5 px-3 text-slate-100 font-semibold">{ep.path}</td>
              <td class="py-2.5 px-3 text-sky-300">{ep.consumer}</td>
              <td class="py-2.5 px-3 text-slate-400 font-sans">{ep.desc}</td>
              <td class="py-2.5 pl-3 text-right">
                <button
                  type="button"
                  onclick={() => copyText(fullUrl)}
                  class="p-1.5 rounded bg-[#0F172A] hover:bg-slate-800 border border-slate-700/50 text-slate-300 cursor-pointer"
                  aria-label={`Copy ${ep.path}`}
                >
                  {#if copiedPath === fullUrl}
                    <Check class="w-3.5 h-3.5 text-emerald-400" />
                  {:else}
                    <Copy class="w-3.5 h-3.5" />
                  {/if}
                </button>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>
</div>
