use bevy::prelude::*;
use bevy::camera::NormalizedRenderTarget;
use bevy::picking::pointer::{PointerId, PointerLocation};
use bevy_rounded_clip::{RoundedClip, RoundedClipPlugin};

/// 面板内按钮标记.
#[derive(Component)]
struct InsideButton;

/// 面板外按钮标记.
#[derive(Component)]
struct OutsideButton;

/// 面板内点击计数文本.
#[derive(Component)]
struct InsideCountText;

/// 面板外点击计数文本.
#[derive(Component)]
struct OutsideCountText;

/// 面板内状态文本.
#[derive(Component)]
struct InsideStateText;

/// 面板外状态文本.
#[derive(Component)]
struct OutsideStateText;

/// 示例里的圆角面板标记.
#[derive(Component)]
struct DemoRoundedPanel;

/// 点击计数状态.
#[derive(Resource, Default)]
struct ClickCounts {
    inside: u32,
    outside: u32,
}

/// 按钮交互状态.
#[derive(Resource, Default)]
struct ButtonStates {
    inside_hovered: bool,
    inside_pressed: bool,
    outside_hovered: bool,
    outside_pressed: bool,
}

/// hover 去抖状态.
#[derive(Resource, Default)]
struct HoverDebounce {
    inside_hovered: bool,
    outside_hovered: bool,
    outside_over_cooldown: u8,
    inside_out_confirm_frames: u8,
}

const OVER_COOLDOWN_FRAMES: u8 = 2;
const INSIDE_OUT_CONFIRM_FRAMES: u8 = 2;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(RoundedClipPlugin)
        .init_resource::<ClickCounts>()
        .init_resource::<ButtonStates>()
        .init_resource::<HoverDebounce>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                update_hover_from_geometry,
                sync_button_visuals,
                sync_debug_texts,
            ),
        )
        .run();
}

fn setup(mut commands: Commands) {
    commands.insert_resource(ClearColor(Color::srgb(0.04, 0.09, 0.18)));
    commands.spawn(Camera2d);

    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(12)),
                row_gap: px(8),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("RTT interaction check: click outside button, then inside button"),
                TextFont {
                    font_size: 15.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.95, 1.0)),
            ));
            root.spawn((
                Text::new("Note: inside button interaction is expected to be limited in current RTT MVP"),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgb(0.75, 0.88, 1.0)),
            ));

            root.spawn((
                OutsideCountText,
                Text::new("outside button clicks: 0"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.75, 1.0, 0.75)),
            ));

            root.spawn((
                InsideCountText,
                Text::new("inside button clicks: 0"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.65, 0.95, 1.0)),
            ));
            root.spawn((
                OutsideStateText,
                Text::new("outside state: hover=false, pressed=false"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.88, 0.95, 1.0)),
            ));
            root.spawn((
                InsideStateText,
                Text::new("inside state: hover=false, pressed=false"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.88, 0.95, 1.0)),
            ));
            root.spawn((
                OutsideButton,
                Interaction::default(),
                Node {
                    width: px(220),
                    height: px(42),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.16, 0.36, 0.2)),
            ))
            .observe(on_outside_over_set)
            .observe(on_outside_out_set)
            .observe(on_outside_press)
            .observe(on_outside_release)
            .observe(on_outside_cancel)
            .observe(on_outside_click)
            .with_children(|button| {
                button.spawn((
                    Text::new("Outside Button"),
                    TextFont {
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    Pickable::IGNORE,
                ));
            });

            root.spawn((
                Node {
                    width: percent(100),
                    flex_grow: 1.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|center| {
                center
                    .spawn((
                        DemoRoundedPanel,
                        Node {
                            width: px(420),
                            height: px(280),
                            border_radius: BorderRadius::all(px(26)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.13, 0.15, 0.19)),
                        RoundedClip::default(),
                    ))
                    .with_children(|panel| {
                        panel
                            .spawn((
                                Node {
                                    width: percent(100),
                                    height: percent(100),
                                    justify_content: JustifyContent::Start,
                                    align_items: AlignItems::Start,
                                    padding: UiRect::all(px(12)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.95, 0.45, 0.7)),
                            ))
                            .with_children(|content| {
                                content
                                    .spawn((
                                        InsideButton,
                                        Interaction::default(),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            right: px(-30),
                                            bottom: px(-10),
                                            width: px(288),
                                            height: px(58),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            border_radius: BorderRadius::all(px(8)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(0.45, 0.22, 0.72)),
                                    ))
                                    .observe(on_inside_over_set)
                                    .observe(on_inside_out_set)
                                    .observe(on_inside_press)
                                    .observe(on_inside_release)
                                    .observe(on_inside_cancel)
                                    .observe(on_inside_click)
                                    .with_children(|button| {
                                        button.spawn((
                                            Text::new("INSIDE PANEL BUTTON"),
                                            TextFont {
                                                font_size: 22.0,
                                                ..default()
                                            },
                                            TextColor(Color::WHITE),
                                            Pickable::IGNORE,
                                        ));
                                    });
                            }); // 结束 content 子节点
                    }); // 结束 panel 子节点
            }); // 结束 center 子节点
        }); // 结束 root 子节点
}

