//! Penggambar panggung: latar dari shader, dan lembaran gambar di atasnya, langsung ke layar lewat DirectComposition.

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D::D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::core::{Interface, Result};

use super::super::mascot::gpu::{buffer, device, made};

pub const RINGS: usize = 8;

/// Isi latar, sama urutannya dengan `Backdrop` di `stage.hlsl`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Backdrop {
    pub size: [f32; 2],
    pub mouse: [f32; 2],
    pub time: f32,
    pub reveal: f32,
    pub close: f32,
    pub scale: f32,
    pub work: f32,
    pub pad: [f32; 3],
    pub rings: [[f32; 4]; RINGS],
}

/// Satu lembaran, sama urutannya dengan `Sprite` di `stage.hlsl`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Card {
    screen: [f32; 2],
    at: [f32; 2],
    reach: [f32; 2],
    turn: [f32; 2],
    color: [f32; 4],
    textured: f32,
    round: f32,
    pad: [f32; 2],
}

/// Gambar BGRA yang isinya bisa diganti setiap bingkai.
pub struct Sheet {
    texture: ID3D11Texture2D,
    view: ID3D11ShaderResourceView,
    size: (usize, usize),
}

pub struct Stage {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    chain: IDXGISwapChain1,
    target: ID3D11RenderTargetView,
    shaders: [(ID3D11VertexShader, ID3D11PixelShader); 2],
    constants: [ID3D11Buffer; 2],
    blend: ID3D11BlendState,
    sampler: ID3D11SamplerState,
    size: (u32, u32),
    /// Dilepas berarti gambarnya hilang dari layar.
    _shown: (IDCompositionDevice, IDCompositionTarget, IDCompositionVisual),
}

impl Stage {
    pub fn new(window: HWND, size: (u32, u32)) -> Result<Self> {
        let (device, context, _) = device()?;
        let about = DXGI_SWAP_CHAIN_DESC1 {
            Width: size.0,
            Height: size.1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            Scaling: DXGI_SCALING_STRETCH,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            ..Default::default()
        };
        let screen: IDXGIDevice = device.cast()?;
        let (chain, shown) = unsafe {
            let factory: IDXGIFactory2 = screen.GetAdapter()?.GetParent()?;
            let chain = factory.CreateSwapChainForComposition(&device, &about, None)?;
            let maker: IDCompositionDevice = DCompositionCreateDevice(&screen)?;
            let target = maker.CreateTargetForHwnd(window, true)?;
            let visual = maker.CreateVisual()?;
            visual.SetContent(&chain)?;
            target.SetRoot(&visual)?;
            maker.Commit()?;
            (chain, (maker, target, visual))
        };
        let mut target = None;
        unsafe {
            let back: ID3D11Texture2D = chain.GetBuffer(0)?;
            device.CreateRenderTargetView(&back, None, Some(&mut target))?;
        }
        let pair = |vertex: &[u8], pixel: &[u8]| -> Result<_> {
            let (mut first, mut second) = (None, None);
            unsafe {
                device.CreateVertexShader(vertex, None, Some(&mut first))?;
                device.CreatePixelShader(pixel, None, Some(&mut second))?;
            }
            Ok((made(first)?, made(second)?))
        };
        let shaders = [
            pair(include_bytes!("whole.cso"), include_bytes!("backdrop.cso"))?,
            pair(include_bytes!("card.cso"), include_bytes!("paint.cso"))?,
        ];
        let uniform = |size| buffer(&device, None, size, D3D11_BIND_CONSTANT_BUFFER);
        let constants = [uniform(size_of::<Backdrop>())?, uniform(size_of::<Card>())?];
        let layer = D3D11_RENDER_TARGET_BLEND_DESC {
            BlendEnable: true.into(),
            SrcBlend: D3D11_BLEND_ONE,
            DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
            BlendOp: D3D11_BLEND_OP_ADD,
            SrcBlendAlpha: D3D11_BLEND_ONE,
            DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
            BlendOpAlpha: D3D11_BLEND_OP_ADD,
            RenderTargetWriteMask: 15,
        };
        let clamp = D3D11_TEXTURE_ADDRESS_CLAMP;
        let smooth = D3D11_SAMPLER_DESC {
            Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: clamp,
            AddressV: clamp,
            AddressW: clamp,
            ..Default::default()
        };
        let (mut blend, mut sampler) = (None, None);
        unsafe {
            let layers = D3D11_BLEND_DESC { RenderTarget: [layer; 8], ..Default::default() };
            device.CreateBlendState(&layers, Some(&mut blend))?;
            device.CreateSamplerState(&smooth, Some(&mut sampler))?;
        }
        Ok(Self {
            target: made(target)?,
            blend: made(blend)?,
            sampler: made(sampler)?,
            device,
            context,
            chain,
            shaders,
            constants,
            size,
            _shown: shown,
        })
    }

