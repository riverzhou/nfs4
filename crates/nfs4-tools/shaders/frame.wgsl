// Replay shader for the ready1 frame.
//
// This is our own WGSL, written from the behaviour established by the retail
// shader disassembly (docs/VULKANA_SHADERS.md, spirv-dis of the captured
// SPIR-V): transformed vertices, 60-byte push state, texture modulation,
// alpha test/keying, specular add, fog modes 2/4/8 and gamma.  It is compiled
// offline by build.rs; the replay never loads the retail driver's SPIR-V.

struct Push {
    screen_size: vec2<f32>,
    flags: u32,
    alpha_test_func: u32,
    alpha_test_reference: f32,
    depth_bias_raw: u32,
    compatibility_depth_offset: f32,
    fog_mode: u32,
    fog_density: f32,
    fog_near: f32,
    fog_far: f32,
    fog_color: u32,
    fog_depth_near: f32,
    fog_depth_far: f32,
    gamma: f32,
};

@group(0) @binding(2) var<uniform> pc: Push;

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

struct VsIn {
    @location(0) position_rhw: vec4<f32>,
    @location(1) color: vec4<f32>,
    @location(2) specular: vec4<f32>,
    @location(3) uv_rhw: vec2<f32>,
    @location(4) uv_affine: vec2<f32>,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) @interpolate(linear) uv_rhw: vec3<f32>,
    @location(2) @interpolate(flat) flags: u32,
    @location(3) @interpolate(flat) alpha_test_func: u32,
    @location(4) @interpolate(flat) alpha_test_reference: f32,
    @location(5) @interpolate(linear) uv_affine: vec2<f32>,
    @location(6) @interpolate(linear) specular: vec3<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    let depth_bias = f32(min(pc.depth_bias_raw, 16u)) / 32768.0;
    out.clip = vec4<f32>(
        in.position_rhw.x,
        in.position_rhw.y,
        in.position_rhw.z + depth_bias - pc.compatibility_depth_offset,
        1.0,
    );
    out.color = in.color;
    out.uv_rhw = vec3<f32>(in.uv_rhw, in.position_rhw.w);
    out.flags = pc.flags;
    out.alpha_test_func = pc.alpha_test_func;
    out.alpha_test_reference = pc.alpha_test_reference;
    out.uv_affine = in.uv_affine;
    out.specular = in.specular.xyz;
    return out;
}

fn alpha_test(func: u32, alpha: f32, reference: f32) -> bool {
    // D3D CMP encoding: 1 NEVER, 2 LESS, 3 EQUAL, 4 LESSEQUAL, 5 GREATER,
    // 6 NOTEQUAL, 7 GREATEREQUAL, 8 ALWAYS.
    switch func {
        case 1u: { return false; }
        case 2u: { return alpha < reference; }
        case 3u: { return abs(alpha - reference) <= 0.00196078443; }
        case 4u: { return alpha <= reference; }
        case 5u: { return alpha > reference; }
        case 6u: { return abs(alpha - reference) > 0.00196078443; }
        case 7u: { return alpha >= reference; }
        case 8u: { return true; }
        default: { return true; }
    }
}

fn fog_color() -> vec3<f32> {
    return vec3<f32>(
        f32((pc.fog_color >> 16u) & 255u),
        f32((pc.fog_color >> 8u) & 255u),
        f32(pc.fog_color & 255u),
    ) / 255.0;
}

fn fog_visibility(rhw: f32) -> f32 {
    if pc.fog_mode == 0u {
        return 1.0;
    }
    var coordinate = 1.0 / max(abs(rhw), 0.000000999999997);
    let depth_range = pc.fog_depth_far - pc.fog_depth_near;
    if (pc.fog_depth_near != 0.0 || pc.fog_depth_far != 1.0) && depth_range > 0.0 {
        coordinate = (coordinate - pc.fog_depth_near) / depth_range;
    }
    if pc.fog_mode == 2u {
        if (pc.fog_near != 0.0 || pc.fog_far != 1.0) && pc.fog_far > pc.fog_near {
            return clamp((pc.fog_far - coordinate) / (pc.fog_far - pc.fog_near), 0.0, 1.0);
        }
        return 1.0;
    }
    if pc.fog_mode == 4u {
        return exp(-max(pc.fog_density * coordinate, 0.0));
    }
    if pc.fog_mode == 8u {
        let x = pc.fog_density * coordinate;
        return exp(-x * x);
    }
    return 1.0;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let rhw = in.uv_rhw.z;
    var uv = in.uv_affine;
    if (in.flags & 4u) != 0u && abs(rhw) > 0.000000999999997 {
        uv = in.uv_rhw.xy / vec2<f32>(rhw);
    }
    let tex_color = textureSample(tex, samp, uv);

    // Flags bit 0: black/transparent colour key discard.
    if (in.flags & 1u) != 0u {
        let rgb_black = tex_color.r <= 0.00196078443
            || tex_color.g <= 0.00196078443
            || tex_color.b <= 0.00196078443;
        if tex_color.a <= 0.001 || rgb_black {
            discard;
        }
    }

    // Flags bit 1: D3D alpha test.
    if (in.flags & 2u) != 0u {
        if !alpha_test(in.alpha_test_func, tex_color.a, in.alpha_test_reference) {
            discard;
        }
    }

    var result_color = in.color * tex_color;

    // Flags bit 5: discard fully transparent fragments.
    if (in.flags & 32u) != 0u && result_color.a == 0.0 {
        discard;
    }

    // Flags bit 3: add specular, clamp.
    if (in.flags & 8u) != 0u {
        result_color = vec4<f32>(min(result_color.rgb + in.specular, vec3<f32>(1.0)), result_color.a);
    }

    if result_color.a < 0.005 && (result_color.r + result_color.g + result_color.b) < 0.005 {
        discard;
    }

    if pc.fog_mode != 0u {
        let visibility = fog_visibility(rhw);
        result_color = vec4<f32>(mix(fog_color(), result_color.rgb, vec3<f32>(visibility)), result_color.a);
    }

    if pc.gamma != 1.0 {
        result_color = vec4<f32>(
            pow(clamp(result_color.rgb, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / max(pc.gamma, 0.25))),
            result_color.a,
        );
    }

    // Flags bit 4: force opaque output.
    if (in.flags & 16u) != 0u {
        result_color.a = 1.0;
    }

    return result_color;
}
