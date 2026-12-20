use std::io::{Read, Seek};

use serde_json::{json, Value};

use super::dxt::{decompress_image, DxtFormat};
use super::reader::BinReader;

const MAX_FRAME_COUNT: i32 = 100_000;
const MAX_IMAGE_COUNT: i32 = 100;
const MAX_MIPMAP_COUNT: i32 = 32;
const MAX_MIPMAP_BYTE_COUNT: i32 = 250_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TexFormat {
    Rgba8888 = 0,
    Dxt5 = 4,
    Dxt3 = 6,
    Dxt1 = 7,
    Rg88 = 8,
    R8 = 9,
}

impl TexFormat {
    pub fn from_i32(v: i32) -> Result<Self, String> {
        match v {
            0 => Ok(Self::Rgba8888),
            4 => Ok(Self::Dxt5),
            6 => Ok(Self::Dxt3),
            7 => Ok(Self::Dxt1),
            8 => Ok(Self::Rg88),
            9 => Ok(Self::R8),
            _ => Err(format!("Invalid TexFormat value: {v}")),
        }
    }

    pub fn as_lower_str(self) -> &'static str {
        match self {
            Self::Rgba8888 => "rgba8888",
            Self::Dxt5 => "dxt5",
            Self::Dxt3 => "dxt3",
            Self::Dxt1 => "dxt1",
            Self::Rg88 => "rg88",
            Self::R8 => "r8",
        }
    }
}

pub const TEX_FLAG_NO_INTERPOLATION: i32 = 1;
pub const TEX_FLAG_CLAMP_UVS: i32 = 2;
pub const TEX_FLAG_IS_GIF: i32 = 4;
pub const TEX_FLAG_IS_VIDEO_TEXTURE: i32 = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreeImageFormat {
    Unknown = -1,
    Bmp = 0,
    Ico = 1,
    Jpeg = 2,
    Jng = 3,
    Koala = 4,
    Lbm = 5,
    Mng = 6,
    Pbm = 7,
    PbmRaw = 8,
    Pcd = 9,
    Pcx = 10,
    Pgm = 11,
    PgmRaw = 12,
    Png = 13,
    Ppm = 14,
    PpmRaw = 15,
    Ras = 16,
    Targa = 17,
    Tiff = 18,
    Wbmp = 19,
    Psd = 20,
    Cut = 21,
    Xbm = 22,
    Xpm = 23,
    Dds = 24,
    Gif = 25,
    Hdr = 26,
    FaxG3 = 27,
    Sgi = 28,
    Exr = 29,
    J2k = 30,
    Jp2 = 31,
    Pfm = 32,
    Pict = 33,
    Raw = 34,
    Mp4 = 35,
}

