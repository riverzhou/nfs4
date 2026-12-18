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
    /// Retail fragment flags; bit 1 alpha test, bit 2 perspective UV.
    flags: u32,
    /// x = fogDepthNear, y = fogDepthFar (retail remaps the fog coordinate with
    /// these before applying the distance curve).
    fog_depth: vec2<f32>,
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
    /// Retail vertex shader has gl_Position.w = 1, so color/specular are
    /// linearly interpolated in screen space.  Keep clip.w=1/rhw for the
    /// project's negative-rhw near-plane clipping convention, but mark these
    /// outputs linear to reproduce retail interpolation.
    @location(1) @interpolate(linear) color: vec4<f32>,
    /// Linearly interpolated rhw (retail fragUvRhw.z); fogCoordinate is
    /// 1 / max(abs(interpolatedRhw), 1e-6).
    @location(2) @interpolate(linear) fog_w: f32,
    @location(3) @interpolate(linear) spec: vec3<f32>,
    /// Screen-space (affine) UV when retail flag bit 2 is clear.
    @location(4) @interpolate(linear) uv_linear: vec2<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    var out: VsOut;
    // Vulkan NDC: x right, y down, z 0..1.
    let ndc_x = in.pos.x / push.viewport.x * 2.0 - 1.0;
    let ndc_y = in.pos.y / push.viewport.y * 2.0 - 1.0;
    let w = select(1.0, 1.0 / in.rhw, abs(in.rhw) > 0.000000001);
    // Retail expands z with fmax(0,z) then fmin(1,z) before the vertex
    // shader adds the depth-bias term.
    let z = (clamp(in.pos.z, 0.0, 1.0) + push.params.x) * w;
    out.clip = vec4<f32>(ndc_x * w, ndc_y * w, z, w);
    out.uv = in.uv;
    out.uv_linear = in.uv;
    out.fog_w = in.rhw;
    let a = f32((in.color >> 24u) & 255u) / 255.0;
    let r = f32((in.color >> 16u) & 255u) / 255.0;
    let g = f32((in.color >> 8u) & 255u) / 255.0;
    let b = f32(in.color & 255u) / 255.0;
    out.color = vec4<f32>(r, g, b, a);
    let s = in.specular;
    out.spec = vec3<f32>(
        f32((s >> 16u) & 255u),
        f32((s >> 8u) & 255u),
        f32(s & 255u),
    ) / 255.0;
    return out;
}

fn alpha_pass(func: u32, a: f32, reference: f32) -> bool {
    // D3D CMP_* encoding: 1 NEVER, 2 LESS, 3 EQUAL, 4 LESSEQUAL, 5 GREATER,
    // 6 NOTEQUAL, 7 GREATEREQUAL, 8 ALWAYS.
    switch func {
        case 1u: { return false; }
        case 2u: { return a < reference; }
        case 3u: { return abs(a - reference) <= 0.00196; }
        case 4u: { return a <= reference; }
        case 5u: { return a > reference; }
        case 6u: { return abs(a - reference) > 0.00196; }
        case 7u: { return a >= reference; }
        case 8u: { return true; }
        default: { return true; }
    }
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let flags = push.flags;
    // Retail flag bit 2: 1 = perspective-correct UV, 0 = affine (screen-space)
    // UV.  The default perspective input is hardware-corrected; uv_linear is
    // explicitly interpolated without perspective division.
    let uv = select(in.uv_linear, in.uv, (flags & 4u) != 0u);
    let t = textureSample(tex, samp, uv);

    // Retail flag bit 0: black/transparent colour key.
    if (flags & 1u) != 0u {
        // Retail 0x100316D0/SPIR-V (shader.frag.spvasm:203-242): the colour
        // key discards only pure black (r <= eps AND g <= eps AND b <= eps),
        // not pixels whose red/green/blue channel alone is near zero.
        let black = t.r <= 0.00196078443
            && t.g <= 0.00196078443
            && t.b <= 0.00196078443;
        if t.a <= 0.001 || black {
            discard;
        }
    }

    // Retail flag bit 1: D3D alpha test on the texture alpha (not the
    // vertex-modulated alpha).
    if (flags & 2u) != 0u {
        let func = u32(push.params.w);
        if func != 0u && !alpha_pass(func, t.a, push.params.z) {
            discard;
        }
    }

    let c = in.color * push.tint;
    var rgb = t.rgb * c.rgb;
    var a = t.a * c.a;

    // Retail flag bit 5: discard fully transparent fragments.
    if (flags & 32u) != 0u && a == 0.0 {
        discard;
    }

    // Retail flag bit 3: add per-vertex specular.
    if (flags & 8u) != 0u {
        rgb = min(rgb + in.spec, vec3<f32>(1.0));
    }

    // GPU fog (vulkana modes: 1 linear, 2 exp, 3 exp2).
    let fog_mode = u32(push.fog_params.x);
    if fog_mode != 0u {
        // Retail: fogCoordinate = 1/|rhw|, then remapped by fogDepthNear/Far.
        var d = 1.0 / max(abs(in.fog_w), 0.000001);
        let near_depth = push.fog_depth.x;
        let far_depth = push.fog_depth.y;
        let depth_range = far_depth - near_depth;
        if ((near_depth != 0.0 || far_depth != 1.0) && depth_range > 0.0) {
            d = (d - near_depth) / depth_range;
        }
        let density = push.fog_params.y;
        var vis = 0.0;
        if fog_mode == 1u {
            // Retail FogVisibility() linear branch: if
            // (near != 0 || far != 1) && (far - near) > 0, visibility =
            // clamp((far - fogCoordinate) / (far - near), 0, 1); otherwise 1.
            let near = push.fog_params.z;
            let far = push.fog_params.w;
            var clear = 1.0;
            if (near != 0.0 || far != 1.0) && (far - near) > 0.0 {
                clear = clamp((far - d) / (far - near), 0.0, 1.0);
            }
            vis = 1.0 - clear;
        } else if fog_mode == 2u {
            // exp(-max(density * d, 0)); vis is the fog amount in our mix.
            vis = 1.0 - exp(-max(density * d, 0.0));
        } else if fog_mode == 3u {
            let x = density * d;
            vis = 1.0 - exp(-x * x);
        }
        rgb = mix(rgb, push.fog_color.rgb, clamp(vis, 0.0, 1.0));
    }

    // Gamma (state 46, float bit pattern; 1.0 = off).  Retail applies the
    // INVERSE exponent: pow(rgb, 1 / max(gamma, 0.25)).
    let gamma = push.params.y;
    if gamma != 1.0 && gamma > 0.0 {
        rgb = pow(
            clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)),
            vec3<f32>(1.0 / max(gamma, 0.25)),
        );
    }
    // Retail flag bit 4: force opaque output.
    if (flags & 16u) != 0u {
        a = 1.0;
    }
    return vec4<f32>(rgb, a);
}
