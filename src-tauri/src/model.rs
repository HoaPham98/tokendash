use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UnifiedReport {
    #[serde(default)]
    pub daily: Vec<DailyUsage>,
    #[serde(alias = "sessions", default)]
    pub session: Vec<RawSessionUsage>,
    #[serde(default)]
    pub monthly: Vec<DailyUsage>,
    pub totals: Option<UsageTotals>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RawSessionUsage {
    #[serde(default)]
    pub period: Option<String>,
    #[serde(rename = "sessionId", default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub agent: String,
    #[serde(rename = "inputTokens", default)]
    pub input_tokens: u64,
    #[serde(rename = "outputTokens", default)]
    pub output_tokens: u64,
    #[serde(rename = "cacheCreationTokens", default)]
    pub cache_creation_tokens: u64,
    #[serde(rename = "cacheReadTokens", default)]
    pub cache_read_tokens: u64,
    #[serde(rename = "totalTokens", default)]
    pub total_tokens: u64,
    #[serde(rename = "totalCost", default)]
    pub total_cost: f64,
    #[serde(rename = "modelsUsed", default)]
    pub models_used: Vec<String>,
    #[serde(rename = "modelBreakdowns", default)]
    pub model_breakdowns: Vec<ModelBreakdown>,
    #[serde(default)]
    pub metadata: Option<SessionMetadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionMetadata {
    #[serde(rename = "lastActivity", default)]
    pub last_activity: Option<String>,
}

impl RawSessionUsage {
    pub fn to_item(&self) -> SessionItem {
        let id = self
            .session_id
            .clone()
            .or_else(|| self.period.clone())
            .unwrap_or_else(|| "unknown".to_string());
        let last_activity = self
            .metadata
            .as_ref()
            .and_then(|m| m.last_activity.clone())
            .unwrap_or_default();
        SessionItem {
            id,
            agent: if self.agent.is_empty() {
                "unknown".to_string()
            } else {
                self.agent.clone()
            },
            last_activity,
            input_tokens: self.input_tokens,
            output_tokens: self.output_tokens,
            cache_read_tokens: self.cache_read_tokens,
            cache_creation_tokens: self.cache_creation_tokens,
            total_tokens: self.total_tokens,
            total_cost: self.total_cost,
            models_used: self.models_used.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionItem {
    pub id: String,
    pub agent: String,
    pub last_activity: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_creation_tokens: u64,
    pub total_tokens: u64,
    pub total_cost: f64,
    pub models_used: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionsReport {
    pub sessions: Vec<SessionItem>,
    pub total_sessions: usize,
    pub total_cost: f64,
    pub total_tokens: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UsageReport {
    #[serde(default)]
    pub daily: Vec<DailyUsage>,
    pub totals: Option<UsageTotals>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DailyUsage {
    pub period: String,
    #[serde(default)]
    pub agent: String,
    #[serde(rename = "inputTokens", default)]
    pub input_tokens: u64,
    #[serde(rename = "outputTokens", default)]
    pub output_tokens: u64,
    #[serde(rename = "cacheCreationTokens", default)]
    pub cache_creation_tokens: u64,
    #[serde(rename = "cacheReadTokens", default)]
    pub cache_read_tokens: u64,
    #[serde(rename = "totalTokens", default)]
    pub total_tokens: u64,
    #[serde(rename = "totalCost", default)]
    pub total_cost: f64,
    #[serde(rename = "modelsUsed", default)]
    pub models_used: Vec<String>,
    #[serde(rename = "modelBreakdowns", default)]
    pub model_breakdowns: Vec<ModelBreakdown>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModelBreakdown {
    #[serde(rename = "modelName")]
    pub model_name: String,
    #[serde(default)]
    pub cost: f64,
    #[serde(rename = "inputTokens", default)]
    pub input_tokens: u64,
    #[serde(rename = "outputTokens", default)]
    pub output_tokens: u64,
    #[serde(rename = "cacheCreationTokens", default)]
    pub cache_creation_tokens: u64,
    #[serde(rename = "cacheReadTokens", default)]
    pub cache_read_tokens: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UsageTotals {
    #[serde(rename = "inputTokens", default)]
    pub input_tokens: u64,
    #[serde(rename = "outputTokens", default)]
    pub output_tokens: u64,
    #[serde(rename = "cacheCreationTokens", default)]
    pub cache_creation_tokens: u64,
    #[serde(rename = "cacheReadTokens", default)]
    pub cache_read_tokens: u64,
    #[serde(rename = "totalTokens", default)]
    pub total_tokens: u64,
    #[serde(rename = "totalCost", default)]
    pub total_cost: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModelStat {
    pub name: String,
    pub provider: String,
    pub tokens: u64,
    pub cost: f64,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TimelinePoint {
    pub date: String,
    pub tokens: u64,
    pub cost: f64,
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GrassDay {
    pub date: String,
    pub tokens: u64,
    pub level: u8, // 0 to 4
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DailyAnalyticsRecord {
    pub date: String,
    pub agent: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_creation_tokens: u64,
    pub cache_read_tokens: u64,
    pub total_tokens: u64,
    pub total_cost: f64,
    pub models_used: Vec<String>,
    pub model_breakdowns: Vec<ModelBreakdown>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MonthlyAnalyticsRecord {
    pub period: String,
    pub agent: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_creation_tokens: u64,
    pub cache_read_tokens: u64,
    pub total_tokens: u64,
    pub total_cost: f64,
    pub models_used: Vec<String>,
    pub model_breakdowns: Vec<ModelBreakdown>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionAnalyticsItem {
    pub id: String,
    pub agent: String,
    pub last_activity: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_creation_tokens: u64,
    pub total_tokens: u64,
    pub total_cost: f64,
    pub models_used: Vec<String>,
    pub model_breakdowns: Vec<ModelBreakdown>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AnalyticsReport {
    pub totals: UsageTotals,
    pub daily: Vec<DailyAnalyticsRecord>,
    pub monthly: Vec<MonthlyAnalyticsRecord>,
    pub sessions: Vec<SessionAnalyticsItem>,
    pub grass: Vec<GrassDay>,
    pub agents: Vec<String>,
    pub models: Vec<String>,
    pub providers: Vec<String>,
    #[serde(default)]
    pub model_labels: HashMap<String, String>,
    pub last_updated: String,
}

pub fn infer_provider(model_name: &str) -> String {
    let lower = model_name.to_lowercase();
    if lower.contains("claude") {
        "Anthropic".to_string()
    } else if lower.contains("gemini") {
        "Google".to_string()
    } else if lower.contains("gpt") || lower.contains("codex") || lower.contains("o1") || lower.contains("o3") || lower.contains("o4") {
        "OpenAI".to_string()
    } else if lower.contains("deepseek") {
        "DeepSeek".to_string()
    } else if lower.contains("grok") {
        "xAI".to_string()
    } else {
        "Other".to_string()
    }
}

fn normalize_agent(agent: &str) -> String {
    let trimmed = agent.trim();
    if trimmed.is_empty() {
        "unknown".to_string()
    } else {
        trimmed.to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DashboardSummary {
    pub total_tokens: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_creation_tokens: u64,
    pub cache_hit_pct: f64,
    pub total_cost: f64,
    pub today_tokens: u64,
    pub today_cost: f64,
    pub active_days: usize,
    pub sessions: usize,
    pub models: Vec<ModelStat>,
    pub timeline: Vec<TimelinePoint>,
    pub grass: Vec<GrassDay>,
    pub last_updated: String,
}

impl UnifiedReport {
    pub fn to_summary(&self) -> DashboardSummary {
        let totals = self.totals.clone().unwrap_or_default();
        let total_tokens = totals.total_tokens;
        let input_tokens = totals.input_tokens;
        let output_tokens = totals.output_tokens;
        let cache_read_tokens = totals.cache_read_tokens;
        let cache_creation_tokens = totals.cache_creation_tokens;
        let total_cost = totals.total_cost;

        let cache_hit_pct = if total_tokens > 0 {
            (cache_read_tokens as f64 / total_tokens as f64) * 100.0
        } else {
            0.0
        };

        let mut daily_map: HashMap<String, TimelinePoint> = HashMap::new();
        let mut model_map: HashMap<String, (u64, f64)> = HashMap::new();
        let mut today_tokens = 0u64;
        let mut today_cost = 0.0f64;

        let latest_date = self.daily.last().map(|d| d.period.clone()).unwrap_or_default();

        for day in &self.daily {
            let entry = daily_map.entry(day.period.clone()).or_insert_with(|| TimelinePoint {
                date: day.period.clone(),
                tokens: 0,
                cost: 0.0,
                input: 0,
                output: 0,
                cache_read: 0,
            });
            entry.tokens += day.total_tokens;
            entry.cost += day.total_cost;
            entry.input += day.input_tokens;
            entry.output += day.output_tokens;
            entry.cache_read += day.cache_read_tokens;

            if day.period == latest_date {
                today_tokens += day.total_tokens;
                today_cost += day.total_cost;
            }

            for m in &day.model_breakdowns {
                let m_entry = model_map.entry(m.model_name.clone()).or_insert((0, 0.0));
                m_entry.0 += m.input_tokens + m.output_tokens + m.cache_read_tokens + m.cache_creation_tokens;
                m_entry.1 += m.cost;
            }
        }

        let mut timeline: Vec<TimelinePoint> = daily_map.into_values().collect();
        timeline.sort_by(|a, b| a.date.cmp(&b.date));

        let active_days = timeline.len();
        // Use exact sessions count if available, otherwise estimate from active days
        let sessions = if !self.session.is_empty() {
            self.session.len()
        } else {
            (active_days as f64 * 2.5).round() as usize
        };

        let mut models: Vec<ModelStat> = model_map
            .into_iter()
            .map(|(name, (m_tokens, m_cost))| {
                let percentage = if total_tokens > 0 {
                    (m_tokens as f64 / total_tokens as f64) * 100.0
                } else {
                    0.0
                };
                let provider = infer_provider(&name);

                ModelStat {
                    name,
                    provider,
                    tokens: m_tokens,
                    cost: m_cost,
                    percentage,
                }
            })
            .collect();

        models.sort_by(|a, b| b.cost.partial_cmp(&a.cost).unwrap_or(std::cmp::Ordering::Equal));

        let max_daily_tokens = timeline.iter().map(|p| p.tokens).max().unwrap_or(1);
        let mut grass: Vec<GrassDay> = Vec::new();
        let days_to_take = 182.min(timeline.len());
        let recent_timeline = if timeline.len() > days_to_take {
            &timeline[timeline.len() - days_to_take..]
        } else {
            &timeline[..]
        };

        for point in recent_timeline {
            let tokens = point.tokens;
            let level = if tokens == 0 {
                0
            } else if tokens < max_daily_tokens / 8 {
                1
            } else if tokens < max_daily_tokens / 4 {
                2
            } else if tokens < max_daily_tokens / 2 {
                3
            } else {
                4
            };

            grass.push(GrassDay {
                date: point.date.clone(),
                tokens,
                level,
            });
        }

        DashboardSummary {
            total_tokens,
            input_tokens,
            output_tokens,
            cache_read_tokens,
            cache_creation_tokens,
            cache_hit_pct,
            total_cost,
            today_tokens,
            today_cost,
            active_days,
            sessions,
            models,
            timeline,
            grass,
            last_updated: latest_date,
        }
    }

    pub fn to_sessions_report(&self) -> SessionsReport {
        let sessions: Vec<SessionItem> = self.session.iter().map(|s| s.to_item()).collect();
        let total_sessions = sessions.len();
        let total_cost = sessions.iter().map(|s| s.total_cost).sum();
        let total_tokens = sessions.iter().map(|s| s.total_tokens).sum();
        SessionsReport {
            sessions,
            total_sessions,
            total_cost,
            total_tokens,
        }
    }

    pub fn to_analytics_report(&self) -> AnalyticsReport {
        use std::collections::BTreeSet;

        let mut agent_set: BTreeSet<String> = BTreeSet::new();
        let mut model_set: BTreeSet<String> = BTreeSet::new();
        let mut provider_set: BTreeSet<String> = BTreeSet::new();

        let mut daily: Vec<DailyAnalyticsRecord> = self
            .daily
            .iter()
            .map(|d| {
                let agent = normalize_agent(&d.agent);
                agent_set.insert(agent.clone());
                for m in &d.models_used {
                    model_set.insert(m.clone());
                    provider_set.insert(infer_provider(m));
                }
                for mb in &d.model_breakdowns {
                    model_set.insert(mb.model_name.clone());
                    provider_set.insert(infer_provider(&mb.model_name));
                }
                DailyAnalyticsRecord {
                    date: d.period.clone(),
                    agent,
                    input_tokens: d.input_tokens,
                    output_tokens: d.output_tokens,
                    cache_creation_tokens: d.cache_creation_tokens,
                    cache_read_tokens: d.cache_read_tokens,
                    total_tokens: d.total_tokens,
                    total_cost: d.total_cost,
                    models_used: d.models_used.clone(),
                    model_breakdowns: d.model_breakdowns.clone(),
                }
            })
            .collect();
        daily.sort_by(|a, b| a.date.cmp(&b.date).then_with(|| a.agent.cmp(&b.agent)));

        let mut monthly: Vec<MonthlyAnalyticsRecord> = if !self.monthly.is_empty() {
            self.monthly
                .iter()
                .map(|m| {
                    let agent = normalize_agent(&m.agent);
                    agent_set.insert(agent.clone());
                    for name in &m.models_used {
                        model_set.insert(name.clone());
                        provider_set.insert(infer_provider(name));
                    }
                    for mb in &m.model_breakdowns {
                        model_set.insert(mb.model_name.clone());
                        provider_set.insert(infer_provider(&mb.model_name));
                    }
                    MonthlyAnalyticsRecord {
                        period: m.period.clone(),
                        agent,
                        input_tokens: m.input_tokens,
                        output_tokens: m.output_tokens,
                        cache_creation_tokens: m.cache_creation_tokens,
                        cache_read_tokens: m.cache_read_tokens,
                        total_tokens: m.total_tokens,
                        total_cost: m.total_cost,
                        models_used: m.models_used.clone(),
                        model_breakdowns: m.model_breakdowns.clone(),
                    }
                })
                .collect()
        } else {
            // Fallback: derive monthly rollups from daily records keyed by (YYYY-MM, agent)
            let mut m_map: HashMap<(String, String), MonthlyAnalyticsRecord> = HashMap::new();
            let mut m_models: HashMap<(String, String), BTreeSet<String>> = HashMap::new();
            let mut m_breakdowns: HashMap<(String, String), HashMap<String, ModelBreakdown>> = HashMap::new();

            for d in &daily {
                let month_key = if d.date.len() >= 7 {
                    d.date[..7].to_string()
                } else {
                    d.date.clone()
                };
                let key = (month_key.clone(), d.agent.clone());
                let entry = m_map.entry(key.clone()).or_insert_with(|| MonthlyAnalyticsRecord {
                    period: month_key,
                    agent: d.agent.clone(),
                    ..Default::default()
                });
                entry.input_tokens += d.input_tokens;
                entry.output_tokens += d.output_tokens;
                entry.cache_creation_tokens += d.cache_creation_tokens;
                entry.cache_read_tokens += d.cache_read_tokens;
                entry.total_tokens += d.total_tokens;
                entry.total_cost += d.total_cost;

                let used = m_models.entry(key.clone()).or_default();
                for name in &d.models_used {
                    used.insert(name.clone());
                }
                let b_map = m_breakdowns.entry(key).or_default();
                for mb in &d.model_breakdowns {
                    let b = b_map.entry(mb.model_name.clone()).or_insert_with(|| ModelBreakdown {
                        model_name: mb.model_name.clone(),
                        ..Default::default()
                    });
                    b.cost += mb.cost;
                    b.input_tokens += mb.input_tokens;
                    b.output_tokens += mb.output_tokens;
                    b.cache_creation_tokens += mb.cache_creation_tokens;
                    b.cache_read_tokens += mb.cache_read_tokens;
                }
            }

            m_map
                .into_iter()
                .map(|(key, mut rec)| {
                    if let Some(used) = m_models.remove(&key) {
                        rec.models_used = used.into_iter().collect();
                    }
                    if let Some(b_map) = m_breakdowns.remove(&key) {
                        rec.model_breakdowns = b_map.into_values().collect();
                    }
                    rec
                })
                .collect()
        };
        monthly.sort_by(|a, b| a.period.cmp(&b.period).then_with(|| a.agent.cmp(&b.agent)));

        let sessions: Vec<SessionAnalyticsItem> = self
            .session
            .iter()
            .map(|s| {
                let item = s.to_item();
                let agent = normalize_agent(&item.agent);
                agent_set.insert(agent.clone());
                for m in &item.models_used {
                    model_set.insert(m.clone());
                    provider_set.insert(infer_provider(m));
                }
                for mb in &s.model_breakdowns {
                    model_set.insert(mb.model_name.clone());
                    provider_set.insert(infer_provider(&mb.model_name));
                }
                SessionAnalyticsItem {
                    id: item.id,
                    agent,
                    last_activity: item.last_activity,
                    input_tokens: item.input_tokens,
                    output_tokens: item.output_tokens,
                    cache_read_tokens: item.cache_read_tokens,
                    cache_creation_tokens: item.cache_creation_tokens,
                    total_tokens: item.total_tokens,
                    total_cost: item.total_cost,
                    models_used: item.models_used,
                    model_breakdowns: s.model_breakdowns.clone(),
                }
            })
            .collect();

        let summary = self.to_summary();
        let totals = self.totals.clone().unwrap_or_else(|| UsageTotals {
            input_tokens: summary.input_tokens,
            output_tokens: summary.output_tokens,
            cache_creation_tokens: summary.cache_creation_tokens,
            cache_read_tokens: summary.cache_read_tokens,
            total_tokens: summary.total_tokens,
            total_cost: summary.total_cost,
        });

        AnalyticsReport {
            totals,
            daily,
            monthly,
            sessions,
            grass: summary.grass,
            agents: agent_set.into_iter().collect(),
            models: model_set.into_iter().collect(),
            providers: provider_set.into_iter().collect(),
            model_labels: HashMap::new(),
            last_updated: summary.last_updated,
        }
    }
}

impl UsageReport {
    pub fn to_summary(&self) -> DashboardSummary {
        let unified = UnifiedReport {
            daily: self.daily.clone(),
            session: vec![],
            monthly: vec![],
            totals: self.totals.clone(),
        };
        unified.to_summary()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialize_unified_report() {
        let raw_json = r#"{
            "daily": [{
                "period": "2026-09-15",
                "inputTokens": 100,
                "outputTokens": 50,
                "cacheCreationTokens": 0,
                "cacheReadTokens": 200,
                "totalTokens": 350,
                "totalCost": 0.05,
                "modelsUsed": ["deepseek-v4.1-flash"],
                "modelBreakdowns": []
            }],
            "session": [{
                "agent": "opencode",
                "period": "ses_12345",
                "inputTokens": 100,
                "outputTokens": 50,
                "cacheCreationTokens": 0,
                "cacheReadTokens": 200,
                "totalTokens": 350,
                "totalCost": 0.05,
                "modelsUsed": ["deepseek-v4.1-flash"],
                "modelBreakdowns": [],
                "metadata": {
                    "lastActivity": "2026-09-15T09:55:10.416Z"
                }
            }],
            "totals": {
                "inputTokens": 100,
                "outputTokens": 50,
                "cacheCreationTokens": 0,
                "cacheReadTokens": 200,
                "totalTokens": 350,
                "totalCost": 0.05
            }
        }"#;

        let report: Result<UnifiedReport, _> = serde_json::from_str(raw_json);
        assert!(report.is_ok(), "Failed to deserialize UnifiedReport: {:?}", report.err());

        let report = report.unwrap();
        assert_eq!(report.daily.len(), 1);
        assert_eq!(report.session.len(), 1);

        let sessions_report = report.to_sessions_report();
        assert_eq!(sessions_report.total_sessions, 1);
        assert_eq!(sessions_report.sessions[0].id, "ses_12345");
        assert_eq!(sessions_report.sessions[0].agent, "opencode");
        assert_eq!(sessions_report.sessions[0].last_activity, "2026-09-15T09:55:10.416Z");

        let summary = report.to_summary();
        assert_eq!(summary.sessions, 1);
        assert_eq!(summary.total_tokens, 350);
    }

    #[test]
    fn test_to_analytics_report_and_monthly_fallback() {
        let raw_json = r#"{
            "daily": [
                {
                    "period": "2026-09-15",
                    "agent": "",
                    "inputTokens": 100,
                    "outputTokens": 50,
                    "cacheCreationTokens": 10,
                    "cacheReadTokens": 200,
                    "totalTokens": 360,
                    "totalCost": 0.05,
                    "modelsUsed": ["claude-3-7-sonnet"],
                    "modelBreakdowns": [{
                        "modelName": "claude-3-7-sonnet",
                        "cost": 0.05,
                        "inputTokens": 100,
                        "outputTokens": 50,
                        "cacheCreationTokens": 10,
                        "cacheReadTokens": 200
                    }]
                },
                {
                    "period": "2026-09-16",
                    "agent": "claude",
                    "inputTokens": 200,
                    "outputTokens": 100,
                    "cacheCreationTokens": 0,
                    "cacheReadTokens": 300,
                    "totalTokens": 600,
                    "totalCost": 0.10,
                    "modelsUsed": ["gemini-2.5-pro"],
                    "modelBreakdowns": [{
                        "modelName": "gemini-2.5-pro",
                        "cost": 0.10,
                        "inputTokens": 200,
                        "outputTokens": 100,
                        "cacheCreationTokens": 0,
                        "cacheReadTokens": 300
                    }]
                }
            ],
            "session": [{
                "agent": "opencode",
                "period": "ses_abc",
                "inputTokens": 100,
                "outputTokens": 50,
                "cacheCreationTokens": 10,
                "cacheReadTokens": 200,
                "totalTokens": 360,
                "totalCost": 0.05,
                "modelsUsed": ["claude-3-7-sonnet"],
                "modelBreakdowns": [{
                    "modelName": "claude-3-7-sonnet",
                    "cost": 0.05,
                    "inputTokens": 100,
                    "outputTokens": 50,
                    "cacheCreationTokens": 10,
                    "cacheReadTokens": 200
                }],
                "metadata": { "lastActivity": "2026-09-15T09:55:10.416Z" }
            }],
            "totals": {
                "inputTokens": 300,
                "outputTokens": 150,
                "cacheCreationTokens": 10,
                "cacheReadTokens": 500,
                "totalTokens": 960,
                "totalCost": 0.15
            }
        }"#;

        let report: UnifiedReport = serde_json::from_str(raw_json).unwrap();
        let analytics = report.to_analytics_report();

        assert_eq!(analytics.daily.len(), 2);
        assert_eq!(analytics.daily[0].agent, "unknown");
        assert_eq!(analytics.daily[0].model_breakdowns.len(), 1);
        assert_eq!(analytics.monthly.len(), 2);
        assert_eq!(analytics.monthly[0].period, "2026-09");
        assert_eq!(analytics.sessions.len(), 1);
        assert_eq!(analytics.sessions[0].model_breakdowns.len(), 1);
        assert!(analytics.agents.contains(&"claude".to_string()));
        assert!(analytics.agents.contains(&"opencode".to_string()));
        assert!(analytics.models.contains(&"claude-3-7-sonnet".to_string()));
        assert!(analytics.providers.contains(&"Anthropic".to_string()));
        assert!(analytics.providers.contains(&"Google".to_string()));
    }
}
