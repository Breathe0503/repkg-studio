use std::io::Cursor;

use image::codecs::gif::{GifEncoder, Repeat};
use image::codecs::png::PngEncoder;
use image::imageops;
use image::{Delay, Frame, ImageEncoder, RgbaImage};

use super::tex::{FreeImageFormat, MipmapFormat, Tex};

pub struct ImageResult {
    pub bytes: Vec<u8>,
    pub format: MipmapFormat,
}

pub fn get_converted_format(tex: &Tex) -> Result<MipmapFormat, String> {
    if tex.is_gif() {
        return Ok(MipmapFormat::Image(FreeImageFormat::Gif));
    }
    if tex.is_video_texture() {
        return Ok(MipmapFormat::Image(FreeImageFormat::Mp4));
    }
    let mipmap = tex
        .first_image()
        .and_then(|img| img.first_mipmap())
        .ok_or_else(|| "TEX has no mipmaps".to_string())?;

    if mipmap.format.is_compressed() {
        return Err("Raw mipmap format must be uncompressed".to_string());
    }
    if mipmap.format.is_raw() {
        Ok(MipmapFormat::Image(FreeImageFormat::Png))
    } else {
        Ok(mipmap.format)
    }
}

pub fn convert_to_image(tex: &Tex) -> Result<ImageResult, String> {
    if tex.is_gif() {
        return convert_to_gif(tex);
    }

    let source_mipmap = tex
        .first_image()
        .and_then(|img| img.first_mipmap())
        .ok_or_else(|| "TEX has no mipmaps".to_string())?;

    if tex.is_video_texture() {
        if source_mipmap.bytes.len() < 12 {
            return Err("Expected mp4 magic header".to_string());
        }
        let magic = std::str::from_utf8(&source_mipmap.bytes[4..12]).unwrap_or("");
        if !magic.eq_ignore_ascii_case("ftypisom")
            && !magic.eq_ignore_ascii_case("ftypmsnv")
            && !magic.eq_ignore_ascii_case("ftypmp42")
        {
            return Err(format!("Expected mp4 magic header, got '{magic}'"));
        }
        return Ok(ImageResult {
            bytes: source_mipmap.bytes.clone(),
            format: MipmapFormat::Image(FreeImageFormat::Mp4),
        });
    }

    let format = source_mipmap.format;
    if format.is_compressed() {
        return Err("Raw mipmap format must be uncompressed".to_string());
    }

    if format.is_raw() {
        let mut rgba_img = rgba_from_raw(
            format,
            &source_mipmap.bytes,
            source_mipmap.width,
            source_mipmap.height,
        )?;

        let target_w = tex.header.image_width.max(0) as u32;
        let target_h = tex.header.image_height.max(0) as u32;
        if (source_mipmap.width as u32 != target_w || source_mipmap.height as u32 != target_h)
            && target_w > 0
            && target_h > 0
        {
            let crop_w = target_w.min(rgba_img.width());
            let crop_h = target_h.min(rgba_img.height());
            rgba_img = imageops::crop_imm(&rgba_img, 0, 0, crop_w, crop_h).to_image();
        }

        let mut png_bytes = Vec::new();
        let encoder = PngEncoder::new(Cursor::new(&mut png_bytes));
        encoder
            .write_image(
                rgba_img.as_raw(),
                rgba_img.width(),
                rgba_img.height(),
                image::ExtendedColorType::Rgba8,
            )
            .map_err(|e| format!("PNG encoding failed: {e}"))?;

        return Ok(ImageResult {
            bytes: png_bytes,
            format: MipmapFormat::Image(FreeImageFormat::Png),
        });
    }

    Ok(ImageResult {
        bytes: source_mipmap.bytes.clone(),
        format,
    })
}

