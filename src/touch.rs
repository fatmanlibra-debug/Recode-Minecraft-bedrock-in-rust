//! Touch controls: floating joystick, look-drag, tap to place, hold to break, on-screen buttons.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::hud::Layout;
use crate::player::{Hotbar, Player, PlayerInput};

#[derive(Clone, Copy)]
enum Role {
    Stick(Vec2),
    Look { start: f32, moved: f32, held: bool, last: f32 },
    Jump,
    Mine {last:f32},
    Build,
    Down,
    Sprint,
    Ignore,
}

#[derive(Resource, Default)]
pub struct TouchState {
    roles: HashMap<u64, Role>,
}

#[derive(Resource, Default)]
pub struct StickVis {
    pub active: bool,
    pub origin: Vec2,
    pub knob: Vec2,
}

const TAP_SLOP: f32 = 14.0;

pub fn touch_input(
    time: Res<Time>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    player: Query<(&Player,&Transform)>,
    world:Res<crate::world::VoxelWorld>,
    mut input: ResMut<PlayerInput>,
    mut hotbar: ResMut<Hotbar>,
    mut state: ResMut<TouchState>,
    mut vis: ResMut<StickVis>,
) {
    let Ok(window) = windows.get_single() else { return; };
    let layout = Layout::new(window.width(), window.height());
    let (flying,swimming)=player.get_single().map(|(p,t)|(p.flying,world.submerged(t.translation)||world.submerged(t.translation-Vec3::Y*1.12))).unwrap_or((false,false));
    let now = time.elapsed_secs();
    vis.active = false;

    for t in touches.iter_just_pressed() {
        let p = t.position();
        let stick_taken = state.roles.values().any(|r| matches!(r, Role::Stick(_)));
        let role = if hotbar.recipe_book {
            let rows=hotbar.book_recipes();let pages=rows.len().div_ceil(6).max(1);
            hotbar.recipe_page=hotbar.recipe_page.min(pages-1);
            if let Some(i)=layout.book_rows.iter().position(|r|r.contains(p)){
                if let Some(r)=rows.get(hotbar.recipe_page*6+i){hotbar.choose_recipe(*r);info!("EXPANSE_RECIPE {}",r.output);}
            }else if layout.book_nav[0].contains(p){hotbar.recipe_page=hotbar.recipe_page.saturating_sub(1);}
            else if layout.book_nav[1].contains(p)||!layout.book.contains(p){hotbar.recipe_book=false;}
            else if layout.book_nav[2].contains(p){hotbar.recipe_page=(hotbar.recipe_page+1).min(pages-1);}
            Role::Ignore
        }else if hotbar.catalog_open {
            crate::hud::bag_click(&layout,p,&mut hotbar);
            Role::Ignore
        } else if layout.mine.height()>=24.0 && layout.mine.contains(p) {input.break_=true;info!("HARBOR_MINE");Role::Mine{last:now}
        } else if layout.build.height()>=24.0 && layout.build.contains(p) {input.place=true;info!("HARBOR_BUILD");Role::Build
        } else if layout.action.contains(p) {input.action=true;Role::Ignore
        } else if layout.page.contains(p) { hotbar.catalog_open=true;hotbar.bag_page=0;state.roles.clear();Role::Ignore
        } else if hotbar.survival && layout.craft.contains(p) { input.craft = true; Role::Ignore
        } else if hotbar.survival && layout.recipe.contains(p) {hotbar.recipe_book=true;hotbar.recipe_page=0;state.roles.clear();Role::Ignore
        } else if hotbar.survival && layout.eat.contains(p) {input.eat=true;Role::Ignore
        } else if layout.jump.contains(p) {
            Role::Jump
        } else if !hotbar.survival && layout.fly.contains(p) {
            input.toggle_fly = true;
            Role::Ignore
        } else if (flying||swimming) && layout.down.contains(p) {
            Role::Down
        } else if !flying && layout.sprint.contains(p) {
            Role::Sprint
        } else if let Some(i) = layout.slots.iter().position(|r| r.contains(p)) {
            hotbar.select(i);
            info!("HOMESTEAD_SLOT {} {}",hotbar.page,i);
            Role::Ignore
        } else if p.x < layout.w * 0.40 && p.y > layout.h * 0.2 {
            if stick_taken {Role::Ignore} else {Role::Stick(p)}
        } else {
            Role::Look { start: now, moved: 0.0, held: false, last: now }
        };
        state.roles.insert(t.id(), role);
    }

    if hotbar.catalog_open||hotbar.recipe_book{state.roles.retain(|_,r|matches!(r,Role::Ignore));}
    for t in touches.iter() {
        let Some(role) = state.roles.get_mut(&t.id()) else { continue; };
        match role {
            Role::Stick(origin) => {
                let v = ((t.position() - *origin) / layout.stick_radius).clamp_length_max(1.0);
                if v.length() > 0.12 {
                    input.move_axis = Vec2::new(v.x, -v.y);
                }
                vis.active = true;
                vis.origin = *origin;
                vis.knob = *origin + v * layout.stick_radius;
            }
            Role::Jump => input.jump = true,
            Role::Mine{last}=>{if now-*last>=0.25{*last=now;input.break_=true;}},
            Role::Build=>{},
            Role::Down => input.descend = true,
            Role::Sprint => input.sprint = true,
            Role::Look { start, moved, held, last } => {
                let d = t.delta();
                input.look += d;
                *moved += d.length();
                if *moved < TAP_SLOP {
                    if !*held && now - *start > 0.4 {
                        *held = true;
                        *last = now;
                        input.break_ = true;
                    } else if *held && now - *last > 0.25 {
                        *last = now;
                        input.break_ = true;
                    }
                }
            }
            Role::Ignore => {}
        }
    }

    for t in touches.iter_just_released() {
        if let Some(Role::Look { start, moved, held, .. }) = state.roles.get(&t.id()) {
            if !*held && *moved < TAP_SLOP && now - *start < 0.35 {
                input.place = true;
            }
        } else if !state.roles.contains_key(&t.id()) && !hotbar.catalog_open && !hotbar.recipe_book
            && (t.position()-t.start_position()).length()<TAP_SLOP {
            // Some Android event batches finish a quick tap before the next frame.
            // Recover only a short touch that began and ended in the same slot.
            // Never reinterpret a recognized movement, look, or catalog touch.
            if let Some(i)=layout.slots.iter().position(|r|r.contains(t.position())&&r.contains(t.start_position())){
                hotbar.select(i);info!("HOMESTEAD_SLOT {} {}",hotbar.page,i);
            }
        }
        state.roles.remove(&t.id());
    }
    for t in touches.iter_just_canceled() {
        state.roles.remove(&t.id());
    }
}

