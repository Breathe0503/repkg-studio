use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use super::reader::BinReader;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryType {
    Binary,
    Tex,
}

#[derive(Debug, Clone)]
pub struct PackageEntry {
    pub full_path: String,
    pub offset: i32,
    pub length: i32,
    pub entry_type: EntryType,
    pub bytes: Vec<u8>,
}

impl PackageEntry {
    /// Entry directory relative path (without filename), normalized with `/` separators.
    pub fn directory_path(&self) -> String {
        let normalized = self.full_path.replace('\\', "/");
        match normalized.rfind('/') {
            Some(idx) => normalized[..idx].to_string(),
            None => String::new(),
        }
    }

    /// Entry filename without extension.
    pub fn name(&self) -> String {
        let normalized = self.full_path.replace('\\', "/");
        let file_name = match normalized.rfind('/') {
            Some(idx) => &normalized[idx + 1..],
            None => &normalized,
        };
        Path::new(file_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or(file_name)
            .to_string()
    }

    /// Entry extension including leading `.` (or empty string if none).
    pub fn extension(&self) -> String {
        let normalized = self.full_path.replace('\\', "/");
        let file_name = match normalized.rfind('/') {
            Some(idx) => &normalized[idx + 1..],
            None => &normalized,
        };
        match Path::new(file_name).extension().and_then(|s| s.to_str()) {
            Some(ext) if !ext.is_empty() => format!(".{ext}"),
            _ => String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Package {
    pub magic: String,
    pub header_size: usize,
    pub entries: Vec<PackageEntry>,
}

fn entry_type_from_filename(full_path: &str) -> EntryType {
    if full_path.to_ascii_lowercase().ends_with(".tex") {
        EntryType::Tex
    } else {
        EntryType::Binary
    }
}

pub fn read_package<R: Read + Seek>(reader: R) -> Result<Package, String> {
    let mut br = BinReader::new(reader)?;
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
        if offset < 0 || length < 0 {
            return Err(format!(
                "Invalid PKG entry bounds for {full_path}: offset={offset}, length={length}"
            ));
        }
        let entry_type = entry_type_from_filename(&full_path);
        entries.push(PackageEntry {
            full_path,
            offset,
            length,
            entry_type,
            bytes: Vec::new(),
        });
    }

    let data_start = br.position()?;
    let header_size = (data_start - package_start) as usize;

    for entry in &mut entries {
        let abs_offset = data_start
            .checked_add(entry.offset as u64)
            .ok_or_else(|| "PKG entry offset overflow".to_string())?;
        let end_offset = abs_offset
            .checked_add(entry.length as u64)
            .ok_or_else(|| "PKG entry length overflow".to_string())?;
        if end_offset > br.len() {
            return Err(format!(
                "PKG entry '{}' exceeds stream length ({} > {})",
                entry.full_path,
                end_offset,
                br.len()
            ));
        }
        br.seek(SeekFrom::Start(abs_offset))?;
        entry.bytes = br.read_bytes(entry.length as usize)?;
    }

    Ok(Package {
        magic,
        header_size,
        entries,
    })
}
