//! Compiles the WGSL shaders used by the NFS4 Vulkan renderer into SPIR-V.
//!
//! Using `naga` as a build dependency means the project does not require a
//! Vulkan SDK (`glslc`) or any external shader compiler on any of the three
//! target platforms.

use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=shaders");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    for name in ["thrash", "overlay_composite"] {
        let src_path = format!("shaders/{name}.wgsl");
        println!("cargo:rerun-if-changed={src_path}");
        let src = fs::read_to_string(&src_path).unwrap_or_else(|e| panic!("read {src_path}: {e}"));
        let module = naga::front::wgsl::parse_str(&src)
            .unwrap_or_else(|e| panic!("parse {src_path}: {}", e.emit_to_string(&src)));

        let mut validator = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        );
        let info = validator
            .validate(&module)
            .unwrap_or_else(|e| panic!("validate {src_path}: {e:?}"));

        let options = naga::back::spv::Options {
            // We do the Vulkan Y flip ourselves in the vertex shader so that a
            // THRASH vertex (screen-space, Y down) maps 1:1 onto the image.
            flags: naga::back::spv::WriterFlags::LABEL_VARYINGS
                | naga::back::spv::WriterFlags::CLAMP_FRAG_DEPTH,
            ..Default::default()
        };
        let words = naga::back::spv::write_vec(&module, &info, &options, None)
            .unwrap_or_else(|e| panic!("emit {src_path}: {e:?}"));
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        fs::write(out.join(format!("{name}.spv")), &bytes).unwrap();
    }
}
