// NFS4 THRASH-compatible vertex shader.
//
// The original game hands the renderer *pre-transformed* vertices (D3D
// TLVertex: screen-space XYZ, RHW, diffuse colour, specular, UV). This shader
// reproduces that contract on Vulkan:
//   * x,y are pixels in a top-left origin screen space
//   * z is the depth value in [0, 1] (Vulkan convention)
//   * rhw is 1/w, used to rebuild a perspective-correct clip position
//
// Colour is packed exactly like D3DCOLOR (0xAARRGGBB).

struct Push {
    viewport: vec2<f32>,
    _pad: vec2<f32>,
    tint: vec4<f32>,
    /// x = depth bias (NDC), y = gamma, z = alpha reference, w = alpha func.
    params: vec4<f32>,
    fog_color: vec4<f32>,
    /// x = mode (0 linear, 1 exp, 2 exp2), y = density, z = near, w = far.
    fog_params: vec4<f32>,
};

@group(0) @binding(2) var<uniform> push: Push;

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

struct VsIn {
    @location(0) pos: vec3<f32>,
    @location(1) rhw: f32,
    @location(2) color: u32,
    @location(3) specular: u32,
    @location(4) uv: vec2<f32>,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    /// View-space distance (clip w) for GPU fog.
    @location(2) fog_w: f32,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    // Vulkan NDC: x right, y down, z 0..1.
    let ndc_x = in.pos.x / push.viewport.x * 2.0 - 1.0;
    let ndc_y = in.pos.y / push.viewport.y * 2.0 - 1.0;
    let w = select(1.0, 1.0 / in.rhw, abs(in.rhw) > 0.000000001);
    let z = (in.pos.z + push.params.x) * w;
    out.clip = vec4<f32>(ndc_x * w, ndc_y * w, z, w);
    out.uv = in.uv;
    out.fog_w = w;
    let a = f32((in.color >> 24u) & 255u) / 255.0;
    let r = f32((in.color >> 16u) & 255u) / 255.0;
    let g = f32((in.color >> 8u) & 255u) / 255.0;
    let b = f32(in.color & 255u) / 255.0;
    out.color = vec4<f32>(r, g, b, a);
    return out;
}

fn alpha_pass(func: u32, a: f32, reference: f32) -> bool {
    // D3D CMP_* encoding: 1 NEVER, 2 LESS, 3 EQUAL, 4 LESSEQUAL, 5 GREATER,
    // 6 NOTEQUAL, 7 GREATEREQUAL, 8 ALWAYS.
    switch func {
        case 1u: { return false; }
        case 2u: { return a < reference; }
        case 3u: { return abs(a - reference) < 0.0001; }
        case 4u: { return a <= reference; }
        case 5u: { return a > reference; }
        case 6u: { return abs(a - reference) >= 0.0001; }
        case 7u: { return a >= reference; }
        case 8u: { return true; }
        default: { return true; }
    }
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let t = textureSample(tex, samp, in.uv);
    let c = in.color * push.tint;
    var rgb = t.rgb * c.rgb;
    let a = t.a * c.a;
    // Alpha test (vulkana push constants alphaTestFunc/Reference).
    let func = u32(push.params.w);
    if func != 0u && !alpha_pass(func, a, push.params.z) {
        discard;
    }
    // GPU fog (vulkana modes: 1 linear, 2 exp, 3 exp2).
    let fog_mode = u32(push.fog_params.x);
    if fog_mode != 0u {
        let d = in.fog_w;
        let density = push.fog_params.y;
        var vis = 0.0;
        if fog_mode == 1u {
            vis = clamp(
                (d - push.fog_params.z) / max(push.fog_params.w - push.fog_params.z, 1.0),
                0.0,
                1.0,
            );
        } else if fog_mode == 2u {
            vis = 1.0 - exp(-density * d);
        } else if fog_mode == 3u {
            let x = density * d;
            vis = 1.0 - exp(-x * x);
        }
        rgb = mix(rgb, push.fog_color.rgb, clamp(vis, 0.0, 1.0));
    }

    // Gamma (state 46, float bit pattern; 1.0 = off).
    let gamma = push.params.y;
    if gamma != 1.0 && gamma > 0.0 {
        rgb = pow(max(rgb, vec3<f32>(0.0)), vec3<f32>(gamma));
    }
    return vec4<f32>(rgb, a);
}
