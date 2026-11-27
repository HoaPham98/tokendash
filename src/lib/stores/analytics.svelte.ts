import { fetchAnalyticsData, fetchNetworkInfo } from '$lib/api';
import { inferProvider, setModelCatalog } from '$lib/format';
import type {
  AnalyticsReport,
  DailyAnalyticsRecord,
  DatePreset,
  MonthlyAnalyticsRecord,
  NetworkInfo,
  SessionAnalyticsItem,
} from '$lib/types';

export interface AggregatedModelRow {
  name: string;
  provider: string;
  inputTokens: number;
  outputTokens: number;
  cacheReadTokens: number;
  cacheCreationTokens: number;
  tokens: number;
  cost: number;
  costSharePct: number;
  effectiveCostPer1M: number;
}

const DEFAULT_REPORT: AnalyticsReport = {
  totals: {
    inputTokens: 0,
    outputTokens: 0,
    cacheCreationTokens: 0,
    cacheReadTokens: 0,
    totalTokens: 0,
    totalCost: 0,
  },
  daily: [],
  monthly: [],
  sessions: [],
  grass: [],
  agents: [],
  models: [],
  providers: [],
  last_updated: '',
};

class AnalyticsStore {
  report = $state<AnalyticsReport>(DEFAULT_REPORT);
  network = $state<NetworkInfo>({
    ip: '127.0.0.1',
    port: 3848,
    url: 'http://127.0.0.1:3848',
  });

  loading = $state(false);
  refreshing = $state(false);
  error = $state('');
  lastSyncedAt = $state<Date | null>(null);
  initialized = $state(false);

  // Global filters
  datePreset = $state<DatePreset>('30d');
  customStart = $state('');
  customEnd = $state('');
  selectedAgent = $state<string>('all');

  private autoRefreshTimer: ReturnType<typeof setInterval> | null = null;
  private visibilityListenerAttached = false;

  // Compute inclusive YYYY-MM-DD bounds from preset/custom filters
  dateBounds = $derived.by(() => {
    const allDates = this.report.daily.map((d) => d.date).filter(Boolean).sort();
    const maxDate = allDates[allDates.length - 1] ?? new Date().toISOString().slice(0, 10);

    if (this.datePreset === 'all') {
      return { start: '', end: '' };
    }
    if (this.datePreset === 'custom') {
      return { start: this.customStart, end: this.customEnd };
    }

    const days = this.datePreset === '7d' ? 7 : this.datePreset === '30d' ? 30 : 90;
    const endDt = new Date(maxDate + 'T00:00:00Z');
    if (Number.isNaN(endDt.getTime())) {
      return { start: '', end: '' };
    }
    const startDt = new Date(endDt);
    startDt.setUTCDate(startDt.getUTCDate() - (days - 1));
    return {
      start: startDt.toISOString().slice(0, 10),
      end: maxDate,
    };
  });

  filteredDaily = $derived.by((): DailyAnalyticsRecord[] => {
    const { start, end } = this.dateBounds;
    return this.report.daily.filter((d) => {
      if (this.selectedAgent !== 'all' && d.agent !== this.selectedAgent) return false;
      if (start && d.date < start) return false;
      if (end && d.date > end) return false;
      return true;
    });
  });

  filteredMonthly = $derived.by((): MonthlyAnalyticsRecord[] => {
    const { start, end } = this.dateBounds;
    const startMonth = start ? start.slice(0, 7) : '';
    const endMonth = end ? end.slice(0, 7) : '';
    return this.report.monthly.filter((m) => {
      if (this.selectedAgent !== 'all' && m.agent !== this.selectedAgent) return false;
      if (startMonth && m.period < startMonth) return false;
      if (endMonth && m.period > endMonth) return false;
      return true;
    });
  });

  filteredSessions = $derived.by((): SessionAnalyticsItem[] => {
    const { start, end } = this.dateBounds;
    return this.report.sessions.filter((s) => {
      if (this.selectedAgent !== 'all' && s.agent !== this.selectedAgent) return false;
      const dayStr = s.last_activity ? s.last_activity.slice(0, 10) : '';
      if (start && dayStr && dayStr < start) return false;
      if (end && dayStr && dayStr > end) return false;
      return true;
    });
  });

  // Aggregated daily timeline merged across agents (respecting selectedAgent + dateBounds)
  dailyTimeline = $derived.by(() => {
    const byDate = new Map<
      string,
      {
        date: string;
        input: number;
        output: number;
        cacheRead: number;
        cacheCreation: number;
        tokens: number;
        cost: number;
      }
    >();

    for (const d of this.filteredDaily) {
      const existing = byDate.get(d.date) ?? {
        date: d.date,
        input: 0,
        output: 0,
        cacheRead: 0,
        cacheCreation: 0,
        tokens: 0,
        cost: 0,
      };
      existing.input += d.input_tokens;
      existing.output += d.output_tokens;
      existing.cacheRead += d.cache_read_tokens;
      existing.cacheCreation += d.cache_creation_tokens;
      existing.tokens += d.total_tokens;
      existing.cost += d.total_cost;
      byDate.set(d.date, existing);
    }

    return Array.from(byDate.values()).sort((a, b) => a.date.localeCompare(b.date));
  });

