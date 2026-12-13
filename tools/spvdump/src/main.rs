//! Disassemble a SPIR-V module to WGSL for inspection.
use std::env;

fn main() {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: spvdump <shader.spv>");
        std::process::exit(2);
    };
    let bytes = std::fs::read(&path).expect("read shader");
    let module = naga::front::spv::parse_u8_slice(
        &bytes,
        &naga::front::spv::Options {
            adjust_coordinate_space: false,
            strict_capabilities: false,
            ..Default::default()
        },
    )
    .expect("parse SPIR-V");
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    let info = validator.validate(&module).expect("validate");
    let wgsl = naga::back::wgsl::write_string(
        &module,
        &info,
        naga::back::wgsl::WriterFlags::empty(),
    )
    .expect("emit WGSL");
    println!("{wgsl}");
}
