//! Local file I/O and reversible edits. Adapted from ImageGlass orientation
//! and natural-order logic, Duong Dieu Phap, GPL-3.0-or-later.
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, RgbImage, RgbaImage};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};
use windows::{
    core::HSTRING,
    Win32::{
        Foundation::GENERIC_READ, Graphics::Imaging::*, System::Com::*, UI::Shell::StrCmpLogicalW,
    },
};

pub const TYPES: &[&str] = &[
    "png", "jpg", "jpeg", "jfif", "jpe", "bmp", "gif", "tif", "tiff", "ico", "webp", "heic",
    "heif", "avif", "jxr", "wdp",
];
pub const MAX_PIXELS: u64 = 120_000_000;
pub type Result<T> = std::result::Result<T, String>;
pub fn ext(path: &Path) -> String {
    path.extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
pub fn supported(path: &Path) -> bool {
    TYPES.contains(&ext(path).as_str())
}

pub fn folder(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut paths: Vec<_> = fs::read_dir(dir)
        .map_err(|_| "无法读取目录")?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()) && supported(&e.path()))
        .map(|e| (HSTRING::from(e.file_name().as_os_str()), e.path()))
        .collect();
    paths.sort_by(|(x, a), (y, b)| unsafe { StrCmpLogicalW(x, y).cmp(&0).then_with(|| a.cmp(b)) });
    Ok(paths.into_iter().map(|(_, p)| p).collect())
}

fn check_size(w: u32, h: u32) -> Result<()> {
    if w == 0 || h == 0 || w as u64 * h as u64 > MAX_PIXELS {
        Err("像素尺寸超出限制".into())
    } else {
        Ok(())
    }
}
fn wic(path: &Path) -> Result<RgbaImage> {
    // Called on the loader thread. Drop COM objects before releasing the apartment.
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { CoUninitialize() }
        }
    }
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED)
            .ok()
            .map_err(|e| e.to_string())?;
        let _guard = Apartment;
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| e.to_string())?;
        let frame = factory
            .CreateDecoderFromFilename(
                &HSTRING::from(path.as_os_str()),
                None,
                GENERIC_READ,
                WICDecodeMetadataCacheOnDemand,
            )
            .and_then(|d| d.GetFrame(0))
            .map_err(|_| "系统未安装此格式的解码器，或图片已损坏")?;
        let (mut w, mut h) = (0, 0);
        frame.GetSize(&mut w, &mut h).map_err(|e| e.to_string())?;
        check_size(w, h)?;
        let mut pix = RgbaImage::new(w, h);
        let src = WICConvertBitmapSource(&GUID_WICPixelFormat32bppRGBA, &frame)
            .map_err(|e| e.to_string())?;
        src.CopyPixels(std::ptr::null(), w * 4, &mut pix)
            .map_err(|e| e.to_string())?;
        Ok(pix)
    }
}
pub fn decode(path: &Path) -> Result<RgbaImage> {
    if matches!(ext(path).as_str(), "heic" | "heif" | "avif" | "jxr" | "wdp") {
        return wic(path);
    }
    let reader = ImageReader::open(path)
        .and_then(|r| r.with_guessed_format())
        .map_err(|_| "文件不存在或无法读取")?;
    let mut dec = reader
        .into_decoder()
        .map_err(|_| "不支持此格式，或文件已损坏")?;
    let (w, h) = dec.dimensions();
    check_size(w, h)?;
    let orientation = dec.orientation().ok();
    let mut im = DynamicImage::from_decoder(dec).map_err(|_| "图像解码失败")?;
    if let Some(o) = orientation {
        im.apply_orientation(o);
    }
    Ok(im.into_rgba8())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}
