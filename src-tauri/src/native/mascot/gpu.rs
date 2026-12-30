//! Penggambar Direct3D 11. Hasilnya disalin ke memori biasa supaya bisa dipasang di jendela transparan.

use windows::Win32::Foundation::{E_FAIL, HMODULE};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::{Error, Result, s};

use super::Frame;
use super::model::{
    Glow, Map, Mat, Material, Mesh, Model, POINT, Paint, Place, Shape, camera, flipped, linear, mood_color,
    mul, wine, wine_level,
};
use super::motion::sticker_turn;
use super::signs::{CELLS, Sprite};

const SHELLS: u32 = 12;
const SAMPLES: u32 = 4;
const COLORS: DXGI_FORMAT = DXGI_FORMAT_R8G8B8A8_UNORM;
/// Lembar gambar yang ditumpuk menjadi stiker, tebalnya, dan ukuran sisi terpanjangnya.
const LAYERS: usize = 14;
const DEPTH: f32 = 0.16;
const STICKER: f32 = 1.95;

/// Isi satu gambar untuk shader, sama urutannya dengan `Draw` di `gpu.hlsl`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Draw {
    clip: Mat,
    world: Mat,
    color: [f32; 4],
    emissive: [f32; 4],
    tip: [f32; 4],
    extra: [f32; 4],
    flags: [f32; 4],
    place: [f32; 4],
    cell: [f32; 4],
}

struct Buffers {
    points: ID3D11Buffer,
    corners: ID3D11Buffer,
    count: u32,
    place: [f32; 4],
}

struct Picture {
    texture: ID3D11Texture2D,
    view: ID3D11ShaderResourceView,
    side: u32,
}

/// Gambar pengguna: piksel RGBA yang warnanya sudah dikalikan kepekatannya.
pub struct Image {
    pub pixels: Vec<u8>,
    pub width: usize,
    pub height: usize,
}

pub struct Gpu {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    /// Digambar prosesor karena tidak ada kartu grafis yang bisa dipakai.
    pub is_slow: bool,
    target: ID3D11RenderTargetView,
    many: ID3D11Texture2D,
    flat: ID3D11Texture2D,
    read: ID3D11Texture2D,
    depth: ID3D11DepthStencilView,
    constants: ID3D11Buffer,
    pixel: ID3D11PixelShader,
    sheet: ID3D11PixelShader,
    cull: [ID3D11RasterizerState; 6],
    /// Tanpa menulis kedalaman, menulis kedalaman, dan mengabaikan kedalaman.
    stencil: [ID3D11DepthStencilState; 3],
    blend: [ID3D11BlendState; 2],
    shapes: Vec<Buffers>,
    wine: Option<(u32, Buffers)>,
    quad: Buffers,
    shadow: Picture,
    face: Picture,
    signs: Picture,
    sticker: Option<(Picture, f32, f32)>,
    camera: Mat,
    size: (usize, usize),
}

fn made<T>(slot: Option<T>) -> Result<T> {
    slot.ok_or_else(|| Error::from(E_FAIL))
}

fn device() -> Result<(ID3D11Device, ID3D11DeviceContext, bool)> {
    let mut last = Error::from(E_FAIL);
    for kind in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
        let (mut device, mut context) = (None, None);
        let done = unsafe {
            D3D11CreateDevice(
                None,
                kind,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_SINGLETHREADED,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )
        };
        match done {
            Ok(()) => return Ok((made(device)?, made(context)?, kind == D3D_DRIVER_TYPE_WARP)),
            Err(error) => last = error,
        }
    }
    Err(last)
}

fn buffer(
    device: &ID3D11Device,
    bytes: Option<&[u8]>,
    size: usize,
    bind: D3D11_BIND_FLAG,
) -> Result<ID3D11Buffer> {
    let about = D3D11_BUFFER_DESC {
        ByteWidth: size as u32,
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: bind.0 as u32,
        ..Default::default()
    };
    let data =
        bytes.map(|bytes| D3D11_SUBRESOURCE_DATA { pSysMem: bytes.as_ptr().cast(), ..Default::default() });
    let mut slot = None;
    unsafe { device.CreateBuffer(&about, data.as_ref().map(std::ptr::from_ref), Some(&mut slot)) }?;
    made(slot)
}