impl FreeImageFormat {
    pub fn from_i32(v: i32) -> Result<Self, String> {
        match v {
            -1 => Ok(Self::Unknown),
            0 => Ok(Self::Bmp),
            1 => Ok(Self::Ico),
            2 => Ok(Self::Jpeg),
            3 => Ok(Self::Jng),
            4 => Ok(Self::Koala),
            5 => Ok(Self::Lbm),
            6 => Ok(Self::Mng),
            7 => Ok(Self::Pbm),
            8 => Ok(Self::PbmRaw),
            9 => Ok(Self::Pcd),
            10 => Ok(Self::Pcx),
            11 => Ok(Self::Pgm),
            12 => Ok(Self::PgmRaw),
            13 => Ok(Self::Png),
            14 => Ok(Self::Ppm),
            15 => Ok(Self::PpmRaw),
            16 => Ok(Self::Ras),
            17 => Ok(Self::Targa),
            18 => Ok(Self::Tiff),
            19 => Ok(Self::Wbmp),
            20 => Ok(Self::Psd),
            21 => Ok(Self::Cut),
            22 => Ok(Self::Xbm),
            23 => Ok(Self::Xpm),
            24 => Ok(Self::Dds),
            25 => Ok(Self::Gif),
            26 => Ok(Self::Hdr),
            27 => Ok(Self::FaxG3),
            28 => Ok(Self::Sgi),
            29 => Ok(Self::Exr),
            30 => Ok(Self::J2k),
            31 => Ok(Self::Jp2),
            32 => Ok(Self::Pfm),
            33 => Ok(Self::Pict),
            34 => Ok(Self::Raw),
            35 => Ok(Self::Mp4),
            _ => Err(format!("Invalid FreeImageFormat value: {v}")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MipmapFormat {
    Rgba8888,
    R8,
    Rg88,
    CompressedDxt5,
    CompressedDxt3,
    CompressedDxt1,
    Image(FreeImageFormat),
}

impl MipmapFormat {
    pub fn from_tex(image_format: FreeImageFormat, tex_format: TexFormat) -> Self {
        if image_format != FreeImageFormat::Unknown {
            return Self::Image(image_format);
        }
        match tex_format {
            TexFormat::Rgba8888 => Self::Rgba8888,
            TexFormat::Dxt5 => Self::CompressedDxt5,
            TexFormat::Dxt3 => Self::CompressedDxt3,
            TexFormat::Dxt1 => Self::CompressedDxt1,
            TexFormat::R8 => Self::R8,
            TexFormat::Rg88 => Self::Rg88,
        }
    }

    pub fn is_image(self) -> bool {
        matches!(self, Self::Image(_))
    }

    pub fn is_raw(self) -> bool {
        matches!(self, Self::Rgba8888 | Self::R8 | Self::Rg88)
    }

    pub fn is_compressed(self) -> bool {
        matches!(
            self,
            Self::CompressedDxt1 | Self::CompressedDxt3 | Self::CompressedDxt5
        )
    }

    pub fn file_extension(self) -> Result<&'static str, String> {
        match self {
            Self::Image(f) => Ok(match f {
                FreeImageFormat::Bmp => "bmp",
                FreeImageFormat::Ico => "ico",
                FreeImageFormat::Jpeg => "jpg",
                FreeImageFormat::Jng => "jng",
                FreeImageFormat::Koala => "koa",
                FreeImageFormat::Lbm => "lbm",
                FreeImageFormat::Mng => "mng",
                FreeImageFormat::Pbm | FreeImageFormat::PbmRaw => "pbm",
                FreeImageFormat::Pcd => "pcd",
                FreeImageFormat::Pcx => "pcx",
                FreeImageFormat::Pgm | FreeImageFormat::PgmRaw => "pgm",
                FreeImageFormat::Png => "png",
                FreeImageFormat::Ppm | FreeImageFormat::PpmRaw => "ppm",
                FreeImageFormat::Ras => "ras",
                FreeImageFormat::Targa => "tga",
                FreeImageFormat::Tiff => "tif",
                FreeImageFormat::Wbmp => "wbmp",
                FreeImageFormat::Psd => "psd",
                FreeImageFormat::Cut => "cut",
                FreeImageFormat::Xbm => "xbm",
                FreeImageFormat::Xpm => "xpm",
                FreeImageFormat::Dds => "dds",
                FreeImageFormat::Gif => "gif",
                FreeImageFormat::Hdr => "hdr",
                FreeImageFormat::FaxG3 => "g3",
                FreeImageFormat::Sgi => "sgi",
                FreeImageFormat::Exr => "exr",
                FreeImageFormat::J2k => "j2k",
                FreeImageFormat::Jp2 => "jp2",
                FreeImageFormat::Pfm => "pfm",
                FreeImageFormat::Pict => "pict",
                FreeImageFormat::Raw => "raw",
                FreeImageFormat::Mp4 => "mp4",
                FreeImageFormat::Unknown => return Err("Cannot get extension for Unknown format".into()),
            }),
            _ => Err(format!("MipmapFormat {self:?} is not an image format")),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TexHeader {
    pub format: TexFormat,
    pub flags: i32,
    pub texture_width: i32,
    pub texture_height: i32,
    pub image_width: i32,
    pub image_height: i32,
    pub unk_int0: u32,
}

#[derive(Debug, Clone)]
pub struct TexMipmap {
    pub width: i32,
    pub height: i32,
    pub is_lz4_compressed: bool,
    pub decompressed_bytes_count: i32,
    pub format: MipmapFormat,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct TexImage {
    pub mipmaps: Vec<TexMipmap>,
}

impl TexImage {
    pub fn first_mipmap(&self) -> Option<&TexMipmap> {
        self.mipmaps.first()
    }
}

#[derive(Debug, Clone)]
pub struct TexImageContainer {
    pub magic: String,
    pub image_format: FreeImageFormat,
    pub version: i32,
    pub images: Vec<TexImage>,
}

#[derive(Debug, Clone)]
pub struct TexFrameInfo {
    pub image_id: i32,
    pub frametime: f32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub width_y: f32,
    pub height_x: f32,
    pub height: f32,
}

#[derive(Debug, Clone)]
pub struct TexFrameInfoContainer {
    pub magic: String,
    pub gif_width: i32,
    pub gif_height: i32,
    pub frames: Vec<TexFrameInfo>,
}

#[derive(Debug, Clone)]
pub struct Tex {
    pub magic1: String,
    pub magic2: String,
    pub header: TexHeader,
    pub images_container: TexImageContainer,
    pub frame_info_container: Option<TexFrameInfoContainer>,
}

impl Tex {
    pub fn has_flag(&self, flag: i32) -> bool {
        (self.header.flags & flag) == flag
    }

    pub fn is_gif(&self) -> bool {
        self.has_flag(TEX_FLAG_IS_GIF)
    }

    pub fn is_video_texture(&self) -> bool {
        self.has_flag(TEX_FLAG_IS_VIDEO_TEXTURE)
    }

    pub fn first_image(&self) -> Option<&TexImage> {
        self.images_container.images.first()
    }
}

pub fn read_tex<R: Read + Seek>(reader: R) -> Result<Tex, String> {
    let mut br = BinReader::new(reader)?;
    let magic1 = br.read_n_string(Some(16))?;
    if magic1 != "TEXV0005" {
        return Err(format!("Unknown TEX magic1: {magic1}"));
    }

    let magic2 = br.read_n_string(Some(16))?;
    if magic2 != "TEXI0001" {
        return Err(format!("Unknown TEX magic2: {magic2}"));
    }

    let header = read_header(&mut br)?;
    let images_container = read_image_container(&mut br, header.format)?;
    let is_gif = (header.flags & TEX_FLAG_IS_GIF) == TEX_FLAG_IS_GIF;
    let frame_info_container = if is_gif {
        Some(read_frame_info_container(&mut br)?)
    } else {
        None
    };

    Ok(Tex {
        magic1,
        magic2,
        header,
        images_container,
        frame_info_container,
    })
}

fn read_header<R: Read + Seek>(br: &mut BinReader<R>) -> Result<TexHeader, String> {
    let format = TexFormat::from_i32(br.read_i32()?)?;
    let flags = br.read_i32()?;
    let texture_width = br.read_i32()?;
    let texture_height = br.read_i32()?;
    let image_width = br.read_i32()?;
    let image_height = br.read_i32()?;
    let unk_int0 = br.read_u32()?;

    Ok(TexHeader {
        format,
        flags,
        texture_width,
        texture_height,
        image_width,
        image_height,
        unk_int0,
    })
}

fn read_image_container<R: Read + Seek>(
    br: &mut BinReader<R>,
    tex_format: TexFormat,
) -> Result<TexImageContainer, String> {
    let magic = br.read_n_string(Some(16))?;
    let image_count = br.read_i32()?;
    if image_count < 0 || image_count > MAX_IMAGE_COUNT {
        return Err(format!(
            "TEX image count out of bounds: {image_count}/{MAX_IMAGE_COUNT}"
        ));
    }

    let image_format = match magic.as_str() {
        "TEXB0001" | "TEXB0002" => FreeImageFormat::Unknown,
        "TEXB0003" => FreeImageFormat::from_i32(br.read_i32()?)?,
        "TEXB0004" => {
            let mut format = FreeImageFormat::from_i32(br.read_i32()?)?;
            let is_video_mp4 = br.read_i32()? == 1;
            if format == FreeImageFormat::Unknown && is_video_mp4 {
                format = FreeImageFormat::Mp4;
            }
            format
        }
        _ => return Err(format!("Unknown TEXB container magic: {magic}")),
    };

    let mut version: i32 = magic
        .get(4..)
        .ok_or_else(|| format!("Invalid TEXB magic: {magic}"))?
        .parse()
        .map_err(|_| format!("Invalid TEXB version in magic: {magic}"))?;

    if version == 4 && image_format != FreeImageFormat::Mp4 {
        version = 3;
    }

    let mut images = Vec::with_capacity(image_count as usize);
    for _ in 0..image_count {
        images.push(read_tex_image(br, version, image_format, tex_format)?);
    }

    Ok(TexImageContainer {
        magic,
        image_format,
        version,
        images,
    })
}

fn read_tex_image<R: Read + Seek>(
    br: &mut BinReader<R>,
    container_version: i32,
    image_format: FreeImageFormat,
    tex_format: TexFormat,
) -> Result<TexImage, String> {
    let mipmap_count = br.read_i32()?;
    if mipmap_count < 0 || mipmap_count > MAX_MIPMAP_COUNT {
        return Err(format!(
            "TEX mipmap count out of bounds: {mipmap_count}/{MAX_MIPMAP_COUNT}"
        ));
    }

    let format = MipmapFormat::from_tex(image_format, tex_format);
    let mut mipmaps = Vec::with_capacity(mipmap_count as usize);

    for _ in 0..mipmap_count {
        let mut mipmap = match container_version {
            1 => read_mipmap_v1(br, format)?,
            2 | 3 => read_mipmap_v2_v3(br, format)?,
            4 => read_mipmap_v4(br, format)?,
            _ => {
                return Err(format!(
                    "Unsupported TEX image container version: {container_version}"
                ))
            }
        };
        decompress_mipmap(&mut mipmap)?;
        mipmaps.push(mipmap);
    }

    Ok(TexImage { mipmaps })
}

fn read_mipmap_bytes<R: Read + Seek>(br: &mut BinReader<R>) -> Result<Vec<u8>, String> {
    let byte_count = br.read_i32()?;
    if byte_count < 0 || byte_count > MAX_MIPMAP_BYTE_COUNT {
        return Err(format!(
            "TEX mipmap byte count out of bounds: {byte_count}/{MAX_MIPMAP_BYTE_COUNT}"
        ));
    }
    let pos = br.position()?;
    if pos + (byte_count as u64) > br.len() {
        return Err("Detected invalid mipmap byte count - exceeds stream length".to_string());
    }
    br.read_bytes(byte_count as usize)
}

fn read_mipmap_v1<R: Read + Seek>(
    br: &mut BinReader<R>,
    format: MipmapFormat,
) -> Result<TexMipmap, String> {
    let width = br.read_i32()?;
    let height = br.read_i32()?;
    let bytes = read_mipmap_bytes(br)?;
    Ok(TexMipmap {
        width,
        height,
        is_lz4_compressed: false,
        decompressed_bytes_count: bytes.len() as i32,
        format,
        bytes,
    })
}

fn read_mipmap_v2_v3<R: Read + Seek>(
    br: &mut BinReader<R>,
    format: MipmapFormat,
) -> Result<TexMipmap, String> {
    let width = br.read_i32()?;
    let height = br.read_i32()?;
    let is_lz4_compressed = br.read_i32()? == 1;
    let decompressed_bytes_count = br.read_i32()?;
    let bytes = read_mipmap_bytes(br)?;
    Ok(TexMipmap {
        width,
        height,
        is_lz4_compressed,
        decompressed_bytes_count,
        format,
        bytes,
    })
}

fn read_mipmap_v4<R: Read + Seek>(
    br: &mut BinReader<R>,
    format: MipmapFormat,
) -> Result<TexMipmap, String> {
    let param1 = br.read_i32()?;
    if param1 != 1 {
        return Err(format!("ReadMipmapV4 unknown param1: {param1}"));
    }
    let param2 = br.read_i32()?;
    if param2 != 2 {
        return Err(format!("ReadMipmapV4 unknown param2: {param2}"));
    }
    let _condition_json = br.read_n_string(None)?;
    let param3 = br.read_i32()?;
    if param3 != 1 {
        return Err(format!("ReadMipmapV4 unknown param3: {param3}"));
    }
    read_mipmap_v2_v3(br, format)
}

fn decompress_mipmap(mipmap: &mut TexMipmap) -> Result<(), String> {
    if mipmap.is_lz4_compressed {
        if mipmap.decompressed_bytes_count < 0 || mipmap.decompressed_bytes_count > MAX_MIPMAP_BYTE_COUNT {
            return Err(format!(
                "Invalid LZ4 decompressed size: {}",
                mipmap.decompressed_bytes_count
            ));
        }
        let decompressed = lz4_flex::block::decompress(
            &mipmap.bytes,
            mipmap.decompressed_bytes_count as usize,
        )
        .map_err(|e| format!("LZ4 decompression failed: {e}"))?;
        mipmap.bytes = decompressed;
        mipmap.is_lz4_compressed = false;
    }

    if mipmap.format.is_image() {
        return Ok(());
    }

    let width = mipmap.width.max(0) as usize;
    let height = mipmap.height.max(0) as usize;

    match mipmap.format {
        MipmapFormat::CompressedDxt5 => {
            mipmap.bytes = decompress_image(width, height, &mipmap.bytes, DxtFormat::Dxt5);
            mipmap.format = MipmapFormat::Rgba8888;
        }
        MipmapFormat::CompressedDxt3 => {
            mipmap.bytes = decompress_image(width, height, &mipmap.bytes, DxtFormat::Dxt3);
            mipmap.format = MipmapFormat::Rgba8888;
        }
        MipmapFormat::CompressedDxt1 => {
            mipmap.bytes = decompress_image(width, height, &mipmap.bytes, DxtFormat::Dxt1);
            mipmap.format = MipmapFormat::Rgba8888;
        }
        _ => {}
    }

    Ok(())
}

fn read_frame_info_container<R: Read + Seek>(
    br: &mut BinReader<R>,
) -> Result<TexFrameInfoContainer, String> {
    let magic = br.read_n_string(Some(16))?;
    let frame_count = br.read_i32()?;
    if frame_count < 0 || frame_count > MAX_FRAME_COUNT {
        return Err(format!(
            "TEX frame count out of bounds: {frame_count}/{MAX_FRAME_COUNT}"
        ));
    }

    let (mut gif_width, mut gif_height) = match magic.as_str() {
        "TEXS0001" | "TEXS0002" => (0, 0),
        "TEXS0003" => (br.read_i32()?, br.read_i32()?),
        _ => return Err(format!("Unknown TEXS frame container magic: {magic}")),
    };

    let mut frames = Vec::with_capacity(frame_count as usize);
    match magic.as_str() {
        "TEXS0001" => {
            for _ in 0..frame_count {
                frames.push(TexFrameInfo {
                    image_id: br.read_i32()?,
                    frametime: br.read_f32()?,
                    x: br.read_i32()? as f32,
                    y: br.read_i32()? as f32,
                    width: br.read_i32()? as f32,
                    width_y: br.read_i32()? as f32,
                    height_x: br.read_i32()? as f32,
                    height: br.read_i32()? as f32,
                });
            }
        }
        "TEXS0002" | "TEXS0003" => {
            for _ in 0..frame_count {
                frames.push(TexFrameInfo {
                    image_id: br.read_i32()?,
                    frametime: br.read_f32()?,
                    x: br.read_f32()?,
                    y: br.read_f32()?,
                    width: br.read_f32()?,
                    width_y: br.read_f32()?,
                    height_x: br.read_f32()?,
                    height: br.read_f32()?,
                });
            }
        }
        _ => return Err(format!("Unknown TEXS frame container magic: {magic}")),
    }

    if (gif_width == 0 || gif_height == 0) && !frames.is_empty() {
        gif_width = frames[0].width as i32;
        gif_height = frames[0].height as i32;
    }

    Ok(TexFrameInfoContainer {
        magic,
        gif_width,
        gif_height,
        frames,
    })
}

fn is_power_of_two(n: i32) -> bool {
    n > 0 && (n & (n - 1)) == 0
}

pub fn generate_tex_json(tex: &Tex) -> Result<String, String> {
    let first_image = tex
        .first_image()
        .ok_or_else(|| "TEX has no images".to_string())?;

    let non_pot = !is_power_of_two(tex.header.image_width)
        || !is_power_of_two(tex.header.image_height);

    let mut obj = serde_json::Map::new();
    obj.insert("bleedtransparentcolors".into(), Value::Bool(true));
    obj.insert("clampuvs".into(), Value::Bool(tex.has_flag(TEX_FLAG_CLAMP_UVS)));
    obj.insert(
        "format".into(),
        Value::String(tex.header.format.as_lower_str().to_string()),
    );
    obj.insert(
        "nomip".into(),
        Value::String((first_image.mipmaps.len() == 1).to_string()),
    );
    obj.insert(
        "nointerpolation".into(),
        Value::String(tex.has_flag(TEX_FLAG_NO_INTERPOLATION).to_string()),
    );
    obj.insert("nonpoweroftwo".into(), Value::String(non_pot.to_string()));

    if tex.is_gif() {
        let frames_container = tex
            .frame_info_container
            .as_ref()
            .ok_or_else(|| "TEX is animated but doesn't have frame info container".to_string())?;
        obj.insert(
            "spritesheetsequences".into(),
            json!([{
                "duration": 1,
                "frames": frames_container.frames.len(),
                "width": frames_container.gif_width,
                "height": frames_container.gif_height,
            }]),
        );
    }

    serde_json::to_string_pretty(&Value::Object(obj))
        .map_err(|e| format!("Failed to serialize tex-json: {e}"))
}
