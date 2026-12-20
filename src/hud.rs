//! On-screen UI: hotbar, crosshair, touch buttons, joystick and debug text.

use bevy::ecs::change_detection::Mut;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::blocks::{Atlas, Face, HOTBAR};
use crate::player::{Hotbar, Player, Underwater};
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
    pub sprint: Rect,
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
        // Sprint sits beside the flight toggle, clear of the hotbar at the bottom edge.
        let sprint = Rect::new(down.min.x, fly.min.y, down.max.x, fly.max.y);
        Self {
            w,
            h,
            slots,
            jump,
            fly,
            down,
            sprint,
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
    Sprint,
    CrossH,
    CrossV,
    StickBase,
    StickKnob,
    Label,
    Hint,
    Debug,
    Water,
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
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.1, 0.25, 0.6, 0.0)),
        HudPart::Water,
    ));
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
    button(&mut commands, HudPart::Sprint, "SPRINT");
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

/// Assigns only when the value really changes, so Bevy's change detection does not
/// force a UI re-layout every frame.
fn place(node: &mut Mut<Node>, r: Rect) {
    let (l, t, w, h) = (Val::Px(r.min.x), Val::Px(r.min.y), Val::Px(r.width()), Val::Px(r.height()));
    if node.left != l || node.top != t || node.width != w || node.height != h {
        node.left = l;
        node.top = t;
        node.width = w;
        node.height = h;
    }
}

fn set_bg(bg: Option<Mut<BackgroundColor>>, color: Color) {
    if let Some(mut b) = bg {
        if b.0 != color {
            b.0 = color;
        }
    }
}

fn set_border(border: Option<Mut<BorderColor>>, color: Color) {
    if let Some(mut b) = border {
        if b.0 != color {
            b.0 = color;
        }
    }
}

pub fn update_hud(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut hotbar: ResMut<Hotbar>,
    stick: Res<StickVis>,
    tod: Res<TimeOfDay>,
    underwater: Res<Underwater>,
    player: Query<(&Transform, &Player)>,
    mut fps: Local<f32>,
    mut debug_timer: Local<f32>,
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
    *fps = *fps * 0.95 + (1.0 / dt) * 0.05;
    if hotbar.label_timer > 0.0 {
        hotbar.label_timer = (hotbar.label_timer - dt).max(0.0);
    }

    let idle_stick = Vec2::new(w * 0.13, h * 0.70);
    for (part, mut node, bg, border, vis) in &mut nodes {
        match *part {
            HudPart::Slot(i) => {
                place(&mut node, layout.slots[i]);
                set_border(
                    border,
                    if hotbar.selected == i {
                        Color::WHITE
                    } else {
                        Color::srgba(0.3, 0.3, 0.3, 0.9)
                    },
                );
            }
            HudPart::Jump => place(&mut node, layout.jump),
            HudPart::Fly => {
                place(&mut node, layout.fly);
                set_bg(
                    bg,
                    if flying {
                        Color::srgba(0.2, 0.7, 0.3, 0.6)
                    } else {
                        Color::srgba(0.0, 0.0, 0.0, 0.35)
                    },
                );
            }
            HudPart::Down => {
                place(&mut node, layout.down);
                if let Some(mut v) = vis {
                    let want = if flying { Visibility::Inherited } else { Visibility::Hidden };
                    if *v != want { *v = want; }
                }
            }
            HudPart::Sprint => {
                place(&mut node, layout.sprint);
                set_bg(bg, Color::srgba(0.12, 0.12, 0.12, 0.48));
                if let Some(mut v) = vis {
                    let want = if flying { Visibility::Hidden } else { Visibility::Inherited };
                    if *v != want { *v = want; }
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
                let c = if stick.active { stick.origin } else { idle_stick };
                place(&mut node, Rect::new(c.x - r, c.y - r, c.x + r, c.y + r));
                set_bg(bg, Color::srgba(1.0, 1.0, 1.0, if stick.active { 0.2 } else { 0.07 }));
            }
            HudPart::StickKnob => {
                let r = layout.stick_radius * 0.45;
                let c = if stick.active { stick.knob } else { idle_stick };
                place(&mut node, Rect::new(c.x - r, c.y - r, c.x + r, c.y + r));
                set_bg(bg, Color::srgba(1.0, 1.0, 1.0, if stick.active { 0.45 } else { 0.12 }));
            }
            HudPart::Water => {
                set_bg(
                    bg,
                    Color::srgba(0.1, 0.25, 0.6, if underwater.0 { 0.35 } else { 0.0 }),
                );
            }
            HudPart::Label => {
                place(
                    &mut node,
                    Rect::new(w / 2.0 - 150.0, layout.slots[0].min.y - 30.0, w / 2.0 + 150.0, layout.slots[0].min.y - 4.0),
                );
            }
            HudPart::Hint => {
                place(&mut node, Rect::new(w / 2.0 - 250.0, h * 0.12, w / 2.0 + 250.0, h * 0.12 + 24.0));
            }
            HudPart::Debug => {
                place(&mut node, Rect::new(36.0, 8.0, 536.0, 28.0));
            }
        }
    }

    *debug_timer += dt;
    let refresh_debug = *debug_timer > 0.25;
    if refresh_debug {
        *debug_timer = 0.0;
    }
    for (part, mut text, mut color) in &mut texts {
        match *part {
            HudPart::Label => {
                let name = hotbar.block().name();
                if text.0 != name {
                    text.0 = name.to_string();
                }
                let a = (hotbar.label_timer / 0.6).clamp(0.0, 1.0);
                let want = Color::srgba(1.0, 1.0, 1.0, a);
                if color.0 != want {
                    color.0 = want;
                }
            }
            HudPart::Hint => {
                let a = (12.0 - time.elapsed_secs()).clamp(0.0, 1.0);
                let want = Color::srgba(1.0, 1.0, 1.0, a);
                if color.0 != want {
                    color.0 = want;
                }
            }
            HudPart::Debug if refresh_debug => {
                let t = tod.0;
                let clock = ((t * 24.0 + 6.0) % 24.0) as i32;
                let min = (((t * 24.0 + 6.0) % 1.0) * 60.0) as i32;
                let line = format!(
                    "XYZ {:.1} {:.1} {:.1}   {:.0} FPS   {:02}:{:02}{}",
                    pos.x,
                    pos.y,
                    pos.z,
                    *fps,
                    clock,
                    min,
                    if flying { "   FLYING" } else { "" }
                );
                if text.0 != line {
                    text.0 = line;
                }
                let want = Color::srgba(1.0, 1.0, 1.0, 0.85);
                if color.0 != want {
                    color.0 = want;
                }
            }
            _ => {}
        }
    }
}
