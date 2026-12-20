use std::io::{Read, Seek, SeekFrom};

pub struct BinReader<R> {
    inner: R,
    len: u64,
}

impl<R: Read + Seek> BinReader<R> {
    pub fn new(mut inner: R) -> Result<Self, String> {
        let pos = inner.stream_position().map_err(|e| e.to_string())?;
        let len = inner.seek(SeekFrom::End(0)).map_err(|e| e.to_string())?;
        inner.seek(SeekFrom::Start(pos)).map_err(|e| e.to_string())?;
        Ok(Self { inner, len })
    }

    pub fn position(&mut self) -> Result<u64, String> {
        self.inner.stream_position().map_err(|e| e.to_string())
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn seek(&mut self, pos: SeekFrom) -> Result<u64, String> {
        self.inner.seek(pos).map_err(|e| e.to_string())
    }

    pub fn read_i32(&mut self) -> Result<i32, String> {
        let mut buf = [0u8; 4];
        self.inner
            .read_exact(&mut buf)
            .map_err(|e| format!("Failed to read i32: {e}"))?;
        Ok(i32::from_le_bytes(buf))
    }

    pub fn read_u32(&mut self) -> Result<u32, String> {
        let mut buf = [0u8; 4];
        self.inner
            .read_exact(&mut buf)
            .map_err(|e| format!("Failed to read u32: {e}"))?;
        Ok(u32::from_le_bytes(buf))
    }

    pub fn read_f32(&mut self) -> Result<f32, String> {
        let mut buf = [0u8; 4];
        self.inner
            .read_exact(&mut buf)
            .map_err(|e| format!("Failed to read f32: {e}"))?;
        Ok(f32::from_le_bytes(buf))
    }

    pub fn read_bytes(&mut self, count: usize) -> Result<Vec<u8>, String> {
        let mut buf = vec![0u8; count];
        self.inner
            .read_exact(&mut buf)
            .map_err(|e| format!("Failed to read {count} bytes: {e}"))?;
        Ok(buf)
    }

    /// Reads a null-terminated UTF-8 string up to `max_len` bytes (if `Some`).
    pub fn read_n_string(&mut self, max_len: Option<usize>) -> Result<String, String> {
        let mut bytes = Vec::with_capacity(max_len.unwrap_or(16));
        let mut b = [0u8; 1];
        loop {
            self.inner
                .read_exact(&mut b)
                .map_err(|e| format!("Failed to read null-terminated string: {e}"))?;
            if b[0] == 0 {
                break;
            }
            bytes.push(b[0]);
            if let Some(limit) = max_len {
                if bytes.len() >= limit {
                    break;
                }
            }
        }
        String::from_utf8(bytes).map_err(|e| format!("Invalid UTF-8 in string: {e}"))
    }

    /// Reads an i32-length-prefixed UTF-8 string (clamped to `max_len` if `Some`).
    pub fn read_string_i32_size(&mut self, max_len: Option<usize>) -> Result<String, String> {
        let mut size = self.read_i32()?;
        if size < 0 {
            return Err("String size cannot be negative".to_string());
        }
        if let Some(limit) = max_len {
            size = size.min(limit as i32);
        }
        let bytes = self.read_bytes(size as usize)?;
        String::from_utf8(bytes).map_err(|e| format!("Invalid UTF-8 in sized string: {e}"))
    }
}