  filteredKpis = $derived.by(() => {
    let totalCost = 0;
    let totalTokens = 0;
    let inputTokens = 0;
    let outputTokens = 0;
    let cacheReadTokens = 0;
    let cacheCreationTokens = 0;

    for (const d of this.filteredDaily) {
      totalCost += d.total_cost;
      totalTokens += d.total_tokens;
      inputTokens += d.input_tokens;
      outputTokens += d.output_tokens;
      cacheReadTokens += d.cache_read_tokens;
      cacheCreationTokens += d.cache_creation_tokens;
    }

    const activeDays = this.dailyTimeline.length;
    const avgDailyBurn = activeDays > 0 ? totalCost / activeDays : 0;
    const cacheHitPct = totalTokens > 0 ? (cacheReadTokens / totalTokens) * 100 : 0;
    // Blended estimate (~$1.20 saved per 1M cache read tokens)
    const estimatedSavings = (cacheReadTokens / 1_000_000) * 1.2;

    return {
      totalCost,
      totalTokens,
      inputTokens,
      outputTokens,
      cacheReadTokens,
      cacheCreationTokens,
      activeDays,
      avgDailyBurn,
      cacheHitPct,
      estimatedSavings,
      sessionCount: this.filteredSessions.length,
    };
  });

  filteredModels = $derived.by((): AggregatedModelRow[] => {
    const map = new Map<
      string,
      {
        inputTokens: number;
        outputTokens: number;
        cacheReadTokens: number;
        cacheCreationTokens: number;
        cost: number;
      }
    >();

    for (const d of this.filteredDaily) {
      for (const mb of d.model_breakdowns) {
        const entry = map.get(mb.modelName) ?? {
          inputTokens: 0,
          outputTokens: 0,
          cacheReadTokens: 0,
          cacheCreationTokens: 0,
          cost: 0,
        };
        entry.inputTokens += mb.inputTokens;
        entry.outputTokens += mb.outputTokens;
        entry.cacheReadTokens += mb.cacheReadTokens;
        entry.cacheCreationTokens += mb.cacheCreationTokens;
        entry.cost += mb.cost;
        map.set(mb.modelName, entry);
      }
    }

    const totalCost = Array.from(map.values()).reduce((sum, m) => sum + m.cost, 0);

    return Array.from(map.entries())
      .map(([name, m]) => {
        const tokens = m.inputTokens + m.outputTokens + m.cacheReadTokens + m.cacheCreationTokens;
        const costSharePct = totalCost > 0 ? (m.cost / totalCost) * 100 : 0;
        const effectiveCostPer1M = tokens > 0 ? (m.cost / tokens) * 1_000_000 : 0;
        return {
          name,
          provider: inferProvider(name),
          inputTokens: m.inputTokens,
          outputTokens: m.outputTokens,
          cacheReadTokens: m.cacheReadTokens,
          cacheCreationTokens: m.cacheCreationTokens,
          tokens,
          cost: m.cost,
          costSharePct,
          effectiveCostPer1M,
        };
      })
      .sort((a, b) => b.cost - a.cost);
  });

  async load(forceRefresh = false): Promise<void> {
    if (!this.initialized) {
      this.loading = true;
    } else {
      this.refreshing = true;
    }
    this.error = '';

    try {
      const [analytics, net] = await Promise.all([
        fetchAnalyticsData(forceRefresh),
        this.initialized ? Promise.resolve(this.network) : fetchNetworkInfo(),
      ]);
      this.report = analytics;
      setModelCatalog(analytics.model_labels);
      this.network = net;
      this.lastSyncedAt = new Date();
      this.initialized = true;
    } catch (err: unknown) {
      this.error = err instanceof Error ? err.message : String(err);
    } finally {
      this.loading = false;
      this.refreshing = false;
    }
  }

  startVisibilityAwarePolling(intervalMs = 60_000): () => void {
    const startTimer = () => {
      if (this.autoRefreshTimer) return;
      this.autoRefreshTimer = setInterval(() => {
        if (typeof document !== 'undefined' && document.visibilityState === 'visible') {
          void this.load(false);
        }
      }, intervalMs);
    };

    const stopTimer = () => {
      if (this.autoRefreshTimer) {
        clearInterval(this.autoRefreshTimer);
        this.autoRefreshTimer = null;
      }
    };

    const onVisibilityChange = () => {
      if (document.visibilityState === 'hidden') {
        stopTimer();
      } else {
        startTimer();
      }
    };

    if (typeof document !== 'undefined') {
      if (document.visibilityState === 'visible') {
        startTimer();
      }
      if (!this.visibilityListenerAttached) {
        document.addEventListener('visibilitychange', onVisibilityChange);
        this.visibilityListenerAttached = true;
      }
    }

    return () => {
      stopTimer();
      if (typeof document !== 'undefined' && this.visibilityListenerAttached) {
        document.removeEventListener('visibilitychange', onVisibilityChange);
        this.visibilityListenerAttached = false;
      }
    };
  }
}

export const analyticsStore = new AnalyticsStore();