fn upload(device: &ID3D11Device, shape: &Shape) -> Result<Buffers> {
    let corners: Vec<u8> = shape.corners.iter().flat_map(|corner| corner.to_le_bytes()).collect();
    let [x, y, z] = shape.middle;
    Ok(Buffers {
        points: buffer(device, Some(&shape.points), shape.points.len(), D3D11_BIND_VERTEX_BUFFER)?,
        corners: buffer(device, Some(&corners), corners.len(), D3D11_BIND_INDEX_BUFFER)?,
        count: shape.corners.len() as u32,
        place: [x, y, z, shape.reach],
    })
}

fn picture(device: &ID3D11Device, pixels: &[u8], width: usize, height: usize) -> Result<Picture> {
    let about = D3D11_TEXTURE2D_DESC {
        Width: width as u32,
        Height: height as u32,
        MipLevels: 1,
        ArraySize: 1,
        Format: COLORS,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
        ..Default::default()
    };
    if pixels.len() != width * height * 4 {
        return Err(Error::from(E_FAIL));
    }
    let data = D3D11_SUBRESOURCE_DATA {
        pSysMem: pixels.as_ptr().cast(),
        SysMemPitch: width as u32 * 4,
        SysMemSlicePitch: 0,
    };
    let (mut texture, mut view) = (None, None);
    unsafe {
        device.CreateTexture2D(&about, Some(&data), Some(&mut texture))?;
        let texture = made(texture)?;
        device.CreateShaderResourceView(&texture, None, Some(&mut view))?;
        Ok(Picture { texture, view: made(view)?, side: width as u32 })
    }
}

/// Bidang dua sisi selebar dan setinggi satu, di titik asal.
fn quad() -> Shape {
    let mut points = Vec::with_capacity(4 * POINT);
    for (x, y, u, v) in [(-1, 1, 0, 0), (1, 1, 1, 0), (-1, -1, 0, 1), (1, -1, 1, 1)] {
        for part in [x, y, 0, 0] {
            points.extend((part as i16 * 32767).to_le_bytes());
        }
        points.extend([0, 0, 127, 0]);
        for part in [u, v] {
            points.extend((part as u16 * 65535).to_le_bytes());
        }
        points.extend([255; 4]);
    }
    Shape { middle: [0.0; 3], reach: 0.5, points, corners: vec![0, 2, 1, 2, 3, 1] }
}

/// Bayangan bulat yang memudar ke tepinya.
fn shadow_pixels() -> Vec<u8> {
    let side = 64;
    (0..side * side)
        .flat_map(|at| {
            let middle = |value: usize| (value as f32 + 0.5) * 2.0 - side as f32;
            let away = middle(at % side).hypot(middle(at / side));
            let alpha = 0.42 * (1.0 - (away - 4.0) / 58.0).clamp(0.0, 1.0);
            [0, 0, 0, (alpha * 255.0).round() as u8]
        })
        .collect()
}

