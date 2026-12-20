#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DxtFormat {
    Dxt1,
    Dxt3,
    Dxt5,
}

fn unpack_565(block: &[u8], block_index: usize, packed_offset: usize, colour: &mut [u8; 16], colour_offset: usize) -> u16 {
    let value = (block[block_index + packed_offset] as u16)
        | ((block[block_index + packed_offset + 1] as u16) << 8);

    let red = ((value >> 11) & 0x1F) as u8;
    let green = ((value >> 5) & 0x3F) as u8;
    let blue = (value & 0x1F) as u8;

    colour[colour_offset] = (red << 3) | (red >> 2);
    colour[colour_offset + 1] = (green << 2) | (green >> 4);
    colour[colour_offset + 2] = (blue << 3) | (blue >> 2);
    colour[colour_offset + 3] = 255;

    value
}

fn decompress_color(rgba: &mut [u8; 64], block: &[u8], block_index: usize, is_dxt1: bool) {
    let mut codes = [0u8; 16];
    let a = unpack_565(block, block_index, 0, &mut codes, 0);
    let b = unpack_565(block, block_index, 2, &mut codes, 4);

    for i in 0..3 {
        let c = codes[i] as u32;
        let d = codes[4 + i] as u32;
        if is_dxt1 && a <= b {
            codes[8 + i] = ((c + d) / 2) as u8;
            codes[12 + i] = 0;
        } else {
            codes[8 + i] = ((2 * c + d) / 3) as u8;
            codes[12 + i] = ((c + 2 * d) / 3) as u8;
        }
    }

    codes[8 + 3] = 255;
    codes[12 + 3] = if is_dxt1 && a <= b { 0 } else { 255 };

    let mut indices = [0u8; 16];
    for i in 0..4 {
        let packed = block[block_index + 4 + i];
        indices[i * 4] = packed & 0x03;
        indices[i * 4 + 1] = (packed >> 2) & 0x03;
        indices[i * 4 + 2] = (packed >> 4) & 0x03;
        indices[i * 4 + 3] = (packed >> 6) & 0x03;
    }

    for i in 0..16 {
        let offset = (indices[i] as usize) * 4;
        rgba[4 * i] = codes[offset];
        rgba[4 * i + 1] = codes[offset + 1];
        rgba[4 * i + 2] = codes[offset + 2];
        rgba[4 * i + 3] = codes[offset + 3];
    }
}

fn decompress_alpha_dxt3(rgba: &mut [u8; 64], block: &[u8], block_index: usize) {
    for i in 0..8 {
        let quant = block[block_index + i];
        let lo = quant & 0x0F;
        let hi = quant & 0xF0;
        rgba[8 * i + 3] = lo | (lo << 4);
        rgba[8 * i + 7] = hi | (hi >> 4);
    }
}

fn decompress_alpha_dxt5(rgba: &mut [u8; 64], block: &[u8], block_index: usize) {
    let alpha0 = block[block_index] as u32;
    let alpha1 = block[block_index + 1] as u32;

    let mut codes = [0u8; 8];
    codes[0] = alpha0 as u8;
    codes[1] = alpha1 as u8;
    if alpha0 <= alpha1 {
        for i in 1..5 {
            codes[1 + i] = (((5 - i as u32) * alpha0 + (i as u32) * alpha1) / 5) as u8;
        }
        codes[6] = 0;
        codes[7] = 255;
    } else {
        for i in 1..7 {
            codes[1 + i] = (((7 - i as u32) * alpha0 + (i as u32) * alpha1) / 7) as u8;
        }
    }

    let mut indices = [0u8; 16];
    let mut src_pos = 2usize;
    let mut idx_pos = 0usize;
    for _ in 0..2 {
        let mut value = 0u32;
        for j in 0..3 {
            let b = block[block_index + src_pos] as u32;
            src_pos += 1;
            value |= b << (8 * j);
        }
        for j in 0..8 {
            indices[idx_pos] = ((value >> (3 * j)) & 0x07) as u8;
            idx_pos += 1;
        }
    }

    for i in 0..16 {
        rgba[4 * i + 3] = codes[indices[i] as usize];
    }
}

fn decompress_block(rgba: &mut [u8; 64], block: &[u8], block_index: usize, format: DxtFormat) {
    let color_block_index = match format {
        DxtFormat::Dxt1 => block_index,
        DxtFormat::Dxt3 | DxtFormat::Dxt5 => block_index + 8,
    };

    decompress_color(rgba, block, color_block_index, format == DxtFormat::Dxt1);

    match format {
        DxtFormat::Dxt1 => {}
        DxtFormat::Dxt3 => decompress_alpha_dxt3(rgba, block, block_index),
        DxtFormat::Dxt5 => decompress_alpha_dxt5(rgba, block, block_index),
    }
}

pub fn decompress_image(width: usize, height: usize, data: &[u8], format: DxtFormat) -> Vec<u8> {
    let mut rgba = vec![0u8; width * height * 4];
    let bytes_per_block = match format {
        DxtFormat::Dxt1 => 8usize,
        DxtFormat::Dxt3 | DxtFormat::Dxt5 => 16usize,
    };
    let mut source_block_pos = 0usize;
    let mut target_rgba = [0u8; 64];

    for y in (0..height).step_by(4) {
        for x in (0..width).step_by(4) {
            if source_block_pos + bytes_per_block > data.len() {
                continue;
            }
            decompress_block(&mut target_rgba, data, source_block_pos, format);

            let mut target_pos = 0usize;
            for py in 0..4 {
                for px in 0..4 {
                    let sx = x + px;
                    let sy = y + py;
                    if sx < width && sy < height {
                        let dst = 4 * (width * sy + sx);
                        rgba[dst..dst + 4].copy_from_slice(&target_rgba[target_pos..target_pos + 4]);
                    }
                    target_pos += 4;
                }
            }
            source_block_pos += bytes_per_block;
        }
    }

    rgba
}
