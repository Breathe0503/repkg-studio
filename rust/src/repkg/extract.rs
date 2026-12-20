use std::fs::{self, File};
use std::io::Cursor;
use std::path::{Component, Path, PathBuf};

use super::convert::{convert_to_image, get_converted_format};
use super::package::{read_package, EntryType, PackageEntry};
use super::tex::{generate_tex_json, read_tex};

#[derive(Debug, Clone)]
pub struct ExtractOptions {
    pub input_path: String,
    pub output_dir: String,
    pub only_exts: Vec<String>,
    pub ignore_exts: Vec<String>,
    pub single_dir: bool,
    pub copy_project: bool,
    pub overwrite: bool,
    pub no_tex_convert: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ExtractResult {
    pub extracted_files: u32,
    pub converted_textures: u32,
    pub skipped_files: u32,
    pub warnings: Vec<String>,
}

fn normalize_exts(exts: &[String]) -> Vec<String> {
    exts.iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .map(|s| if s.starts_with('.') { s } else { format!(".{s}") })
        .collect()
}

fn sanitize_relative_path(raw: &str) -> PathBuf {
    let normalized = raw.replace('\\', "/");
    let mut out = PathBuf::new();
    for comp in Path::new(&normalized).components() {
        if let Component::Normal(seg) = comp {
            out.push(seg);
        }
    }
    out
}

pub fn extract(options: &ExtractOptions) -> Result<ExtractResult, String> {
    let input = Path::new(&options.input_path);
    if !input.exists() {
        return Err(format!("Input file not found: {}", options.input_path));
    }

    let out_dir = Path::new(&options.output_dir);
    fs::create_dir_all(out_dir)
        .map_err(|e| format!("Failed to create output directory '{}': {e}", options.output_dir))?;

    let mut result = ExtractResult::default();
    let ext = input
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match ext.as_str() {
        "pkg" => extract_pkg(input, out_dir, options, &mut result)?,
        "tex" => extract_single_tex(input, out_dir, options, &mut result)?,
        _ => return Err(format!("Unrecognized file extension: .{ext}")),
    }

    Ok(result)
}

fn extract_single_tex(
    input: &Path,
    out_dir: &Path,
    options: &ExtractOptions,
    result: &mut ExtractResult,
) -> Result<(), String> {
    let bytes = fs::read(input).map_err(|e| format!("Failed to read '{}': {e}", input.display()))?;
    let tex = read_tex(Cursor::new(&bytes))?;
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| "Invalid TEX filename".to_string())?;
    let base_path = out_dir.join(stem);
    convert_and_save_tex(&tex, &base_path, options.overwrite, result)?;
    Ok(())
}

fn extract_pkg(
    pkg_path: &Path,
    out_dir: &Path,
    options: &ExtractOptions,
    result: &mut ExtractResult,
) -> Result<(), String> {
    let file = File::open(pkg_path)
        .map_err(|e| format!("Failed to open PKG '{}': {e}", pkg_path.display()))?;
    let package = read_package(file)?;

    let only_exts = normalize_exts(&options.only_exts);
    let ignore_exts = normalize_exts(&options.ignore_exts);

    for entry in &package.entries {
        let lower_path = entry.full_path.to_ascii_lowercase();
        if !ignore_exts.is_empty() && ignore_exts.iter().any(|ext| lower_path.ends_with(ext)) {
            continue;
        }
        if !only_exts.is_empty() && !only_exts.iter().any(|ext| lower_path.ends_with(ext)) {
            continue;
        }
        extract_entry(entry, out_dir, options, result)?;
    }

    if options.copy_project && !options.single_dir {
        copy_project_files(pkg_path, out_dir, options.overwrite, result);
    }

    Ok(())
}

