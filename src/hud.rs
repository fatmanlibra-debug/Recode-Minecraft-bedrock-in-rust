//! On-screen UI: hotbar, crosshair, touch buttons, joystick and debug text.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::blocks::{Atlas, Face, HOTBAR};
use crate::player::{Hotbar, Player};
use crate::sky::TimeOfDay;
use crate::touch::StickVis;

/// Single source of truth for UI geometry, shared by drawing and touch hit-testing.
pub struct Layout {
    pub w: f32,
    pub h: f32,
    pub slots: [Rect; 9],
    pub jump: Rect,
    pub fly: Rect,
    pub down: Rect,
    pub stick_radius: f32,
    pub slot: f32,
}

impl Layout {
    pub fn new(w: f32, h: f32) -> Self {
        let slot = (h * 0.11).clamp(36.0, 64.0);
        let gap = 4.0;
        let total = 9.0 * slot + 8.0 * gap;
        let left = (w - total) / 2.0;
        let top = h - slot - 10.0;
        let mut slots = [Rect::new(0.0, 0.0, 0.0, 0.0); 9];
        for (i, s) in slots.iter_mut().enumerate() {
            let x = left + i as f32 * (slot + gap);
            *s = Rect::new(x, top, x + slot, top + slot);
        }
        let btn = (h * 0.15).clamp(48.0, 84.0);
        let jump = Rect::new(w - btn - 24.0, h - btn - 24.0, w - 24.0, h - 24.0);
        let fly = Rect::new(jump.min.x, jump.min.y - btn - 12.0, jump.max.x, jump.min.y - 12.0);
        let down = Rect::new(jump.min.x - btn - 14.0, jump.min.y, jump.min.x - 14.0, jump.max.y);
        Self {
            w,
            h,
            slots,
            jump,
            fly,
            down,
            stick_radius: (h * 0.16).clamp(40.0, 90.0),
            slot,
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq)]
pub enum HudPart {
    Slot(usize),
    Jump,
    Fly,
    Down,
    CrossH,
    CrossV,
    StickBase,
    StickKnob,
    Label,
    Hint,
    Debug,
}

fn button(commands: &mut Commands, part: HudPart, label: &str) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.35)),
            BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.6)),
            BorderRadius::all(Val::Px(12.0)),
            part,
        ))
        .with_children(|p| {
            p.spawn((
                Text::new(label),
                TextFont { font_size: 15.0, ..default() },
                TextColor(Color::WHITE),
            ));
        });
}

fn text_node(commands: &mut Commands, part: HudPart, size: f32, text: &str) {
    commands.spawn((
        Text::new(text),
        TextFont { font_size: size, ..default() },
        TextColor(Color::WHITE),
        TextLayout::new_with_justify(JustifyText::Center),
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        part,
    ));
}

pub fn spawn_hud(mut commands: Commands, atlas: Res<Atlas>) {
    for (i, block) in HOTBAR.iter().enumerate() {
        commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    border: UiRect::all(Val::Px(3.0)),
                    padding: UiRect::all(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.08, 0.08, 0.08, 0.6)),
                BorderColor(Color::srgba(0.3, 0.3, 0.3, 0.9)),
                HudPart::Slot(i),
            ))
            .with_children(|p| {
                p.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    ImageNode::from_atlas_image(
                        atlas.image.clone(),
                        TextureAtlas {
                            layout: atlas.layout.clone(),
                            index: block.tile(Face::Side),
                        },
                    ),
                ));
            });
    }
    button(&mut commands, HudPart::Jump, "JUMP");
    button(&mut commands, HudPart::Fly, "FLY");
    button(&mut commands, HudPart::Down, "DOWN");
    for part in [HudPart::CrossH, HudPart::CrossV] {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
            part,
        ));
    }
    for part in [HudPart::StickBase, HudPart::StickKnob] {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.15)),
            BorderRadius::MAX,
            part,
        ));
    }
    text_node(&mut commands, HudPart::Label, 20.0, "");
    text_node(
        &mut commands,
        HudPart::Hint,
        16.0,
        "Left: move  |  Right: look  |  Tap: place  |  Hold: break",
    );
    text_node(&mut commands, HudPart::Debug, 14.0, "");
}

fn place(node: &mut Node, r: Rect) {
    node.left = Val::Px(r.min.x);
    node.top = Val::Px(r.min.y);
    node.width = Val::Px(r.width());
    node.height = Val::Px(r.height());
}