impl Gpu {
    pub fn new(
        model: &Model,
        size: (usize, usize),
        face: usize,
        signs: &Image,
        sticker: Option<&Image>,
    ) -> Result<Self> {
        let (device, context, is_slow) = device()?;
        let (width, height) = size;
        let texture = |format, samples, usage, bind: u32, access: u32| -> Result<ID3D11Texture2D> {
            let about = D3D11_TEXTURE2D_DESC {
                Width: width as u32,
                Height: height as u32,
                MipLevels: 1,
                ArraySize: 1,
                Format: format,
                SampleDesc: DXGI_SAMPLE_DESC { Count: samples, Quality: 0 },
                Usage: usage,
                BindFlags: bind,
                CPUAccessFlags: access,
                MiscFlags: 0,
            };
            let mut slot = None;
            unsafe { device.CreateTexture2D(&about, None, Some(&mut slot)) }?;
            made(slot)
        };
        let screen = DXGI_FORMAT_B8G8R8A8_UNORM;
        let many = texture(screen, SAMPLES, D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET.0 as u32, 0)?;
        let flat = texture(screen, 1, D3D11_USAGE_DEFAULT, 0, 0)?;
        let read = texture(screen, 1, D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32)?;
        let deep = texture(
            DXGI_FORMAT_D32_FLOAT,
            SAMPLES,
            D3D11_USAGE_DEFAULT,
            D3D11_BIND_DEPTH_STENCIL.0 as u32,
            0,
        )?;
        let (vertex_code, pixel_code, sheet_code) =
            (include_bytes!("vs.cso"), include_bytes!("ps.cso"), include_bytes!("sticker.cso"));
        let (mut target, mut depth) = (None, None);
        let (mut vertex, mut pixel, mut sheet, mut layout, mut sampler) = (None, None, None, None, None);
        let part = |name, format, offset| D3D11_INPUT_ELEMENT_DESC {
            SemanticName: name,
            Format: format,
            AlignedByteOffset: offset,
            ..Default::default()
        };
        let parts = [
            part(s!("P"), DXGI_FORMAT_R16G16B16A16_SNORM, 0),
            part(s!("N"), DXGI_FORMAT_R8G8B8A8_SNORM, 8),
            part(s!("U"), DXGI_FORMAT_R16G16_UNORM, 12),
            part(s!("C"), DXGI_FORMAT_R8G8B8A8_UNORM, 16),
        ];
        let clamp = D3D11_TEXTURE_ADDRESS_CLAMP;
        let smooth = D3D11_SAMPLER_DESC {
            Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: clamp,
            AddressV: clamp,
            AddressW: clamp,
            ..Default::default()
        };
        unsafe {
            device.CreateRenderTargetView(&many, None, Some(&mut target))?;
            device.CreateDepthStencilView(&deep, None, Some(&mut depth))?;
            device.CreateVertexShader(vertex_code, None, Some(&mut vertex))?;
            device.CreatePixelShader(pixel_code, None, Some(&mut pixel))?;
            device.CreatePixelShader(sheet_code, None, Some(&mut sheet))?;
            device.CreateInputLayout(&parts, vertex_code, Some(&mut layout))?;
            device.CreateSamplerState(&smooth, Some(&mut sampler))?;
        }
        let cull = |index: usize| -> Result<ID3D11RasterizerState> {
            let about = D3D11_RASTERIZER_DESC {
                FillMode: D3D11_FILL_SOLID,
                CullMode: [D3D11_CULL_BACK, D3D11_CULL_FRONT, D3D11_CULL_NONE][index % 3],
                FrontCounterClockwise: (index < 3).into(),
                DepthClipEnable: true.into(),
                MultisampleEnable: true.into(),
                ..Default::default()
            };
            let mut slot = None;
            unsafe { device.CreateRasterizerState(&about, Some(&mut slot)) }?;
            made(slot)
        };
        let stencil = |tests: bool, writes: bool| -> Result<ID3D11DepthStencilState> {
            let about = D3D11_DEPTH_STENCIL_DESC {
                DepthEnable: tests.into(),
                DepthWriteMask: if writes { D3D11_DEPTH_WRITE_MASK_ALL } else { D3D11_DEPTH_WRITE_MASK_ZERO },
                DepthFunc: D3D11_COMPARISON_LESS_EQUAL,
                ..Default::default()
            };
            let mut slot = None;
            unsafe { device.CreateDepthStencilState(&about, Some(&mut slot)) }?;
            made(slot)
        };
        let blend = |on: bool| -> Result<ID3D11BlendState> {
            let one = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: on.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: 15,
            };
            let about = D3D11_BLEND_DESC { RenderTarget: [one; 8], ..Default::default() };
            let mut slot = None;
            unsafe { device.CreateBlendState(&about, Some(&mut slot)) }?;
            made(slot)
        };
        let constants = buffer(&device, None, size_of::<Draw>(), D3D11_BIND_CONSTANT_BUFFER)?;
        unsafe {
            context.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.IASetInputLayout(&made(layout)?);
            context.VSSetShader(&made(vertex)?, None);
            context.VSSetConstantBuffers(0, Some(&[Some(constants.clone())]));
            context.PSSetConstantBuffers(0, Some(&[Some(constants.clone())]));
            context.PSSetSamplers(0, Some(&[sampler]));
            let view = D3D11_VIEWPORT {
                Width: width as f32,
                Height: height as f32,
                MaxDepth: 1.0,
                ..Default::default()
            };
            context.RSSetViewports(Some(&[view]));
        }
        let sticker = sticker
            .map(|image| -> Result<_> {
                let scale = STICKER / image.width.max(image.height) as f32;
                let sheet = picture(&device, &image.pixels, image.width, image.height)?;
                Ok((sheet, image.width as f32 * scale, image.height as f32 * scale))
            })
            .transpose()?;
        Ok(Self {
            target: made(target)?,
            depth: made(depth)?,
            pixel: made(pixel)?,
            sheet: made(sheet)?,
            cull: [cull(0)?, cull(1)?, cull(2)?, cull(3)?, cull(4)?, cull(5)?],
            stencil: [stencil(true, false)?, stencil(true, true)?, stencil(false, false)?],
            blend: [blend(false)?, blend(true)?],
            shapes: model.shapes.iter().map(|shape| upload(&device, shape)).collect::<Result<_>>()?,
            wine: None,
            quad: upload(&device, &quad())?,
            shadow: picture(&device, &shadow_pixels(), 64, 64)?,
            face: picture(&device, &vec![0; face * face * 4], face, face)?,
            signs: picture(&device, &signs.pixels, signs.width, signs.height)?,
            sticker,
            camera: camera(width as f32 / height as f32),
            many,
            flat,
            read,
            constants,
            size,
            is_slow,
            device,
            context,
        })
    }

    pub fn set_face(&self, pixels: &[[u8; 4]]) {
        let row = self.face.side * 4;
        if pixels.len() as u32 * 4 == row * self.face.side {
            unsafe {
                self.context.UpdateSubresource(&self.face.texture, 0, None, pixels.as_ptr().cast(), row, 0);
            }
        }
    }

    /// Menggambar satu bingkai ke `out`, sebesar ukuran yang diminta saat dibuat.
    pub fn draw(
        &mut self,
        model: &Model,
        places: &[Place],
        frame: &Frame,
        flutter: f32,
        sprites: &[Sprite],
        out: &mut [u32],
    ) -> Result<()> {
        let world = model.world(places);
        let level = wine_level(1.0 - frame.levels[0].max(frame.levels[1]));
        let has_wine = model.meshes.iter().any(|mesh| mesh.shape.is_none());
        if has_wine && self.wine.as_ref().is_none_or(|(shown, _)| *shown != level) {
            self.wine = Some((level, upload(&self.device, &wine(level))?));
        }
        unsafe {
            self.context.OMSetRenderTargets(Some(&[Some(self.target.clone())]), &self.depth);
            self.context.ClearRenderTargetView(&self.target, &[0.0; 4]);
            self.context.ClearDepthStencilView(&self.depth, D3D11_CLEAR_DEPTH.0, 1.0, 0);
            self.context.PSSetShader(&self.pixel, None);
        }
        for mesh in &model.meshes {
            let shape = match mesh.shape {
                Some(shape) => self.shapes.get(shape),
                None => self.wine.as_ref().filter(|_| level > 0).map(|(_, shape)| shape),
            };
            if let Some(shape) = shape {
                self.mesh(mesh, shape, &world[mesh.node], frame, flutter);
            }
        }
        self.sheets(model, &world, frame);
        self.sprites(sprites);
        self.copy(out)
    }

    fn mesh(&self, mesh: &Mesh, shape: &Buffers, world: &Mat, frame: &Frame, flutter: f32) {
        let mut paint = mesh.paint;
        let mut glow = |color: u32, strength: f32| {
            let color = linear(color);
            paint = Paint { color, emissive: color.map(|part| part * strength), ..paint };
        };
        match mesh.glow {
            Glow::None => {}
            Glow::Mood(strength) => glow(mood_color(frame.mood), strength),
            Glow::Level(account) => glow(level_color(frame.levels[account]), 0.4),
        }
        let picture = match mesh.map {
            Map::None => None,
            Map::Shadow => Some(&self.shadow),
            Map::Face => Some(&self.face),
        };
        let four = |part: [f32; 3], last: f32| [part[0], part[1], part[2], last];
        let turned = if flipped(world) { 3 } else { 0 };
        unsafe {
            self.context.RSSetState(&self.cull[turned + mesh.side]);
            self.context.OMSetDepthStencilState(&self.stencil[usize::from(mesh.depth_write)], 0);
            self.context.OMSetBlendState(&self.blend[usize::from(mesh.transparent)], None, u32::MAX);
        }
        let draw = Draw {
            clip: mul(&self.camera, world),
            world: *world,
            color: four(paint.color, mesh.opacity),
            emissive: four(paint.emissive, flutter),
            tip: four(paint.tip, 0.0),
            extra: [mesh.extra[0], mesh.extra[1], mesh.rough, mesh.metal],
            flags: [
                mesh.material as u8 as f32,
                f32::from(u8::from(mesh.tone)),
                f32::from(u8::from(picture.is_some())),
                0.0,
            ],
            place: shape.place,
            cell: [0.0, 1.0, 0.0, 0.0],
        };
        self.send(shape, &draw, picture, if mesh.material == Material::Fur { SHELLS } else { 1 });
    }

    /// Siluet gambar pengguna ditumpuk, lalu sisi depan dan belakangnya diberi gambar.
    fn sheets(&self, model: &Model, world: &[Mat], frame: &Frame) {
        let (Some((picture, width, height)), Some(group)) = (&self.sticker, model.find("group")) else {
            return;
        };
        let turn = Place { at: [0.0, height / 2.0 + 0.05, 0.0], turn: sticker_turn(frame), scale: [1.0; 3] };
        let figure = mul(&world[group], &turn.matrix());
        unsafe {
            self.context.PSSetShader(&self.sheet, None);
            self.context.RSSetState(&self.cull[2]);
            self.context.OMSetDepthStencilState(&self.stencil[1], 0);
            self.context.OMSetBlendState(&self.blend[0], None, u32::MAX);
        }
        for layer in 0..LAYERS {
            let deep = (layer as f32 / (LAYERS - 1) as f32 - 0.5) * DEPTH;
            let own =
                Place { at: [0.0, 0.0, deep], turn: [0.0, 0.0, 0.0, 1.0], scale: [*width, *height, 1.0] };
            let world = mul(&figure, &own.matrix());
            let is_outer = layer == 0 || layer == LAYERS - 1;
            let draw = Draw {
                clip: mul(&self.camera, &world),
                world,
                color: [0.86, 0.86, 0.88, 1.0],
                flags: [0.0, 1.0, f32::from(u8::from(is_outer)), 0.0],
                place: self.quad.place,
                cell: [0.0, 1.0, 0.0, 0.0],
                ..Default::default()
            };
            self.send(&self.quad, &draw, Some(picture), 1);
        }
        unsafe { self.context.PSSetShader(&self.pixel, None) };
    }

    /// Tanda kecil yang melayang, selalu di depan segalanya.
    fn sprites(&self, sprites: &[Sprite]) {
        unsafe {
            self.context.RSSetState(&self.cull[2]);
            self.context.OMSetDepthStencilState(&self.stencil[2], 0);
            self.context.OMSetBlendState(&self.blend[1], None, u32::MAX);
        }
        let wide = 1.0 / CELLS as f32;
        for sprite in sprites {
            let place = Place { at: sprite.at, turn: [0.0, 0.0, 0.0, 1.0], scale: [sprite.size; 3] };
            let world = place.matrix();
            let draw = Draw {
                clip: mul(&self.camera, &world),
                world,
                color: [1.0, 1.0, 1.0, sprite.alpha],
                flags: [0.0, 0.0, 1.0, 0.0],
                place: self.quad.place,
                cell: [sprite.cell as f32 * wide, wide, 0.0, 0.0],
                ..Default::default()
            };
            self.send(&self.quad, &draw, Some(&self.signs), 1);
        }
    }

    fn send(&self, shape: &Buffers, draw: &Draw, picture: Option<&Picture>, count: u32) {
        let context = &self.context;
        unsafe {
            context.UpdateSubresource(&self.constants, 0, None, std::ptr::from_ref(draw).cast(), 0, 0);
            context.PSSetShaderResources(0, Some(&[picture.map(|picture| picture.view.clone())]));
            context.IASetVertexBuffers(
                0,
                1,
                Some(&Some(shape.points.clone())),
                Some(&(POINT as u32)),
                Some(&0),
            );
            context.IASetIndexBuffer(&shape.corners, DXGI_FORMAT_R16_UINT, 0);
            context.DrawIndexedInstanced(shape.count, count, 0, 0, 0);
        }
    }

    fn copy(&self, out: &mut [u32]) -> Result<()> {
        let (width, height) = self.size;
        if out.len() != width * height {
            return Err(Error::from(E_FAIL));
        }
        unsafe {
            self.context.ResolveSubresource(&self.flat, 0, &self.many, 0, DXGI_FORMAT_B8G8R8A8_UNORM);
            self.context.CopyResource(&self.read, &self.flat);
            let mut seen = D3D11_MAPPED_SUBRESOURCE::default();
            self.context.Map(&self.read, 0, D3D11_MAP_READ, 0, Some(&mut seen))?;
            for (row, line) in out.chunks_exact_mut(width).enumerate() {
                let from = seen.pData.cast::<u8>().add(row * seen.RowPitch as usize).cast::<u32>();
                std::ptr::copy_nonoverlapping(from, line.as_mut_ptr(), width);
            }
            self.context.Unmap(&self.read, 0);
        }
        Ok(())
    }
}

