use std::fs::{self, File};
use std::io::{Cursor, SeekFrom};
use std::path::{Component, Path, PathBuf};

use super::convert::{convert_to_image, get_converted_format};
use super::extract::ExtractResult;
use super::package::{read_package, EntryType};
use super::reader::BinReader;
use super::tex::{generate_tex_json, read_tex};

#[derive(Debug, Clone)]
pub struct PkgEntryInfo {
    pub full_path: String,
    pub directory: String,
    pub name: String,
    pub extension: String,
    pub offset: i32,
    pub length: i32,
    pub is_tex: bool,
}

#[derive(Debug, Clone)]
pub struct PkgInspectInfo {
    pub magic: String,
    pub header_size: usize,
    pub entries: Vec<PkgEntryInfo>,
}

#[derive(Debug, Clone)]
pub struct TexPreviewResult {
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

/// Reads only the PKG header & entry table without loading entry payloads into memory.
pub fn inspect_pkg(pkg_path: &str) -> Result<PkgInspectInfo, String> {
    let file =
        File::open(pkg_path).map_err(|e| format!("Failed to open PKG '{pkg_path}': {e}"))?;
    let mut br = BinReader::new(file)?;
    let package_start = br.position()?;
    let magic = br.read_string_i32_size(Some(32))?;
    if !magic.starts_with("PKGV") {
        return Err(format!("Unknown PKG magic: {magic}"));
    }

    let entry_count = br.read_i32()?;
    if entry_count < 0 {
        return Err(format!("Invalid PKG entry count: {entry_count}"));
    }

    let mut entries = Vec::with_capacity(entry_count as usize);
    for _ in 0..entry_count {
        let full_path = br.read_string_i32_size(Some(255))?;
        let offset = br.read_i32()?;
        let length = br.read_i32()?;
        let normalized = full_path.replace('\\', "/");
        let (directory, file_name) = match normalized.rfind('/') {
            Some(idx) => (normalized[..idx].to_string(), &normalized[idx + 1..]),
            None => (String::new(), normalized.as_str()),
        };
        let name = Path::new(file_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(file_name)
            .to_string();
        let extension = match Path::new(file_name).extension().and_then(|s| s.to_str()) {
            Some(ext) if !ext.is_empty() => format!(".{ext}"),
            _ => String::new(),
        };
        let is_tex = extension.eq_ignore_ascii_case(".tex");
        entries.push(PkgEntryInfo {
            full_path,
            directory,
            name,
            extension,
            offset,
            length,
            is_tex,
        });
    }

    let data_start = br.position()?;
    Ok(PkgInspectInfo {
        magic,
        header_size: (data_start - package_start) as usize,
        entries,
    })
}

/// Reads a single entry's raw bytes from a PKG file by `entry_path`.
pub fn read_pkg_entry_bytes(pkg_path: &str, entry_path: &str) -> Result<Vec<u8>, String> {
    let info = inspect_pkg(pkg_path)?;
    let normalized_target = entry_path.replace('\\', "/");
    let entry = info
        .entries
        .iter()
        .find(|e| e.full_path.replace('\\', "/").eq_ignore_ascii_case(&normalized_target))
        .ok_or_else(|| format!("Entry '{entry_path}' not found in '{pkg_path}'"))?;

    let file =
        File::open(pkg_path).map_err(|e| format!("Failed to open PKG '{pkg_path}': {e}"))?;
    let mut br = BinReader::new(file)?;
    let abs_offset = (info.header_size as u64)
        .checked_add(entry.offset.max(0) as u64)
        .ok_or_else(|| "PKG entry offset overflow".to_string())?;
    br.seek(SeekFrom::Start(abs_offset))?;
    br.read_bytes(entry.length.max(0) as usize)
}

/// Decodes a `.tex` file (standalone or inside a `.pkg`) in memory for interactive preview.
pub fn decode_tex_preview(
    pkg_path: Option<&str>,
    entry_path: Option<&str>,
    tex_file_path: Option<&str>,
) -> Result<TexPreviewResult, String> {
    let raw_bytes = match (pkg_path, entry_path, tex_file_path) {
        (Some(pkg), Some(entry), _) => read_pkg_entry_bytes(pkg, entry)?,
        (_, _, Some(tex_file)) => fs::read(tex_file)
            .map_err(|e| format!("Failed to read TEX '{tex_file}': {e}"))?,
        _ => {
            return Err(
                "Either (pkg_path + entry_path) or tex_file_path must be provided".to_string(),
            )
        }
    };

    let tex = read_tex(Cursor::new(&raw_bytes))?;
    let tex_json = generate_tex_json(&tex)?;
    let mipmap_count = tex
        .first_image()
        .map(|i| i.mipmaps.len() as u32)
        .unwrap_or(0);
    let converted = convert_to_image(&tex)?;
    let extension = converted.format.file_extension()?.to_string();

    Ok(TexPreviewResult {
        preview_bytes: converted.bytes,
        extension,
        image_width: tex.header.image_width,
        image_height: tex.header.image_height,
        texture_width: tex.header.texture_width,
        texture_height: tex.header.texture_height,
        format: tex.header.format.as_lower_str().to_string(),
        mipmap_count,
        is_gif: tex.is_gif(),
        is_video: tex.is_video_texture(),
        tex_json,
    })
}

/// Extracts a specific list of entries from a PKG file.
pub fn extract_pkg_entries(
    pkg_path: &str,
    entry_paths: &[String],
    output_dir: &str,
    single_dir: bool,
    overwrite: bool,
    no_tex_convert: bool,
) -> Result<ExtractResult, String> {
    let file =
        File::open(pkg_path).map_err(|e| format!("Failed to open PKG '{pkg_path}': {e}"))?;
    let package = read_package(file)?;
    let out_dir = Path::new(output_dir);
    fs::create_dir_all(out_dir)
        .map_err(|e| format!("Failed to create output directory '{output_dir}': {e}"))?;

    let targets: Vec<String> = entry_paths
        .iter()
        .map(|p| p.replace('\\', "/").to_ascii_lowercase())
        .collect();

    let mut result = ExtractResult::default();
    for entry in &package.entries {
        let norm = entry.full_path.replace('\\', "/").to_ascii_lowercase();
        if !targets.is_empty() && !targets.contains(&norm) {
            continue;
        }

        let base_without_ext = if single_dir {
            out_dir.join(entry.name())
        } else {
            let mut rel = PathBuf::new();
            for comp in Path::new(&entry.directory_path().replace('\\', "/")).components() {
                if let Component::Normal(seg) = comp {
                    rel.push(seg);
                }
            }
            out_dir.join(rel).join(entry.name())
        };

        if let Some(parent) = base_without_ext.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {e}"))?;
        }

        let raw_path = PathBuf::from(format!(
            "{}{}",
            base_without_ext.to_string_lossy(),
            entry.extension()
        ));
        if overwrite || !raw_path.exists() {
            fs::write(&raw_path, &entry.bytes)
                .map_err(|e| format!("Failed to write '{}': {e}", raw_path.display()))?;
            result.extracted_files += 1;
        } else {
            result.skipped_files += 1;
        }

        if !no_tex_convert && entry.entry_type == EntryType::Tex {
            match read_tex(Cursor::new(&entry.bytes)) {
                Ok(tex) => {
                    if let Ok(fmt) = get_converted_format(&tex) {
                        if let Ok(ext) = fmt.file_extension() {
                            let img_path = PathBuf::from(format!(
                                "{}.{}",
                                base_without_ext.to_string_lossy(),
                                ext
                            ));
                            if overwrite || !img_path.exists() {
                                match convert_to_image(&tex) {
                                    Ok(img) => {
                                        if let Err(e) = fs::write(&img_path, &img.bytes) {
                                            result.warnings.push(format!(
                                                "Write failed '{}': {e}",
                                                img_path.display()
                                            ));
                                        } else {
                                            result.converted_textures += 1;
                                        }
                                    }
                                    Err(e) => result.warnings.push(format!(
                                        "Convert failed '{}': {e}",
                                        entry.full_path
                                    )),
                                }
                            } else {
                                result.skipped_files += 1;
                            }
                        }
                    }
                    if let Ok(json_str) = generate_tex_json(&tex) {
                        let json_path = PathBuf::from(format!(
                            "{}.tex-json",
                            base_without_ext.to_string_lossy()
                        ));
                        let _ = fs::write(json_path, json_str);
                    }
                }
                Err(e) => result
                    .warnings
                    .push(format!("Read TEX failed '{}': {e}", entry.full_path)),
            }
        }
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn write_sized_str(buf: &mut Vec<u8>, s: &str) {
        buf.extend_from_slice(&(s.len() as i32).to_le_bytes());
        buf.extend_from_slice(s.as_bytes());
    }

    fn build_tex_rgba(width: i32, height: i32) -> Vec<u8> {
        let mut raw = Vec::new();
        for _ in 0..(width * height) {
            raw.extend_from_slice(&[10, 200, 100, 255]);
        }
        let mut buf = Vec::new();
        buf.extend_from_slice(b"TEXV0005\0");
        buf.extend_from_slice(b"TEXI0001\0");
        buf.extend_from_slice(&0i32.to_le_bytes());
        buf.extend_from_slice(&0i32.to_le_bytes());
        buf.extend_from_slice(&width.to_le_bytes());
        buf.extend_from_slice(&height.to_le_bytes());
        buf.extend_from_slice(&width.to_le_bytes());
        buf.extend_from_slice(&height.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(b"TEXB0003\0");
        buf.extend_from_slice(&1i32.to_le_bytes());
        buf.extend_from_slice(&(-1i32).to_le_bytes());
        buf.extend_from_slice(&1i32.to_le_bytes());
        buf.extend_from_slice(&width.to_le_bytes());
        buf.extend_from_slice(&height.to_le_bytes());
        buf.extend_from_slice(&0i32.to_le_bytes());
        buf.extend_from_slice(&(raw.len() as i32).to_le_bytes());
        buf.extend_from_slice(&(raw.len() as i32).to_le_bytes());
        buf.extend_from_slice(&raw);
        buf
    }

    #[test]
    fn test_inspect_and_preview_in_memory() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("repkg_inspect_test_{nanos}"));
        fs::create_dir_all(&dir).unwrap();

        let tex_bytes = build_tex_rgba(4, 2);
        let mut pkg = Vec::new();
        write_sized_str(&mut pkg, "PKGV0002");
        pkg.extend_from_slice(&1i32.to_le_bytes());
        write_sized_str(&mut pkg, "materials/bg.tex");
        pkg.extend_from_slice(&0i32.to_le_bytes());
        pkg.extend_from_slice(&(tex_bytes.len() as i32).to_le_bytes());
        pkg.extend_from_slice(&tex_bytes);

        let pkg_path = dir.join("scene.pkg");
        fs::write(&pkg_path, pkg).unwrap();

        let inspect = inspect_pkg(pkg_path.to_str().unwrap()).unwrap();
        assert_eq!(inspect.entries.len(), 1);
        assert!(inspect.entries[0].is_tex);
        assert_eq!(inspect.entries[0].name, "bg");

        let preview = decode_tex_preview(
            Some(pkg_path.to_str().unwrap()),
            Some("materials/bg.tex"),
            None,
        )
        .unwrap();
        assert_eq!(preview.extension, "png");
        assert_eq!(preview.image_width, 4);
        assert_eq!(preview.image_height, 2);
        assert!(!preview.preview_bytes.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }
}
