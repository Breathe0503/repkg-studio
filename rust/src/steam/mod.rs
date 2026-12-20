use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const WORKSHOP_REL_PATHS: &[&str] = &[
    "SteamLibrary/steamapps/workshop/content/431960",
    "Steam/steamapps/workshop/content/431960",
    "steam/steamapps/workshop/content/431960",
    "Program Files (x86)/Steam/steamapps/workshop/content/431960",
    "Program Files/Steam/steamapps/workshop/content/431960",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcfWorkshopItem {
    pub id: String,
    pub size: u64,
    pub time_updated: i64,
}

/// Cross-platform Steam / Wallpaper Engine workshop directory auto-detection (no `wmic`).
pub fn detect_wallpaper_path() -> Option<String> {
    let candidates = candidate_workshop_paths();
    let mut fallback_empty: Option<PathBuf> = None;

    for candidate in candidates {
        if !candidate.is_dir() {
            continue;
        }
        let has_entries = fs::read_dir(&candidate)
            .ok()
            .and_then(|mut rd| rd.next())
            .is_some();
        if has_entries {
            return Some(candidate.to_string_lossy().to_string());
        }
        if fallback_empty.is_none() {
            fallback_empty = Some(candidate);
        }
    }

    fallback_empty.map(|p| p.to_string_lossy().to_string())
}

fn candidate_workshop_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    #[cfg(target_os = "windows")]
    {
        for drive in b'C'..=b'Z' {
            let root = format!("{}:\\", drive as char);
            let root_path = Path::new(&root);
            if !root_path.exists() {
                continue;
            }
            for rel in WORKSHOP_REL_PATHS {
                paths.push(root_path.join(rel.replace('/', "\\")));
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(home) = std::env::var("HOME") {
            let h = PathBuf::from(home);
            paths.push(h.join(".local/share/Steam/steamapps/workshop/content/431960"));
            paths.push(h.join(".steam/steam/steamapps/workshop/content/431960"));
            paths.push(
                h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/workshop/content/431960"),
            );
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            let h = PathBuf::from(home);
            paths.push(
                h.join("Library/Application Support/Steam/steamapps/workshop/content/431960"),
            );
        }
    }

    paths
}

/// Parses Steam `appworkshop_431960.acf` (Valve KeyValues format) to extract installed workshop item timestamps and sizes.
pub fn parse_acf_file(acf_path: &str) -> Result<HashMap<String, AcfWorkshopItem>, String> {
    let content = fs::read_to_string(acf_path)
        .map_err(|e| format!("Failed to read ACF file '{acf_path}': {e}"))?;
    Ok(parse_acf_str(&content))
}

pub fn parse_acf_str(content: &str) -> HashMap<String, AcfWorkshopItem> {
    let mut items = HashMap::new();
    let mut in_installed = false;
    let mut installed_depth: i32 = 0;
    let mut current_id: Option<String> = None;
    let mut current_size: u64 = 0;
    let mut current_time: i64 = 0;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }

        if !in_installed {
            if let Some(key) = extract_single_quoted(line) {
                if key.eq_ignore_ascii_case("WorkshopItemsInstalled") {
                    in_installed = true;
                    installed_depth = 0;
                }
            }
            continue;
        }

        if line == "{" {
            installed_depth += 1;
            continue;
        }
        if line == "}" {
            installed_depth -= 1;
            if installed_depth == 1 {
                if let Some(id) = current_id.take() {
                    items.insert(
                        id.clone(),
                        AcfWorkshopItem {
                            id,
                            size: current_size,
                            time_updated: current_time,
                        },
                    );
                }
                current_size = 0;
                current_time = 0;
            } else if installed_depth <= 0 {
                break;
            }
            continue;
        }

        if installed_depth == 1 {
            if let Some(id) = extract_single_quoted(line) {
                current_id = Some(id);
                current_size = 0;
                current_time = 0;
            }
        } else if installed_depth == 2 && current_id.is_some() {
            if let Some((k, v)) = extract_key_value_quoted(line) {
                if k.eq_ignore_ascii_case("size") {
                    current_size = v.parse::<u64>().unwrap_or(0);
                } else if k.eq_ignore_ascii_case("timeupdated") {
                    current_time = v.parse::<i64>().unwrap_or(0);
                }
            }
        }
    }

    items
}

fn extract_single_quoted(line: &str) -> Option<String> {
    let mut parts = line.split('"');
    let _before = parts.next()?;
    let first = parts.next()?;
    let after = parts.next()?;
    if after.trim().is_empty() {
        Some(first.to_string())
    } else {
        None
    }
}

fn extract_key_value_quoted(line: &str) -> Option<(String, String)> {
    let mut parts = line.split('"');
    let _before = parts.next()?;
    let key = parts.next()?;
    let _mid = parts.next()?;
    let val = parts.next()?;
    Some((key.to_string(), val.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_acf_str() {
        let sample = r#"
"AppWorkshop"
{
	"appid"		"431960"
	"WorkshopItemsInstalled"
	{
		"123456789"
		{
			"size"		"52428800"
			"timeupdated"		"1700000123"
			"manifest"		"9999"
		}
		"987654321"
		{
			"size"		"1048576"
			"timeupdated"		"1710000456"
		}
	}
	"WorkshopItemDetails"
	{
		"123456789"
		{
			"timeupdated"		"9999999999"
		}
	}
}
"#;
        let map = parse_acf_str(sample);
        assert_eq!(map.len(), 2);
        let item1 = map.get("123456789").unwrap();
        assert_eq!(item1.size, 52428800);
        assert_eq!(item1.time_updated, 1700000123);
        let item2 = map.get("987654321").unwrap();
        assert_eq!(item2.size, 1048576);
        assert_eq!(item2.time_updated, 1710000456);
    }
}
