use crate::scanner;
use crate::steam;

#[derive(Debug, Clone)]
pub struct WallpaperScanItem {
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

#[flutter_rust_bridge::frb]
pub async fn detect_wallpaper_path_rust() -> Option<String> {
    tokio::task::spawn_blocking(steam::detect_wallpaper_path)
        .await
        .ok()
        .flatten()
}

#[flutter_rust_bridge::frb]
pub async fn scan_wallpapers_rust(
    wallpaper_dir: String,
    acf_path: Option<String>,
) -> Result<Vec<WallpaperScanItem>, String> {
    tokio::task::spawn_blocking(move || {
        let items = scanner::scan_wallpapers(&wallpaper_dir, acf_path.as_deref())?;
        Ok(items
            .into_iter()
            .map(|w| WallpaperScanItem {
                id: w.id,
                title: w.title,
                wallpaper_type: w.wallpaper_type,
                content_rating: w.content_rating,
                description: w.description,
                tags: w.tags,
                folder_path: w.folder_path,
                preview_path: w.preview_path,
                target_path: w.target_path,
                size_bytes: w.size_bytes,
                modified_timestamp: w.modified_timestamp,
                updated_timestamp: w.updated_timestamp,
            })
            .collect())
    })
    .await
    .map_err(|e| format!("Scanner task join error: {e}"))?
}
