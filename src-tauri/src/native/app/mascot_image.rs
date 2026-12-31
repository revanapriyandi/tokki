//! Gambar maskot: contoh diam untuk Pengaturan, dan stiker dari gambar pengguna.

use std::path::Path;

use windows::Win32::Foundation::GENERIC_READ;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatPng, GUID_WICPixelFormat32bppBGRA, IWICBitmapSource,
    IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapEncoderNoCache, WICBitmapInterpolationModeFant,
    WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    STATFLAG_NONAME, STREAM_SEEK_SET, StructuredStorage::CreateStreamOnHGlobal,
};
use windows::core::{HSTRING, Interface};

const SIZE: u32 = 512;
/// Gambar yang lebih besar dari ini tidak dibuka, supaya memorinya tidak habis.
const LARGEST: u32 = 12_000;
/// Selisih warna terbesar yang masih dianggap latar.
const TOLERANCE: i32 = 30;

/// Piksel BGRA yang warnanya sudah dikalikan transparansinya.
pub struct Decoded {
    pub key: u64,
    pub pixels: Vec<u8>,
    pub width: usize,
    pub height: usize,
}

macro_rules! stills {
    ($($name:literal),+ $(,)?) => {
        /// Render diam dari maskot 3D, 240 kali 276 piksel.
        pub fn still(kind: &str, coat: &str) -> Option<&'static [u8]> {
            let name = if kind == "meme" { "meme-any".to_owned() } else { format!("{kind}-{coat}") };
            match name.as_str() {
                $($name => Some(include_bytes!(concat!("../assets/mascots/", $name, ".zst"))),)+
                _ => None,
            }
        }
    };
}
stills!(
    "boss-black",
    "boss-white",
    "boss-gray",
    "boss-orange",
    "cool-black",
    "cool-white",
    "cool-gray",
    "cool-orange",
    "cute-black",
    "cute-white",
    "cute-gray",
    "cute-orange",
    "rabbit-black",
    "rabbit-white",
    "rabbit-gray",
    "rabbit-orange",
    "meme-any",
);

/// COM hanya dibuka selama gambar diolah.
struct Com;

impl Com {
    fn open() -> Self {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok().ok();
        Self
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

struct Image {
    /// BGRA tanpa dikalikan transparansinya.
    pixels: Vec<u8>,
    width: usize,
    height: usize,
}

fn factory() -> windows::core::Result<IWICImagingFactory> {
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
}

fn read(path: &Path) -> Result<Image, &'static str> {
    let load = || -> windows::core::Result<Option<Image>> {
        unsafe {
            let factory = factory()?;
            let name = HSTRING::from(path.as_os_str());
            let decoder = factory.CreateDecoderFromFilename(
                &name,
                None,
                GENERIC_READ,
                WICDecodeMetadataCacheOnDemand,
            )?;
            let frame = decoder.GetFrame(0)?;
            let (mut width, mut height) = (0, 0);
            frame.GetSize(&mut width, &mut height)?;
            if width == 0 || height == 0 || width.max(height) > LARGEST {
                return Ok(None);
            }
            let ratio = (f64::from(SIZE) / f64::from(width.max(height))).min(1.0);
            let fit = |value: u32| ((f64::from(value) * ratio).round() as u32).max(1);
            let (wide, high) = (fit(width), fit(height));
            let scaler = factory.CreateBitmapScaler()?;
            scaler.Initialize(&frame, wide, high, WICBitmapInterpolationModeFant)?;
            let converter = factory.CreateFormatConverter()?;
            converter.Initialize(
                &scaler,
                &GUID_WICPixelFormat32bppBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeCustom,
            )?;
            let mut pixels = vec![0; (wide * high * 4) as usize];
            converter.cast::<IWICBitmapSource>()?.CopyPixels(std::ptr::null(), wide * 4, &mut pixels)?;
            Ok(Some(Image { pixels, width: wide as usize, height: high as usize }))
        }
    };
    load().ok().flatten().ok_or("imageInvalid")
}

fn write(image: &Image) -> windows::core::Result<Vec<u8>> {
    unsafe {
        let factory = factory()?;
        let stream = CreateStreamOnHGlobal(Default::default(), true)?;
        let encoder = factory.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let Some(frame) = frame else { return Err(windows::core::Error::empty()) };
        frame.Initialize(None)?;
        frame.SetSize(image.width as u32, image.height as u32)?;
        let mut format = GUID_WICPixelFormat32bppBGRA;
        frame.SetPixelFormat(&mut format)?;
        frame.WritePixels(image.height as u32, image.width as u32 * 4, &image.pixels)?;
        frame.Commit()?;
        encoder.Commit()?;
        let mut stats = Default::default();
        stream.Stat(&mut stats, STATFLAG_NONAME)?;
        let mut bytes = vec![0; stats.cbSize as usize];
        stream.Seek(0, STREAM_SEEK_SET, None)?;
        let mut count = 0;
        stream.Read(bytes.as_mut_ptr().cast(), bytes.len() as u32, Some(&mut count)).ok()?;
        bytes.truncate(count as usize);
        Ok(bytes)
    }
}

/// Piksel BGRA yang pekat sebagai PNG.
pub fn png(pixels: Vec<u8>, width: usize, height: usize) -> windows::core::Result<Vec<u8>> {
    let _com = Com::open();
    write(&Image { pixels, width, height })
}

/// Mengecilkan gambar, membuang latar polos bila diminta, lalu memotong ruang kosongnya. Hasilnya PNG.
pub fn cutout(path: &Path, clean: bool) -> Result<Vec<u8>, &'static str> {
    let _com = Com::open();
    let mut image = read(path)?;
    if clean {
        clear_background(&mut image.pixels, image.width, image.height);
    }
    let image = crop(&image).ok_or("imageEmpty")?;
    write(&image).map_err(|_| "imageInvalid")
}