pub fn update_hud(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut hotbar: ResMut<Hotbar>,
    stick: Res<StickVis>,
    tod: Res<TimeOfDay>,
    player: Query<(&Transform, &Player)>,
    mut fps: Local<f32>,
    mut nodes: Query<(
        &HudPart,
        &mut Node,
        Option<&mut BackgroundColor>,
        Option<&mut BorderColor>,
        Option<&mut Visibility>,
    )>,
    mut texts: Query<(&HudPart, &mut Text, &mut TextColor)>,
) {
    let Ok(window) = windows.get_single() else { return; };
    let layout = Layout::new(window.width(), window.height());
    let (w, h) = (layout.w, layout.h);
    let (pos, flying) = player
        .get_single()
        .map(|(t, p)| (t.translation, p.flying))
        .unwrap_or((Vec3::ZERO, false));
    let dt = time.delta_secs().max(0.0001);
    *fps = *fps * 0.92 + (1.0 / dt) * 0.08;
    hotbar.label_timer = (hotbar.label_timer - dt).max(0.0);

    for (part, mut node, bg, border, vis) in &mut nodes {
        match *part {
            HudPart::Slot(i) => {
                place(&mut node, layout.slots[i]);
                if let Some(mut b) = border {
                    b.0 = if hotbar.selected == i {
                        Color::WHITE
                    } else {
                        Color::srgba(0.3, 0.3, 0.3, 0.9)
                    };
                }
            }
            HudPart::Jump => place(&mut node, layout.jump),
            HudPart::Fly => {
                place(&mut node, layout.fly);
                if let Some(mut b) = bg {
                    b.0 = if flying {
                        Color::srgba(0.2, 0.7, 0.3, 0.6)
                    } else {
                        Color::srgba(0.0, 0.0, 0.0, 0.35)
                    };
                }
            }
            HudPart::Down => {
                place(&mut node, layout.down);
                if let Some(mut v) = vis {
                    *v = if flying { Visibility::Inherited } else { Visibility::Hidden };
                }
            }
            HudPart::CrossH => place(
                &mut node,
                Rect::new(w / 2.0 - 9.0, h / 2.0 - 1.0, w / 2.0 + 9.0, h / 2.0 + 1.0),
            ),
            HudPart::CrossV => place(
                &mut node,
                Rect::new(w / 2.0 - 1.0, h / 2.0 - 9.0, w / 2.0 + 1.0, h / 2.0 + 9.0),
            ),
            HudPart::StickBase => {
                let r = layout.stick_radius;
                let c = if stick.active { stick.origin } else { Vec2::new(w * 0.13, h * 0.70) };
                place(&mut node, Rect::new(c.x - r, c.y - r, c.x + r, c.y + r));
                if let Some(mut b) = bg {
                    b.0 = Color::srgba(1.0, 1.0, 1.0, if stick.active { 0.2 } else { 0.07 });
                }
            }
            HudPart::StickKnob => {
                let r = layout.stick_radius * 0.45;
                let c = if stick.active { stick.knob } else { Vec2::new(w * 0.13, h * 0.70) };
                place(&mut node, Rect::new(c.x - r, c.y - r, c.x + r, c.y + r));
                if let Some(mut b) = bg {
                    b.0 = Color::srgba(1.0, 1.0, 1.0, if stick.active { 0.45 } else { 0.12 });
                }
            }
            _ => {}
        }
    }

    for (part, mut text, mut color) in &mut texts {
        match *part {
            HudPart::Label => {
                text.0 = hotbar.block().name().to_string();
                color.0 = Color::srgba(1.0, 1.0, 1.0, (hotbar.label_timer / 0.6).clamp(0.0, 1.0));
            }
            HudPart::Hint => {
                let a = (12.0 - time.elapsed_secs()).clamp(0.0, 1.0);
                color.0 = Color::srgba(1.0, 1.0, 1.0, a);
            }
            HudPart::Debug => {
                let t = tod.0;
                let clock = ((t * 24.0 + 6.0) % 24.0) as i32;
                let min = (((t * 24.0 + 6.0) % 1.0) * 60.0) as i32;
                text.0 = format!(
                    "XYZ {:.1} {:.1} {:.1}   {:.0} FPS   {:02}:{:02}{}",
                    pos.x,
                    pos.y,
                    pos.z,
                    *fps,
                    clock,
                    min,
                    if flying { "   FLYING" } else { "" }
                );
                color.0 = Color::srgba(1.0, 1.0, 1.0, 0.85);
            }
            _ => {}
        }
    }
    // Text nodes are positioned through the Node query above only for non-text parts,
    // so position them here.
    for (part, mut node, _, _, _) in &mut nodes {
        match *part {
            HudPart::Label => {
                node.left = Val::Px(w / 2.0 - 150.0);
                node.top = Val::Px(layout.slots[0].min.y - 30.0);
                node.width = Val::Px(300.0);
            }
            HudPart::Hint => {
                node.left = Val::Px(w / 2.0 - 250.0);
                node.top = Val::Px(h * 0.12);
                node.width = Val::Px(500.0);
            }
            HudPart::Debug => {
                node.left = Val::Px(36.0);
                node.top = Val::Px(8.0);
            }
            _ => {}
        }
    }
}
