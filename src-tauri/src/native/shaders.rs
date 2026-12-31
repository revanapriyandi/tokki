//! Mengompilasi shader saat pengembangan. Hasilnya disimpan, jadi aplikasinya tidak membawa pengompilasi.

use sha2::{Digest, Sha256};
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::core::PCSTR;

pub fn stamp(source: &str) -> String {
    Sha256::digest(source.replace('\r', "")).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Setiap bagian adalah nama fungsi, sasaran, dan nama berkasnya. `folder` dihitung dari `src/native`.
pub fn rebuild(source: &str, folder: &str, stamp_file: &str, parts: &[(PCSTR, PCSTR, &str)]) {
    let folder = format!("{}/src/native/{folder}/", env!("CARGO_MANIFEST_DIR"));
    for (entry, target, file) in parts {
        let (mut code, mut error) = (None, None);
        let (start, none, optimised) = (source.as_ptr().cast(), PCSTR::null(), 1 << 15);
        let (code_slot, error_slot) = (&mut code, Some(std::ptr::from_mut(&mut error)));
        let done = unsafe {
            D3DCompile(
                start,
                source.len(),
                none,
                None,
                None,
                *entry,
                *target,
                optimised,
                0,
                code_slot,
                error_slot,
            )
        };
        let bytes = |blob: windows::Win32::Graphics::Direct3D::ID3DBlob| unsafe {
            std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize()).to_vec()
        };
        if done.is_err() {
            panic!("{file}: {}", String::from_utf8_lossy(&bytes(error.unwrap())));
        }
        std::fs::write(format!("{folder}{file}"), bytes(code.unwrap())).unwrap();
    }
    std::fs::write(format!("{folder}{stamp_file}"), stamp(source)).unwrap();
}