impl Area {
    pub fn all(w: u32, h: u32) -> Self {
        Self { x: 0, y: 0, w, h }
    }
    pub fn from_points(a: [i32; 2], b: [i32; 2], w: u32, h: u32) -> Option<Self> {
        let [x, y] = [
            a[0].min(b[0]).clamp(0, w as i32) as u32,
            a[1].min(b[1]).clamp(0, h as i32) as u32,
        ];
        let r = a[0].max(b[0]).clamp(0, w as i32) as u32;
        let d = a[1].max(b[1]).clamp(0, h as i32) as u32;
        (r > x && d > y).then_some(Self {
            x,
            y,
            w: r - x,
            h: d - y,
        })
    }
    pub fn moved(self, dx: i32, dy: i32, w: u32, h: u32) -> Self {
        Self {
            x: (self.x as i32 + dx).clamp(0, (w - self.w) as i32) as u32,
            y: (self.y as i32 + dy).clamp(0, (h - self.h) as i32) as u32,
            ..self
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edit {
    pub region: Area,
    pub turns: u8,
}
impl Edit {
    pub fn size(self) -> (u32, u32) {
        let r = self.region;
        if self.turns % 2 == 0 {
            (r.w, r.h)
        } else {
            (r.h, r.w)
        }
    }
    pub fn crop(self, sel: Area) -> Self {
        let Area { x, y, w, h } = sel;
        let r = self.region;
        let (dx, dy, ww, hh) = match self.turns {
            1 => (y, r.h - x - w, h, w),
            2 => (r.w - x - w, r.h - y - h, w, h),
            3 => (r.w - y - h, x, h, w),
            _ => (x, y, w, h),
        };
        Self {
            region: Area {
                x: r.x + dx,
                y: r.y + dy,
                w: ww,
                h: hh,
            },
            ..self
        }
    }
    pub fn render(self, src: &Arc<RgbaImage>) -> Arc<RgbaImage> {
        let r = self.region;
        if self.turns == 0 && r == Area::all(src.width(), src.height()) {
            return src.clone();
        }
        let view = image::imageops::crop_imm(src.as_ref(), r.x, r.y, r.w, r.h);
        use image::imageops::*;
        Arc::new(match self.turns {
            1 => rotate90(&*view),
            2 => rotate180(&*view),
            3 => rotate270(&*view),
            _ => view.to_image(),
        })
    }
}
fn flatten(im: &RgbaImage) -> RgbImage {
    RgbImage::from_fn(im.width(), im.height(), |x, y| {
        let [r, g, b, a] = im.get_pixel(x, y).0;
        image::Rgb(
            [r, g, b].map(|v| ((v as u32 * a as u32 + 255 * (255 - a as u32) + 127) / 255) as u8),
        )
    })
}
pub fn save(img: &RgbaImage, path: &Path, original: &Path, quality: u8) -> Result<()> {
    if path.exists()
        && fs::canonicalize(path)
            .ok()
            .zip(fs::canonicalize(original).ok())
            .is_some_and(|(a, b)| {
                a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
            })
    {
        return Err("请另起文件名，保留原图".into());
    }
    let format = match ext(path).as_str() {
        "jpg" | "jpeg" => ImageFormat::Jpeg,
        "png" => ImageFormat::Png,
        "tif" | "tiff" => ImageFormat::Tiff,
        "bmp" => ImageFormat::Bmp,
        "webp" => ImageFormat::WebP,
        _ => return Err("请选择 PNG、JPEG、WebP、BMP 或 TIFF".into()),
    };
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().ok_or("路径无效")?)
        .map_err(|e| e.to_string())?;
    {
        let mut writer = std::io::BufWriter::new(tmp.as_file_mut());
        match format {
            ImageFormat::Jpeg => {
                image::codecs::jpeg::JpegEncoder::new_with_quality(&mut writer, quality)
                    .encode_image(&flatten(img))
            }
            ImageFormat::Bmp => flatten(img).write_to(&mut writer, format),
            _ => img.write_to(&mut writer, format),
        }
        .map_err(|e| e.to_string())?;
        writer.flush().map_err(|e| e.to_string())?;
    }
    tmp.persist(path).map_err(|e| e.to_string())?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Arc<RgbaImage> {
        Arc::new(RgbaImage::from_fn(12, 8, |x, y| {
            image::Rgba([x as u8, y as u8, 30, 255])
        }))
    }
    #[test]
    fn rotated_crops_match_pixels() {
        let im = sample();
        for turns in 0..4 {
            let edit = Edit {
                region: Area::all(12, 8),
                turns,
            };
            let area = Area {
                x: 2,
                y: 1,
                w: 4,
                h: 6,
            };
            let expected =
                image::imageops::crop_imm(edit.render(&im).as_ref(), 2, 1, 4, 6).to_image();
            assert_eq!(*edit.crop(area).render(&im), expected);
        }
    }
    #[test]
    fn selection_bounds() {
        let a = Area::from_points([22, 18], [-10, 5], 20, 20).unwrap();
        assert_eq!(
            a,
            Area {
                x: 0,
                y: 5,
                w: 20,
                h: 13
            }
        );
        assert_eq!(a.moved(4, 100, 20, 20).y, 7);
        assert!(Area::from_points([5, 1], [5, 8], 20, 20).is_none());
    }
    #[test]
    fn save_and_open() {
        let root = tempfile::tempdir().unwrap();
        let origin = root.path().join("图 2.png");
        let im = sample();
        im.save(&origin).unwrap();
        let before = fs::read(&origin).unwrap();
        assert!(save(&im, &origin, &origin, 94).is_err());
        for extension in ["png", "jpg", "webp", "bmp", "tiff"] {
            let file = root.path().join(format!("图 10.{extension}"));
            save(&im, &file, &origin, 94).unwrap();
            assert_eq!(decode(&file).unwrap().dimensions(), (12, 8));
        }
        assert_eq!(folder(root.path()).unwrap()[0], origin);
        assert_eq!(fs::read(&origin).unwrap(), before);
    }
    #[test]
    fn white_matte() {
        assert_eq!(flatten(&RgbaImage::new(1, 1)).get_pixel(0, 0).0, [255; 3]);
    }
    #[test]
    fn oversize() {
        assert!(check_size(50000, 40000).is_err());
    }
}