/// 鼠标按下时设置面板内按钮按压状态.
fn on_inside_press(_trigger: On<Pointer<Press>>, mut states: ResMut<ButtonStates>) {
    states.inside_pressed = true;
}

/// 指针进入面板内按钮时设置 hover 状态.
fn on_inside_over_set(_trigger: On<Pointer<Over>>, mut hover: ResMut<HoverDebounce>) {
    hover.inside_hovered = true;
    hover.inside_out_confirm_frames = 0;
}

/// 指针离开面板内按钮时清理 hover 状态.
fn on_inside_out_set(_trigger: On<Pointer<Out>>, mut hover: ResMut<HoverDebounce>) {
    hover.inside_out_confirm_frames = INSIDE_OUT_CONFIRM_FRAMES;
}

/// 鼠标释放时清理面板内按钮按压状态.
fn on_inside_release(_trigger: On<Pointer<Release>>, mut states: ResMut<ButtonStates>) {
    states.inside_pressed = false;
}

/// 指针取消时清理面板内按钮状态.
fn on_inside_cancel(_trigger: On<Pointer<Cancel>>, mut states: ResMut<ButtonStates>) {
    states.inside_pressed = false;
}

/// 点击面板内按钮后增加计数并设置按下态颜色.
fn on_inside_click(
    _trigger: On<Pointer<Click>>,
    mut counts: ResMut<ClickCounts>,
) {
    counts.inside += 1;
}

/// 鼠标按下时设置面板外按钮按压状态.
fn on_outside_press(_trigger: On<Pointer<Press>>, mut states: ResMut<ButtonStates>) {
    states.outside_pressed = true;
}

/// 指针进入面板外按钮时设置 hover 状态.
fn on_outside_over_set(_trigger: On<Pointer<Over>>, mut hover: ResMut<HoverDebounce>) {
    if hover.outside_over_cooldown > 0 {
        return;
    }
    hover.outside_hovered = true;
}

/// 指针离开面板外按钮时清理 hover 状态.
fn on_outside_out_set(_trigger: On<Pointer<Out>>, mut hover: ResMut<HoverDebounce>) {
    hover.outside_hovered = false;
    hover.outside_over_cooldown = OVER_COOLDOWN_FRAMES;
}

/// 鼠标释放时清理面板外按钮按压状态.
fn on_outside_release(_trigger: On<Pointer<Release>>, mut states: ResMut<ButtonStates>) {
    states.outside_pressed = false;
}

/// 指针取消时清理面板外按钮状态.
fn on_outside_cancel(_trigger: On<Pointer<Cancel>>, mut states: ResMut<ButtonStates>) {
    states.outside_pressed = false;
}

/// 点击面板外按钮后增加计数并设置按下态颜色.
fn on_outside_click(
    _trigger: On<Pointer<Click>>,
    mut counts: ResMut<ClickCounts>,
) {
    counts.outside += 1;
}

/// 根据状态统一刷新按钮颜色.
fn sync_button_visuals(
    states: Res<ButtonStates>,
    mut buttons: Query<
        (
            &mut BackgroundColor,
            Option<&InsideButton>,
            Option<&OutsideButton>,
        ),
    >,
) {
    for (mut color, inside, outside) in &mut buttons {
        if inside.is_some() {
            color.0 = if states.inside_pressed {
                Color::srgb(0.78, 0.78, 0.24)
            } else if states.inside_hovered {
                Color::srgb(0.56, 0.3, 0.86)
            } else {
                Color::srgb(0.45, 0.22, 0.72)
            };
        } else if outside.is_some() {
            color.0 = if states.outside_pressed {
                Color::srgb(0.78, 0.78, 0.24)
            } else if states.outside_hovered {
                Color::srgb(0.34, 0.42, 0.62)
            } else {
                Color::srgb(0.16, 0.36, 0.2)
            };
        }
    }
}