fn extract_entry(
    entry: &PackageEntry,
    out_dir: &Path,
    options: &ExtractOptions,
    result: &mut ExtractResult,
) -> Result<(), String> {
    let base_without_ext = if options.single_dir {
        out_dir.join(entry.name())
    } else {
        let rel_dir = sanitize_relative_path(&entry.directory_path());
        out_dir.join(rel_dir).join(entry.name())
    };

    if let Some(parent) = base_without_ext.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create directory '{}': {e}", parent.display()))?;
    }

    let raw_file_path = PathBuf::from(format!(
        "{}{}",
        base_without_ext.to_string_lossy(),
        entry.extension()
    ));

    if !options.overwrite && raw_file_path.exists() {
        result.skipped_files += 1;
    } else {
        fs::write(&raw_file_path, &entry.bytes)
            .map_err(|e| format!("Failed to write '{}': {e}", raw_file_path.display()))?;
        result.extracted_files += 1;
    }

    if options.no_tex_convert || entry.entry_type != EntryType::Tex {
        return Ok(());
    }

    match read_tex(Cursor::new(&entry.bytes)) {
        Ok(tex) => {
            if let Err(e) = convert_and_save_tex(&tex, &base_without_ext, options.overwrite, result) {
                result
                    .warnings
                    .push(format!("Failed to convert texture '{}': {e}", entry.full_path));
            }
        }
        Err(e) => {
            result
                .warnings
                .push(format!("Failed to read texture '{}': {e}", entry.full_path));
        }
    }

    Ok(())
}

fn convert_and_save_tex(
    tex: &super::tex::Tex,
    base_without_ext: &Path,
    overwrite: bool,
    result: &mut ExtractResult,
) -> Result<(), String> {
    let format = get_converted_format(tex)?;
    let ext = format.file_extension()?;
    let output_path = PathBuf::from(format!("{}.{}", base_without_ext.to_string_lossy(), ext));

    if overwrite || !output_path.exists() {
        let image_result = convert_to_image(tex)?;
        fs::write(&output_path, &image_result.bytes)
            .map_err(|e| format!("Failed to write image '{}': {e}", output_path.display()))?;
        result.converted_textures += 1;
    } else {
        result.skipped_files += 1;
    }

    let json_info = generate_tex_json(tex)?;
    let json_path = PathBuf::from(format!("{}.tex-json", base_without_ext.to_string_lossy()));
    fs::write(&json_path, json_info)
        .map_err(|e| format!("Failed to write '{}': {e}", json_path.display()))?;

    Ok(())
}

