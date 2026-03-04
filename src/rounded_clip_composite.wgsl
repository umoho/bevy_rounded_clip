#import bevy_ui::ui_vertex_output::UiVertexOutput

@group(1) @binding(0)
var content_texture: texture_2d<f32>;
@group(1) @binding(1)
var content_sampler: sampler;
@group(1) @binding(2)
var<uniform> feather_px: vec4<f32>;
@group(1) @binding(3)
var<uniform> radius_px: vec4<f32>;
@group(1) @binding(4)
var<uniform> panel_size_px: vec4<f32>;

fn sd_rounded_box(point: vec2<f32>, size: vec2<f32>, corner_radii: vec4<f32>) -> f32 {
    let rs = select(corner_radii.xy, corner_radii.wz, 0.0 < point.y);
    let radius = select(rs.x, rs.y, 0.0 < point.x);
    let corner_to_point = abs(point) - 0.5 * size;
    let q = corner_to_point + radius;
    let l = length(max(q, vec2(0.0)));
    let m = min(max(q.x, q.y), 0.0);
    return l + m - radius;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let tex = textureSample(content_texture, content_sampler, in.uv);
    let size = panel_size_px.xy;
    let point = in.uv * size - 0.5 * size;
    let d = sd_rounded_box(point, size, radius_px);
    if d > 0.0 {
        discard;
    }
    // 在圆角内强制不透明输出, 避免 RTT alpha 混合把文字吃掉.
    return vec4<f32>(tex.rgb, 1.0);
}
