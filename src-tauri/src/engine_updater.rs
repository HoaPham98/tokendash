use crate::ccusage_service::{
    ccusage_binary_name, find_existing_ccusage_binary, get_appdata_bin_dir, get_appdata_ccusage_path,
    query_binary_version,
};
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Cursor;
use tar::Archive;

pub fn platform_npm_package() -> Result<&'static str, String> {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        Ok("@ccusage/ccusage-win32-x64")
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        Ok("@ccusage/ccusage-darwin-arm64")
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        Ok("@ccusage/ccusage-darwin-x64")
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        Ok("@ccusage/ccusage-linux-x64")
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        Ok("@ccusage/ccusage-linux-arm64")
    }
    #[cfg(not(any(
        all(target_os = "windows", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64")
    )))]
    {
        Err(format!(
            "Unsupported platform: {}/{}",
            std::env::consts::OS,
            std::env::consts::ARCH
        ))
    }
}

pub fn platform_registry_url() -> Result<String, String> {
    let pkg = platform_npm_package()?;
    Ok(format!("https://registry.npmjs.org/{}/latest", pkg))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineStatus {
    pub current_version: Option<String>,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub install_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_checked: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Deserialize)]
struct NpmDist {
    tarball: String,
}

#[derive(Deserialize)]
struct NpmPackageLatest {
    version: String,
    dist: NpmDist,
}

pub fn parse_semver(v: &str) -> Option<(u64, u64, u64)> {
    let parts: Vec<&str> = v.trim().trim_start_matches('v').split('.').collect();
    if parts.len() >= 3 {
        let major = parts[0].parse().ok()?;
        let minor = parts[1].parse().ok()?;
        let patch_part = parts[2].split('-').next().unwrap_or(parts[2]);
        let patch = patch_part.parse().ok()?;
        Some((major, minor, patch))
    } else {
        None
    }
}

pub fn is_newer_version(remote: &str, local: &str) -> bool {
    if let (Some(r), Some(l)) = (parse_semver(remote), parse_semver(local)) {
        r > l
    } else {
        remote != local
    }
}

pub fn check_engine_status() -> EngineStatus {
    let resolved_path = find_existing_ccusage_binary().unwrap_or_else(get_appdata_ccusage_path);
    let install_path = resolved_path.to_string_lossy().to_string();
    let current_version = query_binary_version(&resolved_path);

    let registry_url = match platform_registry_url() {
        Ok(u) => u,
        Err(e) => {
            return EngineStatus {
                current_version,
                latest_version: None,
                update_available: false,
                install_path,
                last_checked: Some(now_timestamp()),
                error: Some(e),
            };
        }
    };

    let client = match reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return EngineStatus {
                current_version,
                latest_version: None,
                update_available: false,
                install_path,
                last_checked: Some(now_timestamp()),
                error: Some(format!("Failed to build HTTP client: {}", e)),
            };
        }
    };

    match client.get(&registry_url).send() {
        Ok(res) => {
            if res.status().is_success() {
                if let Ok(info) = res.json::<NpmPackageLatest>() {
                    let update_available = match &current_version {
                        Some(curr) => is_newer_version(&info.version, curr),
                        None => true,
                    };

                    EngineStatus {
                        current_version,
                        latest_version: Some(info.version),
                        update_available,
                        install_path,
                        last_checked: Some(now_timestamp()),
                        error: None,
                    }
                } else {
                    EngineStatus {
                        current_version,
                        latest_version: None,
                        update_available: false,
                        install_path,
                        last_checked: Some(now_timestamp()),
                        error: Some("Failed to parse registry metadata".into()),
                    }
                }
            } else {
                EngineStatus {
                    current_version,
                    latest_version: None,
                    update_available: false,
                    install_path,
                    last_checked: Some(now_timestamp()),
                    error: Some(format!("Registry returned HTTP {}", res.status())),
                }
            }
        }
        Err(e) => EngineStatus {
            current_version,
            latest_version: None,
            update_available: false,
            install_path,
            last_checked: Some(now_timestamp()),
            error: Some(format!("Registry check unreachable: {}", e)),
        },
    }
}