/// 同步点击计数与 hover/pressed 文本.
fn sync_debug_texts(
    counts: Res<ClickCounts>,
    states: Res<ButtonStates>,
    mut texts: ParamSet<(
        Query<&mut Text, With<InsideCountText>>,
        Query<&mut Text, With<OutsideCountText>>,
        Query<&mut Text, With<InsideStateText>>,
        Query<&mut Text, With<OutsideStateText>>,
    )>,
) {
    if !counts.is_changed() && !states.is_changed() {
        return;
    }

    if let Ok(mut text) = texts.p0().single_mut() {
        text.0 = format!("inside button clicks: {}", counts.inside);
    }
    if let Ok(mut text) = texts.p1().single_mut() {
        text.0 = format!("outside button clicks: {}", counts.outside);
    }
    if let Ok(mut text) = texts.p2().single_mut() {
        text.0 = format!(
            "inside state: hover={}, pressed={}",
            states.inside_hovered, states.inside_pressed
        );
    }
    if let Ok(mut text) = texts.p3().single_mut() {
        text.0 = format!(
            "outside state: hover={}, pressed={}",
            states.outside_hovered, states.outside_pressed
        );
    }
}

/// 每帧按几何关系更新 hover 状态, 避免 RTT 下 `Pointer<Over/Out>` 抖动干扰.
fn update_hover_from_geometry(
    pointers: Query<(&PointerId, &PointerLocation)>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut hover: ResMut<HoverDebounce>,
    mut states: ResMut<ButtonStates>,
) {
    let (window_pointer, image_pointer) = resolve_pointer_positions(&pointers);

    if hover.outside_over_cooldown > 0 {
        hover.outside_over_cooldown -= 1;
    }

    // 关键兜底: 一旦 RTT image pointer 消失, 立即清 inside hover, 防止右/下移出后卡住.
    if image_pointer.is_none() && !mouse_buttons.pressed(MouseButton::Left) {
        hover.inside_hovered = false;
        hover.inside_out_confirm_frames = 0;
    }

    // outside 走 window pointer, 丢失时清空.
    if window_pointer.is_none() && !mouse_buttons.pressed(MouseButton::Left) {
        hover.outside_hovered = false;
        hover.outside_over_cooldown = OVER_COOLDOWN_FRAMES;
    }

    // inside 仅用 Out 延迟确认清理, 防止边界单帧闪烁.
    if hover.inside_out_confirm_frames > 0 {
        hover.inside_out_confirm_frames -= 1;
        if hover.inside_out_confirm_frames == 0 {
            hover.inside_hovered = false;
        }
    }

    states.inside_hovered = hover.inside_hovered;
    states.outside_hovered = hover.outside_hovered;

    if !states.inside_hovered && !mouse_buttons.pressed(MouseButton::Left) {
        states.inside_pressed = false;
    }
    if !states.outside_hovered && !mouse_buttons.pressed(MouseButton::Left) {
        states.outside_pressed = false;
    }
}

/// 从 PointerLocation 中提取 window/image 两套坐标.
///
/// - window: 鼠标在主窗口目标上的位置.
/// - image: RTT display pointer 在 image target 上的位置.
fn resolve_pointer_positions(
    pointers: &Query<(&PointerId, &PointerLocation)>,
) -> (Option<Vec2>, Option<Vec2>) {
    let mut window_position = None;
    let mut image_position = None;

    for (pointer_id, pointer_location) in pointers {
        let Some(location) = pointer_location.location.as_ref() else {
            continue;
        };
        match location.target {
            NormalizedRenderTarget::Window(_) => {
                if pointer_id.is_mouse() {
                    window_position = Some(location.position);
                }
            }
            NormalizedRenderTarget::Image(_) => {
                image_position = Some(location.position);
            }
            _ => {}
        }
    }

    (window_position, image_position)
}
