use crate::repkg;
use crate::repkg::extract::{extract, ExtractOptions};
use crate::repkg::inspect;

#[derive(Debug, Clone)]
pub struct RepkgExtractResult {
    pub extracted_files: u32,
    pub converted_textures: u32,
    pub skipped_files: u32,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct RepkgPkgEntry {
    pub full_path: String,
    pub directory: String,
    pub name: String,
    pub extension: String,
    pub offset: i32,
    pub length: i32,
    pub is_tex: bool,
}

#[derive(Debug, Clone)]
pub struct RepkgPkgInspect {
    pub magic: String,
    pub entries: Vec<RepkgPkgEntry>,
}

#[derive(Debug, Clone)]
pub struct RepkgTexPreview {
    pub preview_bytes: Vec<u8>,
    pub extension: String,
    pub image_width: i32,
    pub image_height: i32,
    pub texture_width: i32,
    pub texture_height: i32,
    pub format: String,
    pub mipmap_count: u32,
    pub is_gif: bool,
    pub is_video: bool,
    pub tex_json: String,
}

#[flutter_rust_bridge::frb(sync)]
pub fn repkg_version() -> String {
    repkg::ENGINE_VERSION.to_string()
}

#[flutter_rust_bridge::frb]
pub async fn repkg_extract(
    input_path: String,
    output_dir: String,
    only_exts: Vec<String>,
    ignore_exts: Vec<String>,
    single_dir: bool,
    copy_project: bool,
    overwrite: bool,
    no_tex_convert: bool,
) -> Result<RepkgExtractResult, String> {
    let options = ExtractOptions {
        input_path,
        output_dir,
        only_exts,
        ignore_exts,
        single_dir,
        copy_project,
        overwrite,
        no_tex_convert,
    };

    tokio::task::spawn_blocking(move || {
        let res = extract(&options)?;
        Ok(RepkgExtractResult {
            extracted_files: res.extracted_files,
            converted_textures: res.converted_textures,
            skipped_files: res.skipped_files,
            warnings: res.warnings,
        })
    })
    .await
    .map_err(|e| format!("RePKG task join error: {e}"))?
}

#[flutter_rust_bridge::frb]
pub async fn repkg_inspect_pkg(pkg_path: String) -> Result<RepkgPkgInspect, String> {
    tokio::task::spawn_blocking(move || {
        let info = inspect::inspect_pkg(&pkg_path)?;
        Ok(RepkgPkgInspect {
            magic: info.magic,
            entries: info
                .entries
                .into_iter()
                .map(|e| RepkgPkgEntry {
                    full_path: e.full_path,
                    directory: e.directory,
                    name: e.name,
                    extension: e.extension,
                    offset: e.offset,
                    length: e.length,
                    is_tex: e.is_tex,
                })
                .collect(),
        })
    })
    .await
    .map_err(|e| format!("Inspect PKG task join error: {e}"))?
}

#[flutter_rust_bridge::frb]
pub async fn repkg_decode_tex_preview(
    pkg_path: Option<String>,
    entry_path: Option<String>,
    tex_file_path: Option<String>,
) -> Result<RepkgTexPreview, String> {
    tokio::task::spawn_blocking(move || {
        let res = inspect::decode_tex_preview(
            pkg_path.as_deref(),
            entry_path.as_deref(),
            tex_file_path.as_deref(),
        )?;
        Ok(RepkgTexPreview {
            preview_bytes: res.preview_bytes,
            extension: res.extension,
            image_width: res.image_width,
            image_height: res.image_height,
            texture_width: res.texture_width,
            texture_height: res.texture_height,
            format: res.format,
            mipmap_count: res.mipmap_count,
            is_gif: res.is_gif,
            is_video: res.is_video,
            tex_json: res.tex_json,
        })
    })
    .await
    .map_err(|e| format!("Decode TEX preview task join error: {e}"))?
}

#[flutter_rust_bridge::frb]
pub async fn repkg_extract_entries(
    pkg_path: String,
    entry_paths: Vec<String>,
    output_dir: String,
    single_dir: bool,
    overwrite: bool,
    no_tex_convert: bool,
) -> Result<RepkgExtractResult, String> {
    tokio::task::spawn_blocking(move || {
        let res = inspect::extract_pkg_entries(
            &pkg_path,
            &entry_paths,
            &output_dir,
            single_dir,
            overwrite,
            no_tex_convert,
        )?;
        Ok(RepkgExtractResult {
            extracted_files: res.extracted_files,
            converted_textures: res.converted_textures,
            skipped_files: res.skipped_files,
            warnings: res.warnings,
        })
    })
    .await
    .map_err(|e| format!("Extract entries task join error: {e}"))?
}