/// Gambar yang tersimpan, siap ditampilkan.
pub fn load(path: &Path) -> Option<Decoded> {
    let _com = Com::open();
    let key = super::super::ui::id(std::fs::metadata(path).ok()?.modified().ok()?);
    let mut image = read(path).ok()?;
    for pixel in image.pixels.as_chunks_mut::<4>().0 {
        for part in 0..3 {
            pixel[part] = (u16::from(pixel[part]) * u16::from(pixel[3]) / 255) as u8;
        }
    }
    Some(Decoded { key, pixels: image.pixels, width: image.width, height: image.height })
}

/// Menyebar dari sudut gambar, jadi warna yang sama di dalam gambar tidak ikut hilang. Setiap piksel dibandingkan
/// dengan warna sudutnya, bukan tetangganya, supaya tidak merembet lewat gradasi yang halus.
fn clear_background(pixels: &mut [u8], width: usize, height: usize) {
    let last = width * height - 1;
    let mut seen = vec![false; width * height];
    for corner in [0, width - 1, last + 1 - width, last] {
        let color: [i32; 3] = std::array::from_fn(|part| i32::from(pixels[corner * 4 + part]));
        let mut queue = vec![corner];
        while let Some(index) = queue.pop() {
            if seen[index] {
                continue;
            }
            let pixel = &pixels[index * 4..index * 4 + 4];
            let distance: i32 = (0..3).map(|part| (i32::from(pixel[part]) - color[part]).abs()).sum();
            if pixel[3] >= 16 && distance > TOLERANCE {
                continue;
            }
            seen[index] = true;
            let x = index % width;
            queue.extend((x > 0).then(|| index - 1));
            queue.extend((x + 1 < width).then_some(index + 1));
            queue.extend(index.checked_sub(width));
            queue.extend(Some(index + width).filter(|below| *below <= last));
        }
    }
    for (index, _) in seen.iter().enumerate().filter(|(_, seen)| **seen) {
        pixels[index * 4 + 3] = 0;
    }
}

fn crop(image: &Image) -> Option<Image> {
    let solid = |x: usize, y: usize| image.pixels[(y * image.width + x) * 4 + 3] >= 32;
    let rows: Vec<_> = (0..image.height).filter(|y| (0..image.width).any(|x| solid(x, *y))).collect();
    let columns: Vec<_> = (0..image.width).filter(|x| (0..image.height).any(|y| solid(*x, y))).collect();
    let (top, bottom, left, right) = (*rows.first()?, *rows.last()?, *columns.first()?, *columns.last()?);
    let row = |y: usize| &image.pixels[(y * image.width + left) * 4..(y * image.width + right + 1) * 4];
    let pixels = (top..=bottom).flat_map(row).copied().collect();
    Some(Image { pixels, width: right - left + 1, height: bottom - top + 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_background_is_removed_and_the_rest_is_kept() {
        // Kotak merah 2 kali 2 di tengah latar putih 6 kali 6, dengan satu piksel putih di dalamnya.
        let mut pixels = vec![255u8; 6 * 6 * 4];
        for (x, y) in [(2, 2), (3, 2), (2, 3), (3, 3), (4, 2), (4, 3), (2, 4), (3, 4), (4, 4)] {
            pixels[(y * 6 + x) * 4..(y * 6 + x) * 4 + 4].copy_from_slice(&[0, 0, 255, 255]);
        }
        pixels[(3 * 6 + 3) * 4..(3 * 6 + 3) * 4 + 4].copy_from_slice(&[255; 4]);
        clear_background(&mut pixels, 6, 6);
        let cropped = crop(&Image { pixels, width: 6, height: 6 }).unwrap();
        assert_eq!((cropped.width, cropped.height), (3, 3));
        // Putih yang dikelilingi merah tidak ikut hilang.
        assert_eq!(cropped.pixels[4 * 4 + 3], 255);
        assert!(crop(&Image { pixels: vec![0; 64], width: 4, height: 4 }).is_none());

        let _com = Com::open();
        let png = write(&cropped).unwrap();
        assert!(png.starts_with(b"\x89PNG"));
        let path = std::env::temp_dir().join(format!("tokki-uji-{}.png", std::process::id()));
        std::fs::write(&path, png).unwrap();
        let read = load(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!((read.width, read.height, &read.pixels[..4]), (3, 3, &[0, 0, 255, 255][..]));
    }

    #[test]
    fn every_choice_has_a_picture() {
        for kind in ["boss", "cool", "cute", "rabbit", "meme"] {
            for coat in ["black", "white", "gray", "orange"] {
                let pixels = zstd::decode_all(still(kind, coat).unwrap()).unwrap();
                assert_eq!(pixels.len(), 240 * 276 * 4);
            }
        }
        assert!(still("image", "black").is_none());
    }
}