fn level_color(level: f32) -> u32 {
    if level >= 0.9 {
        0xff5a5a
    } else if level >= 0.75 {
        0xffb938
    } else {
        0x46d483
    }
}

/// Seberapa besar gambar pengguna perlu disimpan supaya tetap tajam di layar.
pub fn shrink(image: Image, most: usize) -> Image {
    let longest = image.width.max(image.height);
    if longest <= most || most == 0 {
        return image;
    }
    let fit = |value: usize| (value * most).div_ceil(longest).max(1);
    let (width, height) = (fit(image.width), fit(image.height));
    let mut pixels = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        let (top, bottom) = (y * image.height / height, ((y + 1) * image.height).div_ceil(height));
        for x in 0..width {
            let (left, right) = (x * image.width / width, ((x + 1) * image.width).div_ceil(width));
            let mut sum = [0u32; 4];
            for row in top..bottom {
                for column in left..right {
                    let at = (row * image.width + column) * 4;
                    for (sum, part) in sum.iter_mut().zip(&image.pixels[at..at + 4]) {
                        *sum += u32::from(*part);
                    }
                }
            }
            let count = ((bottom - top) * (right - left)) as u32;
            pixels.extend(sum.map(|sum| (sum / count) as u8));
        }
    }
    Image { pixels, width, height }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
    use windows::core::PCSTR;

    const SOURCE: &str = include_str!("gpu.hlsl");

    fn stamp() -> String {
        Sha256::digest(SOURCE.replace('\r', "")).iter().map(|byte| format!("{byte:02x}")).collect()
    }

    #[test]
    fn compiled_shaders_match_their_source() {
        assert_eq!(
            include_str!("gpu.stamp").trim(),
            stamp(),
            "jalankan cargo test rebuild_shaders -- --ignored"
        );
    }

    #[test]
    #[ignore = "menulis ulang shader yang sudah dikompilasi"]
    fn rebuild_shaders() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/native/mascot/");
        for (entry, target, file) in [
            (s!("vs"), s!("vs_5_0"), "vs.cso"),
            (s!("ps"), s!("ps_5_0"), "ps.cso"),
            (s!("sticker"), s!("ps_5_0"), "sticker.cso"),
        ] {
            let (mut code, mut error) = (None, None);
            let done = unsafe {
                let source = SOURCE.as_ptr().cast();
                let none = PCSTR::null();
                let optimised = 1 << 15;
                D3DCompile(
                    source,
                    SOURCE.len(),
                    none,
                    None,
                    None,
                    entry,
                    target,
                    optimised,
                    0,
                    &mut code,
                    Some(&mut error),
                )
            };
            let bytes = |blob: windows::Win32::Graphics::Direct3D::ID3DBlob| unsafe {
                std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize())
                    .to_vec()
            };
            if done.is_err() {
                panic!("{file}: {}", String::from_utf8_lossy(&bytes(error.unwrap())));
            }
            std::fs::write(format!("{folder}{file}"), bytes(code.unwrap())).unwrap();
        }
        std::fs::write(format!("{folder}gpu.stamp"), stamp()).unwrap();
    }

    #[test]
    fn large_pictures_shrink_without_losing_their_average() {
        let pixels = (0..64 * 32).flat_map(|at| if at % 2 == 0 { [255; 4] } else { [0; 4] }).collect();
        let small = shrink(Image { pixels, width: 64, height: 32 }, 16);
        assert_eq!((small.width, small.height), (16, 8));
        assert!(small.pixels.iter().all(|part| *part == 127));
    }
}
