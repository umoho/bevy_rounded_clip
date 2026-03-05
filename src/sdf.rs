use bevy::math::{Vec2, Vec4};
use bevy::ui::ResolvedBorderRadius;

/// 计算点到统一圆角矩形边界的有符号距离.
///
/// 约定:
/// - 负值表示点在形状内部.
/// - 正值表示点在形状外部.
/// - 0 表示点在边界上.
pub(crate) fn sd_rounded_rect_uniform(local_point: Vec2, size: Vec2, radius: f32) -> f32 {
    let half = size * 0.5;
    let r = radius.max(0.0).min(half.min_element());
    let q = local_point.abs() - half + Vec2::splat(r);
    q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - r
}

/// 计算点到四角可独立圆角矩形边界的有符号距离.
///
/// 半径顺序为 top_left, top_right, bottom_right, bottom_left.
pub(crate) fn sd_rounded_rect(local_point: Vec2, size: Vec2, corner_radii: Vec4) -> f32 {
    let half = size * 0.5;
    let max_r = half.min_element();
    let radii = Vec4::new(
        corner_radii.x.max(0.0).min(max_r),
        corner_radii.y.max(0.0).min(max_r),
        corner_radii.z.max(0.0).min(max_r),
        corner_radii.w.max(0.0).min(max_r),
    );

    let rs = if local_point.y > 0.0 {
        Vec2::new(radii.x, radii.y)
    } else {
        Vec2::new(radii.w, radii.z)
    };
    let radius = if local_point.x > 0.0 { rs.y } else { rs.x };

    let q = local_point.abs() - half + Vec2::splat(radius);
    q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - radius
}

/// 把 Bevy 的解析圆角转成 SDF 使用的 vec4 顺序.
pub(crate) fn resolved_radius_to_vec4(radius: ResolvedBorderRadius) -> Vec4 {
    Vec4::new(
        radius.top_left,
        radius.top_right,
        radius.bottom_right,
        radius.bottom_left,
    )
}

#[cfg(test)]
mod tests {
    use super::sd_rounded_rect_uniform;
    use approx::assert_relative_eq;
    use bevy::math::Vec2;

    #[test]
    fn center_is_inside() {
        let d = sd_rounded_rect_uniform(Vec2::ZERO, Vec2::new(100.0, 40.0), 8.0);
        assert!(d < 0.0);
    }

    #[test]
    fn far_corner_is_outside() {
        let d = sd_rounded_rect_uniform(Vec2::new(60.0, 30.0), Vec2::new(100.0, 40.0), 8.0);
        assert!(d > 0.0);
    }

    #[test]
    fn boundary_is_close_to_zero() {
        let d = sd_rounded_rect_uniform(Vec2::new(50.0, 0.0), Vec2::new(100.0, 40.0), 8.0);
        assert_relative_eq!(d, 0.0, epsilon = 1e-5);
    }
}
