import { invoke } from '@tauri-apps/api/core';
import type {
  AnalyticsReport,
  AppUpdateResult,
  AppUpdateStatus,
  DashboardSummary,
  EngineStatus,
  EngineUpdateResult,
  NetworkInfo,
  SessionsReport,
} from './types';

export function isTauriEnvironment(): boolean {
  if (typeof window === 'undefined') return false;
  return (
    '__TAURI_INTERNALS__' in window ||
    '__TAURI__' in window ||
    window.location.hostname === 'tauri.localhost'
  );
}

export const isTauri = isTauriEnvironment();

export async function fetchAnalyticsData(forceRefresh = false): Promise<AnalyticsReport> {
  if (isTauriEnvironment()) {
    try {
      return await invoke<AnalyticsReport>('get_analytics_data', { force: forceRefresh });
    } catch (ipcErr: unknown) {
      throw new Error(`Failed to load analytics via Tauri IPC: ${String(ipcErr)}`);
    }
  }

  const endpoint = forceRefresh ? '/api/analytics?refresh=true' : '/api/analytics';
  const res = await fetch(endpoint);
  if (!res.ok) {
    throw new Error(`HTTP ${res.status}: ${res.statusText}`);
  }
  const data = await res.json();
  if (data && typeof data === 'object' && 'error' in data) {
    throw new Error(String((data as { error: unknown }).error));
  }
  return data as AnalyticsReport;
}

export async function fetchUsageData(forceRefresh = false): Promise<DashboardSummary> {
  if (isTauriEnvironment()) {
    const cmd = forceRefresh ? 'refresh_usage_data' : 'get_usage_data';
    return await invoke<DashboardSummary>(cmd);
  }
  const endpoint = forceRefresh ? '/api/refresh' : '/api/usage';
  const res = await fetch(endpoint);
  if (!res.ok) throw new Error(`HTTP ${res.status}: ${res.statusText}`);
  return await res.json();
}

export async function fetchSessionsData(forceRefresh = false): Promise<SessionsReport> {
  if (isTauriEnvironment()) {
    return await invoke<SessionsReport>('get_sessions_data', { force: forceRefresh });
  }
  const res = await fetch('/api/sessions');
  if (!res.ok) throw new Error(`HTTP ${res.status}: ${res.statusText}`);
  return await res.json();
}

export async function fetchNetworkInfo(): Promise<NetworkInfo> {
  if (isTauriEnvironment()) {
    try {
      return await invoke<NetworkInfo>('get_network_info');
    } catch {}
  }

  try {
    const res = await fetch('/api/info');
    if (res.ok) {
      const data = await res.json();
      return {
        ip: data.local_ip ?? data.ip ?? '127.0.0.1',
        local_ip: data.local_ip,
        port: data.port ?? 3848,
        url: data.url ?? 'http://127.0.0.1:3848',
      };
    }
  } catch {}

  return {
    ip: typeof window !== 'undefined' ? window.location.hostname : '127.0.0.1',
    port: 3848,
    url: 'http://127.0.0.1:3848',
  };
}

export async function fetchEngineStatus(): Promise<EngineStatus> {
  const res = await fetch('/api/engine/status');
  if (!res.ok) {
    throw new Error(`HTTP ${res.status}: ${res.statusText}`);
  }
  return await res.json();
}

export async function triggerEngineUpdate(): Promise<EngineUpdateResult> {
  const res = await fetch('/api/engine/update', { method: 'POST' });
  if (!res.ok) {
    throw new Error(`HTTP ${res.status}: ${res.statusText}`);
  }
  return await res.json();
}

export async function fetchAppUpdateStatus(forceCheck = false): Promise<AppUpdateStatus> {
  const url = forceCheck ? '/api/app/status?check=1' : '/api/app/status';
  const res = await fetch(url);
  if (!res.ok) {
    throw new Error(`HTTP ${res.status}: ${res.statusText}`);
  }
  return await res.json();
}

export async function triggerAppUpdate(): Promise<AppUpdateResult> {
  const res = await fetch('/api/app/update', { method: 'POST' });
  if (!res.ok) {
    throw new Error(`HTTP ${res.status}: ${res.statusText}`);
  }
  return await res.json();
}
