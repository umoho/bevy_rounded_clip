use bevy::prelude::*;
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

/// 点击计数状态.
#[derive(Resource, Default)]
struct ClickCounts {
    inside: u32,
    outside: u32,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(RoundedClipPlugin)
        .init_resource::<ClickCounts>()
        .add_systems(Startup, setup)
        .add_systems(Update, (collect_clicks, sync_count_texts))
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
                TextColor(Color::srgb(0.95, 0.8, 0.6)),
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
                OutsideButton,
                Button,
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
            .with_children(|button| {
                button.spawn((
                    Text::new("Outside Button"),
                    TextFont {
                        font_size: 15.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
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
                                        Button,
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
                                    ));

                                content.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        right: px(-30),
                                        bottom: px(-10),
                                        width: px(288),
                                        height: px(58),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    Text::new("INSIDE PANEL BUTTON"),
                                    TextFont {
                                        font_size: 22.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            }); // 结束 content 子节点
                    }); // 结束 panel 子节点
            }); // 结束 center 子节点
        }); // 结束 root 子节点
}

fn collect_clicks(
    mut interactions: Query<
        (
            &Interaction,
            Option<&InsideButton>,
            Option<&OutsideButton>,
            &mut BackgroundColor,
        ),
        (Changed<Interaction>, With<Button>),
    >,
    mut counts: ResMut<ClickCounts>,
) {
    for (interaction, inside, outside, mut background) in &mut interactions {
        match *interaction {
            Interaction::Pressed => {
                if inside.is_some() {
                    counts.inside += 1;
                }
                if outside.is_some() {
                    counts.outside += 1;
                }
                background.0 = Color::srgb(0.78, 0.78, 0.24);
            }
            Interaction::Hovered => {
                background.0 = Color::srgb(0.34, 0.42, 0.62);
            }
            Interaction::None => {
                if inside.is_some() {
                    background.0 = Color::srgb(0.45, 0.22, 0.72);
                } else if outside.is_some() {
                    background.0 = Color::srgb(0.16, 0.36, 0.2);
                }
            }
        }
    }
}

fn sync_count_texts(
    counts: Res<ClickCounts>,
    mut texts: ParamSet<(
        Query<&mut Text, With<InsideCountText>>,
        Query<&mut Text, With<OutsideCountText>>,
    )>,
) {
    if !counts.is_changed() {
        return;
    }

    if let Ok(mut text) = texts.p0().single_mut() {
        text.0 = format!("inside button clicks: {}", counts.inside);
    }
    if let Ok(mut text) = texts.p1().single_mut() {
        text.0 = format!("outside button clicks: {}", counts.outside);
    }
}