    pub fn sheet(&self, size: (usize, usize)) -> Result<Sheet> {
        let about = D3D11_TEXTURE2D_DESC {
            Width: size.0 as u32,
            Height: size.1 as u32,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let (mut texture, mut view) = (None, None);
        unsafe {
            self.device.CreateTexture2D(&about, None, Some(&mut texture))?;
            let texture = made(texture)?;
            self.device.CreateShaderResourceView(&texture, None, Some(&mut view))?;
            Ok(Sheet { texture, view: made(view)?, size })
        }
    }

    pub fn fill(&self, sheet: &Sheet, pixels: &[u32]) {
        if pixels.len() == sheet.size.0 * sheet.size.1 {
            let (row, start) = (sheet.size.0 as u32 * 4, pixels.as_ptr().cast());
            unsafe { self.context.UpdateSubresource(&sheet.texture, 0, None, start, row, 0) };
        }
    }

    /// Memulai bingkai dengan latarnya.
    pub fn begin(&self, backdrop: &Backdrop) {
        let context = &self.context;
        unsafe {
            context.OMSetRenderTargets(Some(&[Some(self.target.clone())]), None);
            context.ClearRenderTargetView(&self.target, &[0.0; 4]);
            let view = D3D11_VIEWPORT {
                Width: self.size.0 as f32,
                Height: self.size.1 as f32,
                MaxDepth: 1.0,
                ..Default::default()
            };
            context.RSSetViewports(Some(&[view]));
            context.IASetPrimitiveTopology(D3D11_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            context.OMSetBlendState(&self.blend, None, u32::MAX);
            context.PSSetSamplers(0, Some(&[Some(self.sampler.clone())]));
            let both = Some([Some(self.constants[0].clone()), Some(self.constants[1].clone())]);
            context.VSSetConstantBuffers(0, both.as_ref().map(<[_; 2]>::as_slice));
            context.PSSetConstantBuffers(0, both.as_ref().map(<[_; 2]>::as_slice));
            let from = std::ptr::from_ref(backdrop).cast();
            context.UpdateSubresource(&self.constants[0], 0, None, from, 0, 0);
            self.wear(0);
            context.Draw(3, 0);
            self.wear(1);
        }
    }

    unsafe fn wear(&self, index: usize) {
        unsafe {
            self.context.VSSetShader(&self.shaders[index].0, None);
            self.context.PSSetShader(&self.shaders[index].1, None);
        }
    }

    /// Lembaran bergambar dengan sudut kiri atas di `at`, seukuran pikselnya sendiri.
    pub fn show(&self, sheet: &Sheet, at: (f32, f32), alpha: f32) {
        let reach = [sheet.size.0 as f32 / 2.0, sheet.size.1 as f32 / 2.0];
        // Digenapkan ke piksel, supaya tulisannya tetap tajam.
        let middle = [at.0.round() + reach[0], at.1.round() + reach[1]];
        let color = [0.0, 0.0, 0.0, alpha.clamp(0.0, 1.0)];
        let card = Card { at: middle, reach, turn: [1.0, 0.0], color, textured: 1.0, ..Default::default() };
        self.send(card, Some(&sheet.view));
    }

    /// Kepingan polos bersudut lengkung, misalnya konfeti.
    pub fn chip(&self, at: (f32, f32), reach: (f32, f32), angle: f32, color: u32, alpha: f32) {
        let part = |shift: u32| (color >> shift & 255) as f32 / 255.0;
        self.send(
            Card {
                at: [at.0, at.1],
                reach: [reach.0, reach.1],
                turn: [angle.cos(), angle.sin()],
                color: [part(16), part(8), part(0), alpha],
                round: reach.0.min(reach.1) * 0.5,
                ..Default::default()
            },
            None,
        );
    }

    fn send(&self, card: Card, view: Option<&ID3D11ShaderResourceView>) {
        let card = Card { screen: [self.size.0 as f32, self.size.1 as f32], ..card };
        unsafe {
            let from = std::ptr::from_ref(&card).cast();
            self.context.UpdateSubresource(&self.constants[1], 0, None, from, 0, 0);
            self.context.PSSetShaderResources(0, Some(&[view.cloned()]));
            self.context.Draw(4, 0);
        }
    }

    /// Menampilkan bingkainya dan menunggu layar siap menerima yang berikutnya.
    pub fn end(&self) -> Result<()> {
        unsafe { self.chain.Present(1, DXGI_PRESENT(0)) }.ok()
    }

    /// Isi layar terakhir, untuk uji.
    #[cfg(test)]
    pub fn read(&self) -> Result<Vec<u32>> {
        let mut about = D3D11_TEXTURE2D_DESC::default();
        let mut copy = None;
        unsafe {
            let back: ID3D11Texture2D = self.target.GetResource()?.cast()?;
            back.GetDesc(&mut about);
            (about.Usage, about.BindFlags) = (D3D11_USAGE_STAGING, 0);
            (about.CPUAccessFlags, about.MiscFlags) = (D3D11_CPU_ACCESS_READ.0 as u32, 0);
            self.device.CreateTexture2D(&about, None, Some(&mut copy))?;
            let copy = made(copy)?;
            self.context.CopyResource(&copy, &back);
            let mut seen = D3D11_MAPPED_SUBRESOURCE::default();
            self.context.Map(&copy, 0, D3D11_MAP_READ, 0, Some(&mut seen))?;
            let (wide, high) = (self.size.0 as usize, self.size.1 as usize);
            let mut out = Vec::with_capacity(wide * high);
            for row in 0..high {
                let from = seen.pData.cast::<u8>().add(row * seen.RowPitch as usize).cast::<u32>();
                out.extend_from_slice(std::slice::from_raw_parts(from, wide));
            }
            self.context.Unmap(&copy, 0);
            Ok(out)
        }
    }
}

#[cfg(test)]
mod tests {
    use windows::core::s;

    use super::super::super::shaders;

    const SOURCE: &str = include_str!("stage.hlsl");

    #[test]
    fn compiled_shaders_match_their_source() {
        let known = include_str!("stage.stamp").trim();
        assert_eq!(known, shaders::stamp(SOURCE), "jalankan cargo test rebuild_shaders -- --ignored");
    }

    #[test]
    #[ignore = "menulis ulang shader yang sudah dikompilasi"]
    fn rebuild_shaders() {
        let (vertex, pixel) = (s!("vs_5_0"), s!("ps_5_0"));
        let parts = [
            (s!("whole"), vertex, "whole.cso"),
            (s!("backdrop"), pixel, "backdrop.cso"),
            (s!("card"), vertex, "card.cso"),
            (s!("paint"), pixel, "paint.cso"),
        ];
        shaders::rebuild(SOURCE, "stage", "stage.stamp", &parts);
    }
}
