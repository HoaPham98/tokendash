use crate::ccusage_service::data_dir_fallback;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MODELS_DEV_API_URL: &str = "https://models.dev/api.json";
const CACHE_TTL_SECS: u64 = 24 * 60 * 60; // 24 hours

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct DiskCatalogCache {
    fetched_at_epoch_secs: u64,
    labels: HashMap<String, String>,
}

static MEMORY_CACHE: OnceLock<Mutex<Option<(u64, HashMap<String, String>)>>> = OnceLock::new();

fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn cache_file_path() -> PathBuf {
    data_dir_fallback()
        .join("aiusage")
        .join("cache")
        .join("models_dev_labels.json")
}

fn clean_display_name(raw_id: &str, name: &str) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return None;
    }
    // Strip redundant provider prefix like "OpenAI: GPT-4o-mini (2024-07-18)" -> "GPT-4o-mini (2024-07-18)"
    let without_prefix = if let Some((_prefix, rest)) = trimmed.split_once(": ") {
        rest.trim()
    } else {
        trimmed
    };

    let base_id = raw_id.split('/').next_back().unwrap_or(raw_id);
    // Skip if models.dev just echoes the lowercase raw ID (e.g. "gpt-5.6-sol") so local formatter capitalizes it
    if without_prefix.eq_ignore_ascii_case(base_id) && without_prefix == without_prefix.to_lowercase() {
        return None;
    }

    Some(without_prefix.to_string())
}

pub fn parse_models_dev_json(bytes: &[u8]) -> Result<HashMap<String, String>, String> {
    let root: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| format!("Invalid models.dev JSON: {}", e))?;
    let obj = root
        .as_object()
        .ok_or_else(|| "Expected top-level JSON object from models.dev".to_string())?;

    let mut labels = HashMap::new();
    for (_prov_id, prov_val) in obj {
        let Some(models_obj) = prov_val.get("models").and_then(|m| m.as_object()) else {
            continue;
        };
        for (model_id, model_val) in models_obj {
            let Some(raw_name) = model_val.get("name").and_then(|n| n.as_str()) else {
                continue;
            };
            if let Some(clean_name) = clean_display_name(model_id, raw_name) {
                let lower_full = model_id.to_lowercase();
                labels.entry(lower_full).or_insert_with(|| clean_name.clone());
                if let Some(tail) = model_id.split('/').next_back() {
                    labels.entry(tail.to_lowercase()).or_insert(clean_name);
                }
            }
        }
    }

    Ok(labels)
}

fn fetch_remote_catalog() -> Result<HashMap<String, String>, String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("aiusage/0.1.0")
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

    let res = client
        .get(MODELS_DEV_API_URL)
        .send()
        .map_err(|e| format!("Failed to fetch models.dev: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("models.dev returned HTTP {}", res.status()));
    }

    let bytes = res
        .bytes()
        .map_err(|e| format!("Failed to read models.dev body: {}", e))?;
    parse_models_dev_json(&bytes)
}

fn read_disk_cache() -> Option<DiskCatalogCache> {
    let path = cache_file_path();
    let content = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<DiskCatalogCache>(&content).ok()
}

fn write_disk_cache(cache: &DiskCatalogCache) {
    let path = cache_file_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(cache) {
        let _ = std::fs::write(path, json);
    }
}

/// Returns a cached map of `lowercase_base_model_id -> display_name` from models.dev.
/// Never fails: falls back to stale disk cache or empty map when offline.
pub fn get_model_labels() -> HashMap<String, String> {
    let now = now_epoch_secs();
    let mem_lock = MEMORY_CACHE.get_or_init(|| Mutex::new(None));

    if let Ok(guard) = mem_lock.lock() {
        if let Some((ts, map)) = &*guard {
            if now.saturating_sub(*ts) < CACHE_TTL_SECS {
                return map.clone();
            }
        }
    }

    // Check disk cache before hitting network
    let disk_cache = read_disk_cache();
    if let Some(ref dc) = disk_cache {
        if now.saturating_sub(dc.fetched_at_epoch_secs) < CACHE_TTL_SECS && !dc.labels.is_empty() {
            if let Ok(mut guard) = mem_lock.lock() {
                *guard = Some((dc.fetched_at_epoch_secs, dc.labels.clone()));
            }
            return dc.labels.clone();
        }
    }

    // Refresh from models.dev
    match fetch_remote_catalog() {
        Ok(labels) if !labels.is_empty() => {
            let dc = DiskCatalogCache {
                fetched_at_epoch_secs: now,
                labels: labels.clone(),
            };
            write_disk_cache(&dc);
            if let Ok(mut guard) = mem_lock.lock() {
                *guard = Some((now, labels.clone()));
            }
            labels
        }
        _ => {
            // Fallback to stale disk cache if available, otherwise empty
            let fallback = disk_cache.map(|d| d.labels).unwrap_or_default();
            if let Ok(mut guard) = mem_lock.lock() {
                *guard = Some((now.saturating_sub(CACHE_TTL_SECS - 300), fallback.clone()));
            }
            fallback
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_models_dev_json_and_cleanup() {
        let sample = br#"{
            "anthropic": {
                "name": "Anthropic",
                "models": {
                    "claude-opus-4-6": { "name": "Claude Opus 4.6" }
                }
            },
            "google": {
                "name": "Google",
                "models": {
                    "gemini-3.1-pro": { "name": "Gemini 3.1 Pro Preview" }
                }
            },
            "openai": {
                "name": "OpenAI",
                "models": {
                    "gpt-5.6-sol": { "name": "gpt-5.6-sol" },
                    "gpt-4o-mini-2024-07-18": { "name": "OpenAI: GPT-4o-mini (2024-07-18)" }
                }
            }
        }"#;

        let map = parse_models_dev_json(sample).unwrap();
        assert_eq!(map.get("claude-opus-4-6").map(String::as_str), Some("Claude Opus 4.6"));
        assert_eq!(map.get("gemini-3.1-pro").map(String::as_str), Some("Gemini 3.1 Pro Preview"));
        // Lowercase echo "gpt-5.6-sol" should be skipped so local formatter capitalizes it
        assert!(!map.contains_key("gpt-5.6-sol"));
        // Redundant "OpenAI: " prefix should be stripped
        assert_eq!(
            map.get("gpt-4o-mini-2024-07-18").map(String::as_str),
            Some("GPT-4o-mini (2024-07-18)")
        );
    }
}
