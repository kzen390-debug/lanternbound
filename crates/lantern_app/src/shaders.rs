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

    // Foliage wind-sway displacement (strongest at top of tile, anchored at bottom)
    if (u.flags_fx.y > 0.5) {
        let sway_factor = clamp(1.0 - local_uv.y, 0.0, 1.0);
        let wave = sin(time * 3.1 + mesh.world_position.x * 0.09 + mesh.world_position.y * 0.05) * 0.055 * sway_factor;
        local_uv.x = clamp(local_uv.x + wave, 0.01, 0.99);
    }

    // Planar water ripple distortion
    if (u.flags_fx.x > 0.5) {
        let r1 = sin(local_uv.y * 18.0 + time * 3.4 + mesh.world_position.x * 0.07) * 0.025;
        let r2 = cos(local_uv.x * 14.0 - time * 2.6 + mesh.world_position.y * 0.07) * 0.015;
        local_uv = clamp(local_uv + vec2<f32>(r1, r2), vec2<f32>(0.01), vec2<f32>(0.99));
    }

    // Binding capture vortex swirl in battle
    if (u.flags_fx.w > 0.01) {
        let centered = local_uv - vec2<f32>(0.5, 0.5);
        let dist = length(centered);
        let angle = u.flags_fx.w * 5.0 * (1.0 - dist);
        let c = cos(angle);
        let s = sin(angle);
        let rot = vec2<f32>(centered.x * c - centered.y * s, centered.x * s + centered.y * c);
        local_uv = rot * (1.0 + u.flags_fx.w * 0.35) + vec2<f32>(0.5, 0.5);
    }

    let atlas_uv = u.uv_rect.xy + local_uv * u.uv_rect.zw;
    let albedo = textureSample(albedo_tex, albedo_samp, atlas_uv);
    if (albedo.a < 0.05) {
        discard;
    }

    let norm_sample = textureSample(normal_tex, normal_samp, atlas_uv);
    let normal = normalize(norm_sample.rgb * 2.0 - vec3<f32>(1.0, 1.0, 1.0));
    let emissive = textureSample(emissive_tex, emissive_samp, atlas_uv);

    var final_rgb = albedo.rgb;

    if (u.beacon_pos_time.w > 0.5) {
        // Battle studio lighting: warm rim + crisp normal shading
        let key_dir = normalize(vec3<f32>(-0.35, 0.55, 0.76));
        let ndotl = max(dot(normal, key_dir), 0.35);
        let rim = pow(clamp(1.0 - normal.z, 0.0, 1.0), 1.6) * 0.35;
        final_rgb = albedo.rgb * (0.62 + ndotl * 0.55) + u.lantern_color_ambient.rgb * rim;
        final_rgb += emissive.rgb * (0.95 + sin(time * 5.0) * 0.25);
    } else {
        // Overworld 2D Normal-Mapped Dynamic Soul-Lantern + Oakhaven Beacon Lighting
        let world_xy = mesh.world_position.xy;
        let flicker = 1.0 + sin(time * 7.5) * 0.045 + cos(time * 13.0) * 0.025;

        // Light 1: Rowan's Soul-Lantern
        let l_vec = vec3<f32>(u.lantern_pos_radius.xy - world_xy, 38.0);
        let l_dist = length(l_vec.xy);
        let l_rad = u.lantern_pos_radius.z * flicker;
        let l_atten = clamp(1.0 - (l_dist / max(l_rad, 1.0)), 0.0, 1.0);
        let l_smooth = l_atten * l_atten * (3.0 - 2.0 * l_atten);
        let l_dir = normalize(l_vec);
        let l_ndotl = max(dot(normal, l_dir), 0.22);
        let lantern_contrib = u.lantern_color_ambient.rgb * l_smooth * l_ndotl * (1.35 + u.lantern_pos_radius.w * 0.75);

        // Light 2: Oakhaven Beacon Shrine
        let b_vec = vec3<f32>(u.beacon_pos_time.xy - world_xy, 42.0);
        let b_dist = length(b_vec.xy);
        let b_atten = clamp(1.0 - (b_dist / (155.0 * flicker)), 0.0, 1.0);
        let b_smooth = b_atten * b_atten;
        let b_dir = normalize(b_vec);
        let b_ndotl = max(dot(normal, b_dir), 0.25);
        let beacon_contrib = vec3<f32>(1.0, 0.72, 0.34) * b_smooth * b_ndotl * 1.15;

        // Twilight ambient base (rich cool indigo-teal shadow)
        let amb_level = u.lantern_color_ambient.w;
        let ambient = vec3<f32>(0.34, 0.39, 0.54) * amb_level;

        final_rgb = albedo.rgb * (ambient + lantern_contrib + beacon_contrib);

        // Water specular reflection from Soul-Lantern
        if (u.flags_fx.x > 0.5) {
            let shimmer = sin(world_xy.x * 0.35 + time * 4.5) * cos(world_xy.y * 0.28 - time * 3.2);
            let spec = smoothstep(0.45, 0.95, shimmer) * (0.18 + l_smooth * 0.55);
            final_rgb += mix(vec3<f32>(0.45, 0.88, 0.96), u.lantern_color_ambient.rgb, l_smooth) * spec;
        }

        // Emissive HDR-like glow (windows, Soul-Lantern core, Beacon flame, Dusk Runes)
        let pulse_glow = 1.25 + u.lantern_pos_radius.w * 0.95 + sin(time * 4.2) * 0.15;
        final_rgb += emissive.rgb * pulse_glow;
    }

    // Hit-stop white impact flash & golden bind shimmer
    if (u.flags_fx.z > 0.01) {
        final_rgb = mix(final_rgb, vec3<f32>(1.0, 0.97, 0.88), u.flags_fx.z);
    }
    if (u.flags_fx.w > 0.01) {
        final_rgb = mix(final_rgb, vec3<f32>(1.0, 0.82, 0.32), u.flags_fx.w * 0.75);
    }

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