fn convert_to_gif(tex: &Tex) -> Result<ImageResult, String> {
    let first_mipmap = tex
        .first_image()
        .and_then(|img| img.first_mipmap())
        .ok_or_else(|| "Animated TEX has no mipmaps".to_string())?;
    let frame_format = first_mipmap.format;

    if !frame_format.is_raw() {
        return Err("Only raw mipmap formats are supported while converting gif".to_string());
    }

    let frame_container = tex
        .frame_info_container
        .as_ref()
        .ok_or_else(|| "Animated TEX missing frame info container".to_string())?;

    let mut sequence_images = Vec::with_capacity(tex.images_container.images.len());
    for img in &tex.images_container.images {
        let mipmap = img
            .first_mipmap()
            .ok_or_else(|| "Animated TEX image missing mipmap".to_string())?;
        sequence_images.push(rgba_from_raw(
            frame_format,
            &mipmap.bytes,
            mipmap.width,
            mipmap.height,
        )?);
    }

    let mut gif_bytes = Vec::new();
    {
        let mut encoder = GifEncoder::new(&mut gif_bytes);
        encoder
            .set_repeat(Repeat::Infinite)
            .map_err(|e| format!("Failed to set GIF repeat: {e}"))?;

        for frame_info in &frame_container.frames {
            let src = sequence_images
                .get(frame_info.image_id as usize)
                .ok_or_else(|| format!("Invalid GIF frame image_id: {}", frame_info.image_id))?;

            let width = if frame_info.width != 0.0 {
                frame_info.width
            } else {
                frame_info.height_x
            };
            let height = if frame_info.height != 0.0 {
                frame_info.height
            } else {
                frame_info.width_y
            };
            let x = frame_info.x.min(frame_info.x + width).max(0.0) as u32;
            let y = frame_info.y.min(frame_info.y + height).max(0.0) as u32;
            let abs_w = (width.abs() as u32).min(src.width().saturating_sub(x));
            let abs_h = (height.abs() as u32).min(src.height().saturating_sub(y));
            if abs_w == 0 || abs_h == 0 {
                continue;
            }

            let cropped = imageops::crop_imm(src, x, y, abs_w, abs_h).to_image();

            let sign_h = if height > 0.0 {
                1.0f64
            } else if height < 0.0 {
                -1.0f64
            } else {
                0.0f64
            };
            let sign_w = if width > 0.0 {
                1.0f64
            } else if width < 0.0 {
                -1.0f64
            } else {
                0.0f64
            };
            let rotation_rad = -(sign_h.atan2(sign_w) - std::f64::consts::FRAC_PI_4);
            let deg = (rotation_rad * 180.0 / std::f64::consts::PI).round() as i32;
            let norm_deg = ((deg % 360) + 360) % 360;

            let rotated = match norm_deg {
                90 => imageops::rotate90(&cropped),
                180 => imageops::rotate180(&cropped),
                270 => imageops::rotate270(&cropped),
                _ => cropped,
            };

            let delay_cs = (frame_info.frametime * 100.0).round().max(1.0) as u32;
            let delay = Delay::from_numer_denom_ms(delay_cs * 10, 1);
            let frame = Frame::from_parts(rotated, 0, 0, delay);
            encoder
                .encode_frame(frame)
                .map_err(|e| format!("Failed to encode GIF frame: {e}"))?;
        }
    }

    Ok(ImageResult {
        bytes: gif_bytes,
        format: MipmapFormat::Image(FreeImageFormat::Gif),
    })
}

fn rgba_from_raw(
    format: MipmapFormat,
    bytes: &[u8],
    width: i32,
    height: i32,
) -> Result<RgbaImage, String> {
    if width <= 0 || height <= 0 {
        return Err(format!("Invalid texture dimensions: {width}x{height}"));
    }
    let w = width as u32;
    let h = height as u32;
    let pixel_count = (w as usize) * (h as usize);

    match format {
        MipmapFormat::Rgba8888 => {
            let expected = pixel_count * 4;
            if bytes.len() < expected {
                return Err(format!(
                    "RGBA8888 buffer too small: {} < {}",
                    bytes.len(),
                    expected
                ));
            }
            RgbaImage::from_raw(w, h, bytes[..expected].to_vec())
                .ok_or_else(|| "Failed to build RGBA8888 image".to_string())
        }
        MipmapFormat::R8 => {
            if bytes.len() < pixel_count {
                return Err(format!(
                    "R8 buffer too small: {} < {}",
                    bytes.len(),
                    pixel_count
                ));
            }
            let mut rgba = Vec::with_capacity(pixel_count * 4);
            for &v in &bytes[..pixel_count] {
                rgba.extend_from_slice(&[v, v, v, 255]);
            }
            RgbaImage::from_raw(w, h, rgba)
                .ok_or_else(|| "Failed to build R8 image".to_string())
        }
        MipmapFormat::Rg88 => {
            let expected = pixel_count * 2;
            if bytes.len() < expected {
                return Err(format!(
                    "RG88 buffer too small: {} < {}",
                    bytes.len(),
                    expected
                ));
            }
            // Match RePKG RG88.cs: new Rgba32(s.G, s.G, s.G, s.R)
            let mut rgba = Vec::with_capacity(pixel_count * 4);
            for chunk in bytes[..expected].chunks_exact(2) {
                let r = chunk[0];
                let g = chunk[1];
                rgba.extend_from_slice(&[g, g, g, r]);
            }
            RgbaImage::from_raw(w, h, rgba)
                .ok_or_else(|| "Failed to build RG88 image".to_string())
        }
        _ => Err(format!("Unsupported raw mipmap format: {format:?}")),
    }
}