pub fn perform_engine_update() -> Result<String, String> {
    let bin_dir = get_appdata_bin_dir();
    let target_bin = get_appdata_ccusage_path();
    let bin_name = ccusage_binary_name();
    let registry_url = platform_registry_url()?;

    std::fs::create_dir_all(&bin_dir)
        .map_err(|e| format!("Failed to create bin dir {:?}: {}", bin_dir, e))?;

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))?;

    let res = client
        .get(&registry_url)
        .send()
        .map_err(|e| format!("Failed to query registry: {}", e))?;

    if !res.status().is_success() {
        return Err(format!("Registry query returned HTTP {}", res.status()));
    }

    let info: NpmPackageLatest = res
        .json()
        .map_err(|e| format!("Failed to parse registry metadata: {}", e))?;

    let tarball_url = info.dist.tarball;
    println!("Downloading ccusage update {} from {}", info.version, tarball_url);

    let tarball_bytes = client
        .get(&tarball_url)
        .send()
        .map_err(|e| format!("Failed to download tarball: {}", e))?
        .bytes()
        .map_err(|e| format!("Failed to read tarball response: {}", e))?;

    let gz = GzDecoder::new(Cursor::new(tarball_bytes));
    let mut archive = Archive::new(gz);

    let tmp_bin = bin_dir.join(format!("{}.tmp", bin_name));
    let mut found = false;

    for entry_res in archive.entries().map_err(|e| format!("Failed reading tar archive: {}", e))? {
        let mut entry = entry_res.map_err(|e| format!("Invalid tar entry: {}", e))?;
        let path = entry.path().map_err(|e| format!("Invalid path in tar: {}", e))?;
        if path.ends_with(bin_name) {
            let mut outfile = File::create(&tmp_bin)
                .map_err(|e| format!("Failed to create temporary file {:?}: {}", tmp_bin, e))?;
            std::io::copy(&mut entry, &mut outfile)
                .map_err(|e| format!("Failed to extract {}: {}", bin_name, e))?;
            found = true;
            break;
        }
    }

    if !found {
        let _ = std::fs::remove_file(&tmp_bin);
        return Err(format!("package/bin/{} not found in downloaded tarball", bin_name));
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp_bin, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("Failed to set executable permissions: {}", e))?;
    }

    let verified_version = query_binary_version(&tmp_bin);
    if let Some(v) = verified_version {
        println!("Verified downloaded binary version: {}", v);
    } else {
        let _ = std::fs::remove_file(&tmp_bin);
        return Err("Downloaded binary failed verification test (-v)".into());
    }

    let old_bin = bin_dir.join(format!("{}.old", bin_name));
    if old_bin.exists() {
        let _ = std::fs::remove_file(&old_bin);
    }

    if target_bin.exists() {
        std::fs::rename(&target_bin, &old_bin)
            .map_err(|e| format!("Failed to backup existing binary: {}", e))?;
    }

    if let Err(e) = std::fs::rename(&tmp_bin, &target_bin) {
        if old_bin.exists() {
            let _ = std::fs::rename(&old_bin, &target_bin);
        }
        return Err(format!("Failed to activate new binary: {}", e));
    }

    let _ = std::fs::remove_file(&old_bin);
    Ok(info.version)
}

pub fn now_timestamp() -> String {
    let now = std::time::SystemTime::now();
    let duration = now.duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    format!("{}.{:03}Z", duration.as_secs(), duration.subsec_millis())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_semver_comparison() {
        assert!(is_newer_version("20.0.51", "20.0.48"));
        assert!(is_newer_version("21.0.0", "20.99.99"));
        assert!(!is_newer_version("20.0.48", "20.0.48"));
        assert!(!is_newer_version("20.0.40", "20.0.48"));
    }

    #[test]
    fn test_platform_package_mapping() {
        let pkg = platform_npm_package().expect("Supported test host platform");
        assert!(pkg.starts_with("@ccusage/ccusage-"));
        let url = platform_registry_url().expect("Registry URL should build");
        assert!(url.starts_with("https://registry.npmjs.org/@ccusage/ccusage-"));
        assert!(url.ends_with("/latest"));
    }

    #[test]
    fn test_engine_status_shape() {
        let status = check_engine_status();
        assert!(!status.install_path.is_empty(), "install_path should be populated");
    }
}
