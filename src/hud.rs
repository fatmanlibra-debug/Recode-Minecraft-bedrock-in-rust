//! On-screen UI: hotbar, crosshair, touch buttons, joystick and debug text.

use bevy::ecs::change_detection::Mut;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::blocks::{Atlas, HOTBAR, PAGE_COUNT};
use bevy::render::camera::ClearColorConfig;
use bevy::ui::IsDefaultUiCamera;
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
    pub sprint: Rect,
    pub page: Rect,
    pub craft: Rect,
    pub recipe:Rect,
    pub eat:Rect,
    pub action:Rect,
    pub stick_radius: f32,
    pub slot: f32,
}

impl Layout {
    pub fn new(w: f32, h: f32) -> Self {
        let slot = (h * 0.11).clamp(24.0,64.0).min(((w-24.0)/9.8).max(12.0));
        let gap = slot * 0.10;
        let total = 9.0 * slot + 8.0 * gap;
        let left = (w - total) / 2.0;
        let top = h - slot - 10.0;
        let mut slots = [Rect::new(0.0, 0.0, 0.0, 0.0); 9];
        for (i, s) in slots.iter_mut().enumerate() {
            let x = left + i as f32 * (slot + gap);
            *s = Rect::new(x, top, x + slot, top + slot);
        }
        let btn = (h * 0.15).clamp(48.0, 84.0);
        let bottom = top - 12.0;
        let jump = Rect::new(w - btn - 18.0, bottom - btn, w - 18.0, bottom);
        let fly = Rect::new(jump.min.x, jump.min.y - btn - 12.0, jump.max.x, jump.min.y - 12.0);
        let down = Rect::new(jump.min.x - btn - 14.0, jump.min.y, jump.min.x - 14.0, jump.max.y);
        // Sprint sits beside the flight toggle, clear of the hotbar at the bottom edge.
        let sprint = Rect::new(down.min.x, fly.min.y, down.max.x, fly.max.y);
        let small=(w*0.12).clamp(50.0,84.0);
        let top_button=|i:f32| Rect::new(8.0+i*(small+5.0),32.0,8.0+i*(small+5.0)+small,69.0);
        let page=top_button(0.0);let craft=top_button(1.0);let recipe=top_button(2.0);let eat=top_button(3.0);let action=top_button(4.0);
        Self {
            w,
            h,
            slots,
            jump,
            fly,
            down,
            sprint, page, craft, recipe,eat,action,
            stick_radius: (h * 0.16).clamp(40.0, 90.0),
            slot,
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq)]
pub enum HudPart {
    HotbarStrip,
    HotbarSelection,
    Count(usize),
    Page,
    Craft,
    Recipe,
    Eat,
    Action,
    RecipeInfo,
    Health,
    Jump,
    Fly,
    Down,
    Sprint,
    CrossH,
    CrossV,
    StickBase,
    StickKnob,
    Label,
    Debug,
}

#[derive(Component)]
pub struct HudStrip;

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
            BackgroundColor(Color::srgb(0.10,0.14,0.15)),
            BorderColor(Color::srgb(0.53,0.62,0.58)),
            BorderRadius::all(Val::Px(12.0)),
            part,
        ))
        .with_children(|p| {
            p.spawn((
                Text::new(label),
                TextFont { font_size: 12.0, ..default() },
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
        GlobalZIndex(30),
        part,
    ));
}

pub fn spawn_hud(mut commands: Commands, atlas: Res<Atlas>) {
    // A dedicated overlay view loads the already rendered scene, rather than sharing
    // the 3D camera's render graph and depth/mesh processing.
    info!("CLEARWATER_HUD immutable strips={} overlay camera=2d",PAGE_COUNT);
    commands.spawn((
        Camera2d,
        Camera {order:1,clear_color:ClearColorConfig::None,..default()},
        IsDefaultUiCamera,
        Msaa::Off,
    ));
    commands.spawn((
        Node {position_type:PositionType::Absolute,..default()},
        ImageNode::new(atlas.hud_pages[0].clone()),
        GlobalZIndex(20),
        HudPart::HotbarStrip,HudStrip,
    ));
    commands.spawn((
        Node {position_type:PositionType::Absolute,border:UiRect::all(Val::Px(2.0)),..default()},
        BorderColor(Color::srgb(0.93,0.83,0.56)),
        BackgroundColor(Color::NONE),
        GlobalZIndex(21),
        HudPart::HotbarSelection,
    ));
    for i in 0..9 { text_node(&mut commands,HudPart::Count(i),13.0,""); }
    button(&mut commands,HudPart::Page,"BLOCKS");
    button(&mut commands,HudPart::Craft,"MAKE");
    button(&mut commands,HudPart::Recipe,"RECIPE");
    button(&mut commands,HudPart::Eat,"EAT");
    button(&mut commands,HudPart::Action,"USE");
    text_node(&mut commands,HudPart::RecipeInfo,12.0,"");
    text_node(&mut commands,HudPart::Health,15.0,"");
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
            BackgroundColor(Color::srgb(0.91,0.93,0.92)),
            GlobalZIndex(12),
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
    text_node(&mut commands, HudPart::Debug, 12.0, "");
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

pub fn update_hud(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut hotbar: ResMut<Hotbar>,
    stick: Res<StickVis>,
    tod: Res<TimeOfDay>,
    atlas:Res<Atlas>,
    world:Res<crate::world::VoxelWorld>,
    vitals: Res<crate::survival::Vitals>,
    protection: Res<crate::save::SaveProtection>,
    mut strip: Query<&mut ImageNode,With<HudStrip>>,
    player: Query<(&Transform, &Player)>,
    mut fps: Local<f32>,
    mut debug_timer: Local<f32>,
    mut logged_size: Local<(u32,u32)>,
    mut nodes: Query<(
        &HudPart,
        &mut Node,
        Option<&mut BackgroundColor>,
        Option<&mut Visibility>,
    )>,
    mut texts: Query<(&HudPart, &mut Text, &mut TextColor)>,
) {
    let Ok(window) = windows.get_single() else { return; };
    let layout = Layout::new(window.width(), window.height());
    let (w, h) = (layout.w, layout.h);
    let size=(window.physical_width(),window.physical_height());
    if *logged_size!=size {
        *logged_size=size;let scale=window.scale_factor();
        info!("CLEARWATER_HUD_RECT {} {} {:.2} {:.2} {:.2} {:.2}",size.0,size.1,
            layout.slots[0].min.x*scale,layout.slots[0].min.y*scale,layout.slots[8].max.x*scale,layout.slots[8].max.y*scale);
    }
    let (pos, flying, rafting) = player
        .get_single()
        .map(|(t, p)| (t.translation, p.flying,p.rafting))
        .unwrap_or((Vec3::ZERO, false,false));
    let swimming=world.submerged(pos) || world.submerged(pos-Vec3::Y*1.12);
    let dt = time.delta_secs().max(0.0001);
    *fps = *fps * 0.95 + (1.0 / dt) * 0.05;
    if hotbar.label_timer > 0.0 {
        hotbar.label_timer = (hotbar.label_timer - dt).max(0.0);
    }

    if let Ok(mut image)=strip.get_single_mut(){
        let handle=&atlas.hud_pages[hotbar.page.min(PAGE_COUNT-1)];
        if image.image!=*handle{image.image=handle.clone();}
    }
    let idle_stick = Vec2::new(w * 0.13, h * 0.70);
    for (part, mut node, bg, vis) in &mut nodes {
        match *part {
            HudPart::HotbarStrip=>place(&mut node,Rect::new(layout.slots[0].min.x,layout.slots[0].min.y,layout.slots[8].max.x,layout.slots[8].max.y)),
            HudPart::HotbarSelection=>place(&mut node,layout.slots[hotbar.selected.min(8)]),
            HudPart::Count(i) => { let r=layout.slots[i]; place(&mut node, Rect::new(r.min.x,r.max.y-16.0,r.max.x,r.max.y)); }
            HudPart::Page => place(&mut node,layout.page),
            HudPart::Action=>place(&mut node,layout.action),
            HudPart::Craft | HudPart::Recipe | HudPart::Eat => {
                let r=match *part {HudPart::Craft=>layout.craft,HudPart::Recipe=>layout.recipe,_=>layout.eat};place(&mut node,r);
                if let Some(mut v)=vis {let want=if hotbar.survival{Visibility::Inherited}else{Visibility::Hidden};if *v!=want{*v=want;}}
            }
            HudPart::Health => place(&mut node,Rect::new(8.0,72.0,w-8.0,94.0)),
            HudPart::RecipeInfo=>place(&mut node,Rect::new(8.0,94.0,w-8.0,116.0)),
            HudPart::Jump => place(&mut node, layout.jump),
            HudPart::Fly => {
                place(&mut node, layout.fly);
                if let Some(mut v)=vis { let want=if hotbar.survival {Visibility::Hidden} else {Visibility::Inherited};if *v!=want {*v=want;} }
                set_bg(
                    bg,
                    if flying {
                        Color::srgb(0.19,0.48,0.25)
                    } else {
                        Color::srgb(0.10,0.14,0.15)
                    },
                );
            }
            HudPart::Down => {
                place(&mut node, layout.down);
                if let Some(mut v) = vis {
                    let want = if flying || swimming { Visibility::Inherited } else { Visibility::Hidden };
                    if *v != want { *v = want; }
                }
            }
            HudPart::Sprint => {
                place(&mut node, layout.sprint);
                set_bg(bg, Color::srgb(0.10,0.14,0.15));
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
            HudPart::Label => {
                place(
                    &mut node,
                    Rect::new(w / 2.0 - 150.0, layout.slots[0].min.y - 30.0, w / 2.0 + 150.0, layout.slots[0].min.y - 4.0),
                );
            }
            HudPart::Debug => {
                place(&mut node, Rect::new(8.0, 5.0, w-8.0, 27.0));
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
            HudPart::Count(i) => { let n=if hotbar.survival { hotbar.count(HOTBAR[hotbar.page*9+i]).to_string() } else { String::new() }; if text.0!=n {text.0=n;} }
            HudPart::Health => {if refresh_debug || text.0.is_empty() {
                let line=if protection.0 {"TEMPORARY SESSION - SAVE PROTECTED".to_string()} else if hotbar.survival {format!("Health {:.0}/20 | Food {:.0}/20 | Air {:.0}/20 | {}/{}",vitals.health,vitals.hunger,vitals.oxygen,hotbar.page+1,PAGE_COUNT)}
                else {format!("Creative | Blocks {}/{}",hotbar.page+1,PAGE_COUNT)};
                if text.0!=line{text.0=line;}
            }}
            HudPart::RecipeInfo => {
                let line=if !hotbar.survival {String::new()} else if let Some(r)=hotbar.selected_recipe(){
                    let extra=r.extra.map(|(id,c)|format!(" + {c} {}",crate::blocks::Block::from_u8(id).name())).unwrap_or_default();
                    format!("{} {}{} -> {} {}",r.cost,crate::blocks::Block::from_u8(r.input).name(),extra,r.amount,crate::blocks::Block::from_u8(r.output).name())
                } else {String::new()};
                if text.0!=line{text.0=line;}
            }
            HudPart::Label => {
                let name=if hotbar.label_timer<=0.0 {String::new()} else if !hotbar.notice.is_empty(){hotbar.notice.clone()}else{hotbar.block().name().to_string()};
                if text.0!=name{text.0=name;}
                if color.0!=Color::WHITE{color.0=Color::WHITE;}
            }
            HudPart::Debug if refresh_debug => {
                let t = tod.0;
                let clock = ((t * 24.0 + 6.0) % 24.0) as i32;
                let min = (((t * 24.0 + 6.0) % 1.0) * 60.0) as i32;
                let line = format!(
                    "{} | {:.0} {:.0} {:.0} | {:.0} FPS | {:02}:{:02}{}",
                    world.biome_name(pos.x.floor() as i32,pos.z.floor() as i32),
                    pos.x,
                    pos.y,
                    pos.z,
                    *fps,
                    clock,
                    min,
                    if rafting {" RAFT"} else if flying { " FLYING" } else if swimming {" DIVING"} else { "" }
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

#[cfg(test)]
mod layout_tests {
    use super::*;
    fn overlaps(a:Rect,b:Rect)->bool {a.min.x < b.max.x && a.max.x > b.min.x && a.min.y < b.max.y && a.max.y > b.min.y}
    #[test] fn touch_slots_do_not_overlap_action_buttons() {
        for (w,h) in [(640.,360.),(1280.,720.),(1080.,480.),(2340.,1080.)] {
            let l=Layout::new(w,h);
            for r in l.slots {
                assert!(r.min.x>=0.0 && r.max.x<=w && r.max.y<=h);
                for b in [l.jump,l.down,l.sprint,l.fly,l.page,l.craft,l.recipe,l.eat,l.action] {assert!(!overlaps(r,b));}
            }
        }
    }
}

