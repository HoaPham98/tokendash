export interface ModelStat {
  name: string;
  provider: string;
  tokens: number;
  cost: number;
  percentage: number;
}

export interface TimelinePoint {
  date: string;
  tokens: number;
  cost: number;
  input: number;
  output: number;
  cache_read: number;
}

export interface GrassDay {
  date: string;
  tokens: number;
  level: number; // 0 to 4
}

export interface DashboardSummary {
  total_tokens: number;
  input_tokens: number;
  output_tokens: number;
  cache_read_tokens: number;
  cache_creation_tokens: number;
  cache_hit_pct: number;
  total_cost: number;
  today_tokens: number;
  today_cost: number;
  active_days: number;
  sessions: number;
  models: ModelStat[];
  timeline: TimelinePoint[];
  grass: GrassDay[];
  last_updated: string;
}

export interface NetworkInfo {
  ip: string;
  local_ip?: string;
  port: number;
  url: string;
}

export interface SessionItem {
  id: string;
  agent: string;
  last_activity: string;
  input_tokens: number;
  output_tokens: number;
  cache_read_tokens: number;
  cache_creation_tokens: number;
  total_tokens: number;
  total_cost: number;
  models_used: string[];
}

export interface SessionsReport {
  sessions: SessionItem[];
  total_sessions: number;
  total_cost: number;
  total_tokens: number;
}

export interface UsageTotals {
  inputTokens: number;
  outputTokens: number;
  cacheCreationTokens: number;
  cacheReadTokens: number;
  totalTokens: number;
  totalCost: number;
}

export interface ModelBreakdown {
  modelName: string;
  cost: number;
  inputTokens: number;
  outputTokens: number;
  cacheCreationTokens: number;
  cacheReadTokens: number;
}

export interface DailyAnalyticsRecord {
  date: string;
  agent: string;
  input_tokens: number;
  output_tokens: number;
  cache_creation_tokens: number;
  cache_read_tokens: number;
  total_tokens: number;
  total_cost: number;
  models_used: string[];
  model_breakdowns: ModelBreakdown[];
}

export interface MonthlyAnalyticsRecord {
  period: string;
  agent: string;
  input_tokens: number;
  output_tokens: number;
  cache_creation_tokens: number;
  cache_read_tokens: number;
  total_tokens: number;
  total_cost: number;
  models_used: string[];
  model_breakdowns: ModelBreakdown[];
}

export interface SessionAnalyticsItem {
  id: string;
  agent: string;
  last_activity: string;
  input_tokens: number;
  output_tokens: number;
  cache_read_tokens: number;
  cache_creation_tokens: number;
  total_tokens: number;
  total_cost: number;
  models_used: string[];
  model_breakdowns: ModelBreakdown[];
}

export interface AnalyticsReport {
  totals: UsageTotals;
  daily: DailyAnalyticsRecord[];
  monthly: MonthlyAnalyticsRecord[];
  sessions: SessionAnalyticsItem[];
  grass: GrassDay[];
  agents: string[];
  models: string[];
  providers: string[];
  model_labels?: Record<string, string>;
  last_updated: string;
}

export interface EngineStatus {
  current_version: string | null;
  latest_version: string | null;
  update_available: boolean;
  install_path: string;
  error: string | null;
}

export interface EngineUpdateResult {
  success: boolean;
  updated_version?: string;
  error?: string;
}

export interface AppUpdateStatus {
  current_version: string;
  latest_version: string | null;
  update_available: boolean;
  downloading: boolean;
  body?: string | null;
  last_checked?: string | null;
  error?: string | null;
}

export interface AppUpdateResult {
  success: boolean;
  updated_version?: string;
  error?: string;
}

export type DatePreset = '7d' | '30d' | '90d' | 'all' | 'custom';