fn copy_project_files(pkg_path: &Path, out_dir: &Path, overwrite: bool, result: &mut ExtractResult) {
    let Some(pkg_dir) = pkg_path.parent() else {
        return;
    };

    let mut targets: Vec<String> = vec!["project.json".to_string()];

    let project_json_path = pkg_dir.join("project.json");
    if let Ok(content) = fs::read_to_string(&project_json_path) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(preview) = val.get("preview").and_then(|v| v.as_str()) {
                if !preview.is_empty() {
                    targets.push(preview.to_string());
                }
            }
        }
    }

    let Ok(read_dir) = fs::read_dir(pkg_dir) else {
        return;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if targets.iter().any(|t| t.eq_ignore_ascii_case(file_name)) {
            let dst = out_dir.join(file_name);
            if !overwrite && dst.exists() {
                result.skipped_files += 1;
            } else if let Err(e) = fs::copy(&path, &dst) {
                result
                    .warnings
                    .push(format!("Failed to copy '{}': {e}", path.display()));
            } else {
                result.extracted_files += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn write_sized_str(buf: &mut Vec<u8>, s: &str) {
        buf.extend_from_slice(&(s.len() as i32).to_le_bytes());
        buf.extend_from_slice(s.as_bytes());
    }

    fn build_minimal_tex_rgba(width: i32, height: i32, lz4: bool) -> Vec<u8> {
        let mut raw = Vec::new();
        for _ in 0..(width * height) {
            raw.extend_from_slice(&[255, 0, 128, 255]);
        }
        let payload = if lz4 {
            lz4_flex::block::compress(&raw)
        } else {
            raw.clone()
        };

        let mut buf = Vec::new();
        buf.extend_from_slice(b"TEXV0005\0");
        buf.extend_from_slice(b"TEXI0001\0");
        buf.extend_from_slice(&0i32.to_le_bytes()); // TexFormat::Rgba8888
        buf.extend_from_slice(&0i32.to_le_bytes()); // Flags::None
        buf.extend_from_slice(&width.to_le_bytes());
        buf.extend_from_slice(&height.to_le_bytes());
        buf.extend_from_slice(&width.to_le_bytes());
        buf.extend_from_slice(&height.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());

        buf.extend_from_slice(b"TEXB0003\0");
        buf.extend_from_slice(&1i32.to_le_bytes()); // image_count
        buf.extend_from_slice(&(-1i32).to_le_bytes()); // FreeImageFormat::Unknown
        buf.extend_from_slice(&1i32.to_le_bytes()); // mipmap_count
        buf.extend_from_slice(&width.to_le_bytes());
        buf.extend_from_slice(&height.to_le_bytes());
        buf.extend_from_slice(&(if lz4 { 1i32 } else { 0i32 }).to_le_bytes());
        buf.extend_from_slice(&(raw.len() as i32).to_le_bytes());
        buf.extend_from_slice(&(payload.len() as i32).to_le_bytes());
        buf.extend_from_slice(&payload);
        buf
    }

    fn build_pkg(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut header = Vec::new();
        write_sized_str(&mut header, "PKGV0002");
        header.extend_from_slice(&(entries.len() as i32).to_le_bytes());

        let mut data = Vec::new();
        for (name, bytes) in entries {
            let offset = data.len() as i32;
            let len = bytes.len() as i32;
            write_sized_str(&mut header, name);
            header.extend_from_slice(&offset.to_le_bytes());
            header.extend_from_slice(&len.to_le_bytes());
            data.extend_from_slice(bytes);
        }
        header.extend_from_slice(&data);
        header
    }

    fn temp_test_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("repkg_rust_test_{tag}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn test_extract_pkg_and_convert_lz4_tex_to_png() {
        let dir = temp_test_dir("pkg_lz4");
        let tex_bytes = build_minimal_tex_rgba(4, 4, true);
        let pkg_bytes = build_pkg(&[
            ("materials/sample.tex", &tex_bytes),
            ("scene.json", br#"{"ok":true}"#),
        ]);
        let pkg_path = dir.join("scene.pkg");
        fs::write(&pkg_path, pkg_bytes).unwrap();
        fs::write(dir.join("project.json"), r#"{"title":"Demo","preview":"preview.jpg"}"#).unwrap();
        fs::write(dir.join("preview.jpg"), b"fakejpg").unwrap();

        let out_dir = dir.join("out");
        let res = extract(&ExtractOptions {
            input_path: pkg_path.to_string_lossy().to_string(),
            output_dir: out_dir.to_string_lossy().to_string(),
            only_exts: vec![],
            ignore_exts: vec![],
            single_dir: false,
            copy_project: true,
            overwrite: true,
            no_tex_convert: false,
        })
        .expect("extract should succeed");

        assert!(res.warnings.is_empty(), "warnings: {:?}", res.warnings);
        assert_eq!(res.converted_textures, 1);
        assert!(out_dir.join("materials/sample.png").exists());
        assert!(out_dir.join("materials/sample.tex-json").exists());
        assert!(out_dir.join("scene.json").exists());
        assert!(out_dir.join("project.json").exists());
        assert!(out_dir.join("preview.jpg").exists());

        let png = image::open(out_dir.join("materials/sample.png")).unwrap().to_rgba8();
        assert_eq!(png.dimensions(), (4, 4));
        assert_eq!(png.get_pixel(0, 0).0, [255, 0, 128, 255]);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_extract_only_tex_single_dir() {
        let dir = temp_test_dir("single_dir");
        let tex_bytes = build_minimal_tex_rgba(2, 2, false);
        let pkg_bytes = build_pkg(&[
            ("materials/nested/wall.tex", &tex_bytes),
            ("models/ignore.json", b"{}"),
        ]);
        let pkg_path = dir.join("scene.pkg");
        fs::write(&pkg_path, pkg_bytes).unwrap();

        let out_dir = dir.join("out");
        let res = extract(&ExtractOptions {
            input_path: pkg_path.to_string_lossy().to_string(),
            output_dir: out_dir.to_string_lossy().to_string(),
            only_exts: vec!["tex".to_string()],
            ignore_exts: vec![],
            single_dir: true,
            copy_project: false,
            overwrite: true,
            no_tex_convert: false,
        })
        .expect("extract should succeed");

        assert_eq!(res.converted_textures, 1);
        assert!(out_dir.join("wall.png").exists());
        assert!(!out_dir.join("ignore.json").exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
