use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use rayon::prelude::*;
use serde_json::Value;

use crate::steam::{parse_acf_file, AcfWorkshopItem};

#[derive(Debug, Clone)]
pub struct ScannedWallpaper {
    pub id: String,
    pub title: String,
    pub wallpaper_type: String,
    pub content_rating: String,
    pub description: String,
    pub tags: Vec<String>,
    pub folder_path: String,
    pub preview_path: String,
    pub target_path: String,
    pub size_bytes: u64,
    pub modified_timestamp: i64,
    pub updated_timestamp: i64,
}

/// Scans a Wallpaper Engine workshop directory in parallel using `rayon`.
pub fn scan_wallpapers(
    wallpaper_dir: &str,
    acf_path: Option<&str>,
) -> Result<Vec<ScannedWallpaper>, String> {
    let root = Path::new(wallpaper_dir);
    if !root.is_dir() {
        return Err(format!("Wallpaper directory does not exist: {wallpaper_dir}"));
    }

    let acf_map: HashMap<String, AcfWorkshopItem> = match acf_path {
        Some(p) if !p.is_empty() && Path::new(p).is_file() => {
            parse_acf_file(p).unwrap_or_default()
        }
        _ => HashMap::new(),
    };

    let subdirs: Vec<_> = fs::read_dir(root)
        .map_err(|e| format!("Failed to read wallpaper directory: {e}"))?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();

    let mut wallpapers: Vec<ScannedWallpaper> = subdirs
        .par_iter()
        .filter_map(|dir| scan_single_wallpaper(dir, &acf_map))
        .collect();

    wallpapers.sort_by(|a, b| b.modified_timestamp.cmp(&a.modified_timestamp));
    Ok(wallpapers)
}

fn scan_single_wallpaper(
    dir: &Path,
    acf_map: &HashMap<String, AcfWorkshopItem>,
) -> Option<ScannedWallpaper> {
    let project_json = dir.join("project.json");
    if !project_json.is_file() {
        return None;
    }

    let raw_bytes = fs::read(&project_json).ok()?;
    let text = String::from_utf8_lossy(&raw_bytes);
    let cleaned = text.trim_start_matches('\u{feff}');
    let json: Value = serde_json::from_str(cleaned).ok()?;

    let id = dir.file_name()?.to_string_lossy().to_string();
    let title = json
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or(&id)
        .to_string();
    let wallpaper_type = json
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_ascii_lowercase();
    let content_rating = json
        .get("contentrating")
        .and_then(|v| v.as_str())
        .unwrap_or("Everyone")
        .to_string();
    let description = json
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let tags = json
        .get("tags")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();

    let preview_name = json
        .get("preview")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let preview_path = if !preview_name.is_empty() {
        let p = dir.join(preview_name);
        if p.exists() {
            p.to_string_lossy().to_string()
        } else {
            String::new()
        }
    } else {
        String::new()
    };

    let file_field = json.get("file").and_then(|v| v.as_str()).unwrap_or("");
    let target_path = resolve_target_path(dir, &wallpaper_type, file_field);

    let modified_timestamp = fs::metadata(&project_json)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);

    let (size_bytes, updated_timestamp) = if let Some(acf) = acf_map.get(&id) {
        let size = if acf.size > 0 {
            acf.size
        } else {
            compute_path_size(Path::new(&target_path))
        };
        (size, acf.time_updated)
    } else {
        (compute_path_size(Path::new(&target_path)), modified_timestamp)
    };

    Some(ScannedWallpaper {
        id,
        title,
        wallpaper_type,
        content_rating,
        description,
        tags,
        folder_path: dir.to_string_lossy().to_string(),
        preview_path,
        target_path,
        size_bytes,
        modified_timestamp,
        updated_timestamp,
    })
}

fn resolve_target_path(dir: &Path, wallpaper_type: &str, file_field: &str) -> String {
    if wallpaper_type == "scene" {
        let scene_pkg = dir.join("scene.pkg");
        if scene_pkg.is_file() {
            return scene_pkg.to_string_lossy().to_string();
        }
        if let Ok(rd) = fs::read_dir(dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("pkg"))
                    .unwrap_or(false)
                {
                    return p.to_string_lossy().to_string();
                }
            }
        }
    }

    if !file_field.is_empty() {
        let candidate = dir.join(file_field);
        if candidate.exists() {
            return candidate.to_string_lossy().to_string();
        }
    }

    dir.to_string_lossy().to_string()
}

fn compute_path_size(path: &Path) -> u64 {
    if path.is_file() {
        return fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    }
    if path.is_dir() {
        let mut total = 0u64;
        if let Ok(rd) = fs::read_dir(path) {
            for entry in rd.flatten() {
                total = total.saturating_add(compute_path_size(&entry.path()));
            }
        }
        return total;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    #[test]
    fn test_scan_wallpapers_parallel() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("repkg_scan_test_{nanos}"));
        let wp_dir = root.join("10001");
        fs::create_dir_all(&wp_dir).unwrap();
        fs::write(
            wp_dir.join("project.json"),
            r#"{"title":"Cyber City","type":"scene","file":"scene.json","preview":"preview.jpg","contentrating":"Everyone","tags":["Sci-Fi"]}"#,
        )
        .unwrap();
        fs::write(wp_dir.join("scene.pkg"), b"PKGV0002test").unwrap();
        fs::write(wp_dir.join("preview.jpg"), b"jpgdata").unwrap();

        let results = scan_wallpapers(root.to_str().unwrap(), None).unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "10001");
        assert_eq!(results[0].title, "Cyber City");
        assert_eq!(results[0].wallpaper_type, "scene");
        assert!(results[0].target_path.ends_with("scene.pkg"));
        assert_eq!(results[0].size_bytes, 12);

        let _ = fs::remove_dir_all(&root);
    }
}
