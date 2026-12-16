//! Compiles the replay WGSL into SPIR-V with naga, so the frame replayer does
//! not depend on the retail driver's shader binaries or on a Vulkan SDK.

use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=shaders/frame.wgsl");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let src = fs::read_to_string("shaders/frame.wgsl").expect("read shaders/frame.wgsl");
    let module = naga::front::wgsl::parse_str(&src)
        .unwrap_or_else(|e| panic!("parse frame.wgsl: {}", e.emit_to_string(&src)));
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    let info = validator
        .validate(&module)
        .unwrap_or_else(|e| panic!("validate frame.wgsl: {e:?}"));
    let options = naga::back::spv::Options {
        flags: naga::back::spv::WriterFlags::LABEL_VARYINGS
            | naga::back::spv::WriterFlags::CLAMP_FRAG_DEPTH,
        ..Default::default()
    };
    let words = naga::back::spv::write_vec(&module, &info, &options, None)
        .unwrap_or_else(|e| panic!("emit frame.wgsl: {e:?}"));
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    fs::write(out.join("frame.spv"), bytes).expect("write frame.spv");
}
