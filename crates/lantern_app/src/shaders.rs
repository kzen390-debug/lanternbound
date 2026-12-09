use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderRef, ShaderType};
use bevy::sprite::{AlphaMode2d, Material2d, Material2dPlugin};

pub const LANTERN_WORLD_SHADER: Handle<Shader> =
    Handle::weak_from_u128(0x7c5a_3e21_8b44_4d12_9a10_2e6f_1c0b_8d42);

pub const LANTERN_WORLD_WGSL: &str = r#"
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct LanternUniforms {
    // xy = player lantern world pos, z = lantern radius, w = pulse strength (0..1)
    lantern_pos_radius: vec4<f32>,
    // rgb = lantern elemental color, w = ambient light level
    lantern_color_ambient: vec4<f32>,
    // xy = beacon world pos, z = time in seconds, w = is_battle_mode (0 or 1)
    beacon_pos_time: vec4<f32>,
    // xy = uv offset, zw = uv size in atlas
    uv_rect: vec4<f32>,
    // x = water_mode, y = wind_sway, z = hit_flash (0..1), w = bind_swirl (0..1)
    flags_fx: vec4<f32>,
};

@group(2) @binding(0) var<uniform> u: LanternUniforms;
@group(2) @binding(1) var albedo_tex: texture_2d<f32>;
@group(2) @binding(2) var albedo_samp: sampler;
@group(2) @binding(3) var normal_tex: texture_2d<f32>;
@group(2) @binding(4) var normal_samp: sampler;
@group(2) @binding(5) var emissive_tex: texture_2d<f32>;
@group(2) @binding(6) var emissive_samp: sampler;

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let time = u.beacon_pos_time.z;
    var local_uv = mesh.uv;

    // Gentle tree/foliage canopy wind-sway (anchored firmly at bottom trunk/roots)
    if (u.flags_fx.y > 0.5) {
        let sway_factor = clamp(1.0 - local_uv.y, 0.0, 1.0);
        let sway_sq = sway_factor * sway_factor;
        let wave = sin(time * 2.2 + mesh.world_position.x * 0.015 + mesh.world_position.y * 0.01) * 0.028 * sway_sq;
        local_uv.x = clamp(local_uv.x + wave, 0.005, 0.995);
    }

    // Smooth moonlit pond water ripple distortion
    if (u.flags_fx.x > 0.5) {
        let r1 = sin(local_uv.y * 12.0 + time * 2.4 + mesh.world_position.x * 0.04) * 0.014;
        let r2 = cos(local_uv.x * 10.0 - time * 1.9 + mesh.world_position.y * 0.04) * 0.010;
        local_uv = fract(local_uv + vec2<f32>(r1, r2));
    }

    // Binding capture vortex swirl in battle
    if (u.flags_fx.w > 0.01) {
        let centered = local_uv - vec2<f32>(0.5, 0.5);
        let dist = length(centered);
        let angle = u.flags_fx.w * 4.5 * (1.0 - dist);
        let c = cos(angle);
        let s = sin(angle);
        let rot = vec2<f32>(centered.x * c - centered.y * s, centered.x * s + centered.y * c);
        local_uv = clamp(rot * (1.0 + u.flags_fx.w * 0.30) + vec2<f32>(0.5, 0.5), vec2<f32>(0.0), vec2<f32>(1.0));
    }

    let atlas_uv = u.uv_rect.xy + local_uv * u.uv_rect.zw;
    let albedo = textureSample(albedo_tex, albedo_samp, atlas_uv);
    if (albedo.a < 0.06) {
        discard;
    }

    let norm_sample = textureSample(normal_tex, normal_samp, atlas_uv);
    let raw_n = norm_sample.rgb * 2.0 - vec3<f32>(1.0, 1.0, 1.0);
    let n_len = max(length(raw_n), 0.001);
    let normal = raw_n / n_len;
    let emissive = textureSample(emissive_tex, emissive_samp, atlas_uv);

    var final_rgb = albedo.rgb;

    if (u.beacon_pos_time.w > 0.5) {
        // Battle studio lighting: clean warm rim + crisp shading
        let key_dir = normalize(vec3<f32>(-0.32, 0.52, 0.79));
        let ndotl = max(dot(normal, key_dir), 0.45);
        let rim = pow(clamp(1.0 - normal.z, 0.0, 1.0), 1.8) * 0.25;
        final_rgb = albedo.rgb * (0.68 + ndotl * 0.42) + u.lantern_color_ambient.rgb * rim;
        final_rgb += emissive.rgb * (0.55 + sin(time * 3.5) * 0.12);
    } else {
        // Overworld dynamic Soul-Lantern + Oakhaven Beacon firelight
        let world_xy = mesh.world_position.xy;
        let flicker = 1.0 + sin(time * 5.2) * 0.03 + cos(time * 9.1) * 0.018;

        // Light 1: Rowan's Soul-Lantern
        let l_vec = vec3<f32>(u.lantern_pos_radius.xy - world_xy, 46.0);
        let l_dist = length(l_vec.xy);
        let l_rad = u.lantern_pos_radius.z * flicker;
        let l_atten = clamp(1.0 - (l_dist / max(l_rad, 1.0)), 0.0, 1.0);
        let l_smooth = l_atten * l_atten * (3.0 - 2.0 * l_atten);
        let l_dir = normalize(l_vec);
        let l_ndotl = max(dot(normal, l_dir), 0.45);
        let lantern_contrib = u.lantern_color_ambient.rgb * l_smooth * l_ndotl * (0.85 + u.lantern_pos_radius.w * 0.45);

        // Light 2: Central Oakhaven Beacon Brazier
        let b_vec = vec3<f32>(u.beacon_pos_time.xy - world_xy, 48.0);
        let b_dist = length(b_vec.xy);
        let b_atten = clamp(1.0 - (b_dist / (185.0 * flicker)), 0.0, 1.0);
        let b_smooth = b_atten * b_atten;
        let b_dir = normalize(b_vec);
        let b_ndotl = max(dot(normal, b_dir), 0.45);
        let beacon_contrib = vec3<f32>(1.0, 0.74, 0.36) * b_smooth * b_ndotl * 0.85;

        // Balanced twilight ambient base (clear, rich, never muddy or overblown)
        let amb_level = u.lantern_color_ambient.w;
        let ambient = vec3<f32>(0.48, 0.53, 0.66) * amb_level;

        final_rgb = albedo.rgb * (ambient + lantern_contrib + beacon_contrib);

        // Smooth moonlit water specular shimmer
        if (u.flags_fx.x > 0.5) {
            let shimmer = sin(world_xy.x * 0.16 + time * 2.8) * cos(world_xy.y * 0.14 - time * 2.1);
            let spec = smoothstep(0.58, 0.96, shimmer) * (0.14 + l_smooth * 0.28);
            final_rgb += mix(vec3<f32>(0.52, 0.86, 0.96), u.lantern_color_ambient.rgb, l_smooth) * spec;
        }

        // Smooth, clamped emissive glow (fire, lantern core, cottage window)
        let pulse_glow = 0.65 + u.lantern_pos_radius.w * 0.35 + sin(time * 4.0) * 0.08;
        final_rgb += emissive.rgb * pulse_glow;
    }

    // Hit-stop white impact flash & golden bind shimmer
    if (u.flags_fx.z > 0.01) {
        final_rgb = mix(final_rgb, vec3<f32>(1.0, 0.97, 0.88), u.flags_fx.z);
    }
    if (u.flags_fx.w > 0.01) {
        final_rgb = mix(final_rgb, vec3<f32>(1.0, 0.82, 0.32), u.flags_fx.w * 0.70);
    }

    // Clamp to strict [0, 1] SDR range so mobile GPUs NEVER produce HDR wrap/flicker artifacts
    final_rgb = clamp(final_rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(final_rgb, albedo.a);
}
"#;

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct LanternUniforms {
    pub lantern_pos_radius: Vec4,
    pub lantern_color_ambient: Vec4,
    pub beacon_pos_time: Vec4,
    pub uv_rect: Vec4,
    pub flags_fx: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct LanternWorldMaterial {
    #[uniform(0)]
    pub params: LanternUniforms,
    #[texture(1)]
    #[sampler(2)]
    pub albedo: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub normal: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    pub emissive: Handle<Image>,
}

impl Material2d for LanternWorldMaterial {
    fn fragment_shader() -> ShaderRef {
        LANTERN_WORLD_SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

pub struct LanternShaderPlugin;

impl Plugin for LanternShaderPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(
            &LANTERN_WORLD_SHADER,
            Shader::from_wgsl(LANTERN_WORLD_WGSL, "lantern_world.wgsl"),
        );
        app.add_plugins(Material2dPlugin::<LanternWorldMaterial>::default());
    }
}
