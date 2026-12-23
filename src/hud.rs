//! On-screen UI: hotbar, crosshair, touch buttons, joystick and debug text.

use bevy::ecs::change_detection::Mut;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::blocks::{Atlas, Block, PAGE_COUNT};
use bevy::render::camera::ClearColorConfig;
use bevy::ui::IsDefaultUiCamera;
use crate::player::{Hotbar, Player};
use crate::sky::TimeOfDay;
use crate::touch::StickVis;

/// Single source of truth for UI geometry, shared by drawing and touch hit-testing.
pub const PAGE_NAMES:[&str;PAGE_COUNT]=["Building","Stone & ores","Woodlands","Decorations","Reef flora","Ocean gear","Salvage","Diving tools","Workshop","Island materials","Homestead","Expedition","Architecture"];

pub struct Layout {
    pub w: f32,
    pub h: f32,
    pub slots: [Rect; 9],
    pub jump: Rect,
    pub fly: Rect,
    pub down: Rect,
    pub sprint: Rect,
    pub mine: Rect,
    pub build: Rect,
    pub page: Rect,
    pub craft: Rect,
    pub recipe:Rect,
    pub eat:Rect,
    pub action:Rect,
    pub stick_radius: f32,
    pub slot: f32,
    pub hand:Rect,
    pub catalog:Rect,
    pub catalog_cells:[Rect;27],
    pub catalog_nav:[Rect;4],
    pub catalog_filters:[Rect;4],
    pub book:Rect,
    pub book_rows:[Rect;6],
    pub book_nav:[Rect;4],
}

impl Layout {
    pub fn new(w: f32, h: f32) -> Self {
        let slot = (h * 0.105).clamp(22.0,60.0).min(((w-24.0)/9.8).max(12.0));
        let gap = slot * 0.055;
        let total = 9.0 * slot + 8.0 * gap;
        let left = (w - total) / 2.0;
        let top = h - slot - 9.0;
        let mut slots = [Rect::new(0.0, 0.0, 0.0, 0.0); 9];
        for (i, s) in slots.iter_mut().enumerate() {
            let x = left + i as f32 * (slot + gap);
            *s = Rect::new(x, top, x + slot, top + slot);
        }
        let hand_size=(h*0.35).min((w-slots[8].max.x-6.0).max(0.0)).min(150.0);
        let hand=Rect::new(w-hand_size-2.0,h-hand_size,w-2.0,h);
        let btn = (h * 0.135).clamp(44.0, 72.0);
        let bottom = (top - 28.0).min((hand.min.y+12.0).max(53.0+btn*2.0+16.0));
        let jump = Rect::new(w - btn - 18.0, bottom - btn, w - 18.0, bottom);
        let fly = Rect::new(jump.min.x, jump.min.y - btn - 12.0, jump.max.x, jump.min.y - 12.0);
        let down = Rect::new(jump.min.x - btn - 14.0, jump.min.y, jump.min.x - 14.0, jump.max.y);
        // Sprint sits beside the flight toggle, clear of the hotbar at the bottom edge.
        let sprint = Rect::new(down.min.x, fly.min.y, down.max.x, fly.max.y);
        // A single reachable toolbar: actions are separated from look gestures.
        let small=((w-36.0)/7.0).clamp(30.0,72.0);
        let button_left=(w-7.0*small-24.0)/2.0;
        let top_button=|i:f32| Rect::new(button_left+i*(small+4.0),25.0,button_left+i*(small+4.0)+small,53.0);
        let page=top_button(0.0);let craft=top_button(1.0);let recipe=top_button(2.0);let eat=top_button(3.0);let action=top_button(4.0);let mine=top_button(5.0);let build=top_button(6.0);
        let cw=(w*0.94).min(620.0);
        let ct=55.0;let cb=(top-22.0).max(ct+110.0);
        let catalog=Rect::new((w-cw)/2.0,ct,(w+cw)/2.0,cb);
        let cell=((cw-26.0)/9.0).min((cb-ct-86.0)/3.0).max(12.0);
        let grid_left=(w-cell*9.0)/2.0;
        let catalog_cells=std::array::from_fn(|i|{
            let x=grid_left+(i%9) as f32*cell;let y=ct+53.0+(i/9) as f32*cell;
            Rect::new(x,y,x+cell-2.0,y+cell-2.0)
        });
        let catalog_filters=std::array::from_fn(|i|{
            let x=catalog.min.x+6.0+i as f32*(cw-12.0)/4.0;
            Rect::new(x,ct+27.0,x+(cw-12.0)/4.0-3.0,ct+49.0)
        });
        let catalog_nav=std::array::from_fn(|i|{
            let x=catalog.min.x+6.0+i as f32*(cw-12.0)/4.0;
            Rect::new(x,cb-29.0,x+(cw-12.0)/4.0-3.0,cb-4.0)
        });
        let bw=(w*0.92).min(620.0);
        let bh=(h-50.0).min(340.0).max(186.0);
        let book=Rect::new((w-bw)/2.0,(h-bh)/2.0,(w+bw)/2.0,(h+bh)/2.0);
        let row_h=(bh-68.0)/6.0;
        let book_rows=std::array::from_fn(|i|{let y=book.min.y+30.0+i as f32*row_h;Rect::new(book.min.x+6.0,y,book.max.x-6.0,y+row_h-2.0)});
        let book_nav=std::array::from_fn(|i|{let x=book.min.x+6.0+i as f32*(bw-12.0)/4.0;Rect::new(x,book.max.y-32.0,x+(bw-12.0)/4.0-3.0,book.max.y-6.0)});
        Self {
            w,
            h,
            slots,
            jump,
            fly,
            down,
            sprint, mine, build, page, craft, recipe,eat,action,
            stick_radius: (h * 0.16).clamp(40.0, 90.0),
            slot,hand,catalog,catalog_cells,catalog_nav,catalog_filters,book,book_rows,book_nav,
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq)]
pub enum HudPart {
    BookPanel,BookTitle,BookRow(usize),BookNav(usize),BookRowBack(usize),BookNavBack(usize),BookIcon(usize,usize),
    CatalogPanel,
    CatalogTitle,
    CatalogCell(usize),
    CatalogCount(usize),
    CatalogNav(usize),
    CatalogNavBack(usize),
    CatalogFilter(usize),CatalogFilterBack(usize),
    Durability(usize),
    HotbarBack,
    HotbarSlot(usize),
    ViewModel,
    NightShade,
    HotbarSelection,
    Count(usize),
    Page,
    Craft,
    Recipe,
    Eat,
    Action,
    RecipeInfo,
    Health,
    VitalBack(usize),
    VitalFill(usize),
    VitalText(usize),
    Jump,
    Fly,
    Down,
    Sprint,
    Mine,
    Build,
    CrossH,
    CrossV,
    CrossShadowH,
    CrossShadowV,
    StickBase,
    StickKnob,
    Label,
    Debug,
}


// Nine-bit rows, with a one-pixel shadow for readability in snow and surf.
fn glyph(label:&str)->[u16;9]{
    match label{
        "BAG"=>[56,68,254,130,186,130,254,130,254],
        "MAKE"=>[120,252,126,24,48,96,192,384,256],
        "CRAFTS"=>[0,238,273,341,273,341,273,238,16],
        "EAT"=>[8,16,238,511,510,252,254,124,40],
        "USE"=>[32,80,80,92,95,337,257,130,124],
        "JUMP"=>[16,56,124,254,56,56,56,0,254],
        "FLY"=>[0,257,387,455,495,254,108,40,0],
        "DOWN"=>[254,0,56,56,56,254,124,56,16],
        "SPRINT"=>[0,204,102,51,25,51,102,204,0],
        "MINE"=>[120,60,22,35,65,128,256,0,0],
        "BUILD"=>[16,108,387,325,313,273,146,84,16],
        _=>[0;9]
    }
}
fn button(commands:&mut Commands,images:&mut Assets<Image>,part:HudPart,label:&str){
    let mut data=vec![0u8;12*12*4];
    for (y,row) in glyph(label).into_iter().enumerate(){
        for x in 0..9{
            if row & (256 >> x)==0 {continue}
            let k=((y+1)*12+x+1)*4;
            data[k+48..k+52].copy_from_slice(&[12,28,33,218]);
            data[k..k+4].copy_from_slice(&[245,248,228,255]);
        }
    }
    let icon=images.add(crate::blocks::make_image(data,12,12,1,bevy::image::ImageSampler::nearest()));
    commands.spawn((Node{position_type:PositionType::Absolute,align_items:AlignItems::Center,
        justify_content:JustifyContent::Center,..default()},GlobalZIndex(15),part))
        .with_children(|p|{
            let side=if matches!(label,"SPRINT"|"DOWN"|"JUMP"|"FLY"){40.}else{28.};
            p.spawn((Node{width:Val::Px(side),height:Val::Px(side),align_items:AlignItems::Center,
                justify_content:JustifyContent::Center,border:UiRect::all(Val::Px(1.)),..default()},
                BackgroundColor(Color::srgba(0.04,0.11,0.13,0.70)),
                BorderColor(Color::srgba(0.88,0.97,0.92,0.52)),BorderRadius::all(Val::Px(7.))))
                .with_children(|p|{p.spawn((Node{width:Val::Px(24.),height:Val::Px(24.),..default()},ImageNode::new(icon)));});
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

pub fn spawn_hud(mut commands: Commands, atlas: Res<Atlas>, mut images:ResMut<Assets<Image>>) {
    // A dedicated overlay view loads the already rendered scene, rather than sharing
    // the 3D camera's render graph and depth/mesh processing.
    info!("CLEARWATER_HUD immutable slots={} overlay camera=2d; MEADOW_HUD isometric cubes, viewmodel and night shade",PAGE_COUNT);
    commands.spawn((
        Camera2d,
        Camera {order:1,clear_color:ClearColorConfig::None,..default()},
        IsDefaultUiCamera,
        Msaa::Off,
    ));
    // The world-only tint is below every HUD element on the existing overlay
    // camera. No terrain material, texture or depth buffer is changed at night.
    commands.spawn((Node{position_type:PositionType::Absolute,..default()},
        BackgroundColor(Color::NONE),GlobalZIndex(-10),HudPart::NightShade));
    commands.spawn((Node{position_type:PositionType::Absolute,..default()},
        ImageNode::new(atlas.empty_hand.clone()),GlobalZIndex(8),HudPart::ViewModel));
    commands.spawn((Node{position_type:PositionType::Absolute,border:UiRect::all(Val::Px(1.0)),..default()},
        BackgroundColor(Color::srgb(0.075,0.11,0.15)),BorderColor(Color::srgb(0.29,0.38,0.46)),
        BorderRadius::all(Val::Px(5.0)),GlobalZIndex(19),HudPart::HotbarBack));
    for i in 0..9 {
        commands.spawn((Node{position_type:PositionType::Absolute,..default()},
            ImageNode::new(atlas.icons[0].clone()),GlobalZIndex(20),HudPart::HotbarSlot(i)));
    }
    commands.spawn((
        Node {position_type:PositionType::Absolute,border:UiRect::all(Val::Px(2.0)),..default()},
        BorderColor(Color::srgb(0.65,1.0,0.84)),
        BackgroundColor(Color::NONE),
        GlobalZIndex(21),
        HudPart::HotbarSelection,
    ));
    for i in 0..9{
        commands.spawn((Node{position_type:PositionType::Absolute,..default()},BackgroundColor(Color::srgb(0.35,0.75,0.58)),GlobalZIndex(22),Visibility::Hidden,HudPart::Durability(i)));
    }
    for i in 0..9 { text_node(&mut commands,HudPart::Count(i),11.0,""); }
    // Field inventory: selectable item grid and a persistent nine-slot toolbar.
    commands.spawn((Node{position_type:PositionType::Absolute,border:UiRect::all(Val::Px(1.0)),..default()},
        BackgroundColor(Color::srgb(0.10,0.14,0.19)),BorderColor(Color::srgb(0.31,0.42,0.52)),
        BorderRadius::all(Val::Px(4.0)),GlobalZIndex(45),Visibility::Hidden,HudPart::CatalogPanel));
    for (part,size) in std::iter::once((HudPart::CatalogTitle,13.0))
        .chain((0..27).map(|i|(HudPart::CatalogCount(i),10.0)))
        .chain((0..4).map(|i|(HudPart::CatalogNav(i),12.0)))
        .chain((0..4).map(|i|(HudPart::CatalogFilter(i),12.0))){
        commands.spawn((Text::new(""),TextFont{font_size:size,..default()},
            TextColor(Color::WHITE),TextLayout::new_with_justify(JustifyText::Center),
            Node{position_type:PositionType::Absolute,..default()},GlobalZIndex(49),Visibility::Hidden,part));
    }
    for i in 0..27{commands.spawn((Node{position_type:PositionType::Absolute,..default()},
         ImageNode::new(atlas.icons[0].clone()),GlobalZIndex(47),Visibility::Hidden,HudPart::CatalogCell(i)));}
    commands.spawn((Node{position_type:PositionType::Absolute,border:UiRect::all(Val::Px(1.0)),..default()},
        BackgroundColor(Color::srgb(0.10,0.14,0.19)),BorderColor(Color::srgb(0.31,0.42,0.52)),
        BorderRadius::all(Val::Px(8.0)),GlobalZIndex(60),Visibility::Hidden,HudPart::BookPanel));
    // Fixed, reusable cards behind recipe rows and navigation, without changing hit geometry.
    for (part,z) in (0..4).map(|i|(HudPart::CatalogNavBack(i),48))
        .chain((0..4).map(|i|(HudPart::CatalogFilterBack(i),48)))
        .chain((0..6).map(|i|(HudPart::BookRowBack(i),61)))
        .chain((0..4).map(|i|(HudPart::BookNavBack(i),61))){
        commands.spawn((Node{position_type:PositionType::Absolute,border:UiRect::all(Val::Px(1.0)),..default()},
            BackgroundColor(Color::srgb(0.16,0.23,0.30)),BorderColor(Color::srgb(0.32,0.41,0.50)),
            BorderRadius::all(Val::Px(4.0)),GlobalZIndex(z),Visibility::Hidden,part));
    }
    // Fixed, reusable nodes: no per-frame texture or mesh allocation.
    for (part,size) in std::iter::once((HudPart::BookTitle,14.0)).chain((0..6).map(|i|(HudPart::BookRow(i),12.0))).chain((0..4).map(|i|(HudPart::BookNav(i),12.0))){
        commands.spawn((Text::new(""),TextFont{font_size:size,..default()},TextColor(Color::WHITE),
            TextLayout::new_with_justify(JustifyText::Center),Node{position_type:PositionType::Absolute,..default()},
            GlobalZIndex(62),Visibility::Hidden,part));
    }
    for i in 0..6{for j in 0..3{
        commands.spawn((Node{position_type:PositionType::Absolute,..default()},ImageNode::new(atlas.icons[0].clone()),GlobalZIndex(63),Visibility::Hidden,HudPart::BookIcon(i,j)));
    }}
    button(&mut commands,&mut images,HudPart::Page,"BAG");
    button(&mut commands,&mut images,HudPart::Craft,"MAKE");
    button(&mut commands,&mut images,HudPart::Recipe,"CRAFTS");
    button(&mut commands,&mut images,HudPart::Eat,"EAT");
    button(&mut commands,&mut images,HudPart::Action,"USE");
    text_node(&mut commands,HudPart::RecipeInfo,11.0,"");
    text_node(&mut commands,HudPart::Health,12.0,"");
    // Three small, labeled vital meters. Their backgrounds stay persistent; only
    // their fill widths change as health, hunger or oxygen changes.
    for i in 0..3 {
        for (part,z,col) in [(HudPart::VitalBack(i),22,Color::srgb(0.13,0.19,0.25)),
                             (HudPart::VitalFill(i),23,[Color::srgb(0.82,0.35,0.34),Color::srgb(0.78,0.55,0.26),Color::srgb(0.22,0.58,0.76)][i])] {
            commands.spawn((Node{position_type:PositionType::Absolute,..default()},BackgroundColor(col),GlobalZIndex(z),part));
        }
        text_node(&mut commands,HudPart::VitalText(i),11.0,"");
    }
    button(&mut commands,&mut images, HudPart::Jump, "JUMP");
    button(&mut commands,&mut images, HudPart::Fly, "FLY");
    button(&mut commands,&mut images, HudPart::Down, "DOWN");
    button(&mut commands,&mut images, HudPart::Sprint, "SPRINT");
    button(&mut commands,&mut images, HudPart::Mine, "MINE");
    button(&mut commands,&mut images, HudPart::Build, "BUILD");
    for part in [HudPart::CrossShadowH,HudPart::CrossShadowV,HudPart::CrossH, HudPart::CrossV] {
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            BackgroundColor(if matches!(part,HudPart::CrossShadowH|HudPart::CrossShadowV){
                Color::srgba(0.08,0.11,0.10,0.9)
            }else{Color::srgb(0.96,0.97,0.95)}),
            GlobalZIndex(if matches!(part,HudPart::CrossShadowH|HudPart::CrossShadowV){11}else{12}),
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
    text_node(&mut commands, HudPart::Label, 14.0, "");
    text_node(&mut commands, HudPart::Debug, 11.0, "");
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

/// Slow daylight curve, clamped and quantized so stable times of day
/// do not trigger repeated background updates. HUD remains fully bright.
pub fn night_opacity(t:f32)->f32 {
    let sun=(t.rem_euclid(1.0)*std::f32::consts::TAU).sin();
    let dark=((0.15-sun)/0.55).clamp(0.0,1.0);
    let smooth=dark*dark*(3.0-2.0*dark);
    (smooth*0.34*255.0).round()/255.0
}

pub fn update_hud(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut hotbar: ResMut<Hotbar>,
    stick: Res<StickVis>,
    tod: Res<TimeOfDay>,
    world:Res<crate::world::VoxelWorld>,
    vitals: Res<crate::survival::Vitals>,
    protection: Res<crate::save::SaveProtection>,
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
        info!("ESTUARY_BAG_RECT {} {} {:.2} {:.2} {:.2} {:.2}",size.0,size.1,layout.page.center().x*scale,layout.page.center().y*scale,layout.catalog_cells[1].center().x*scale,layout.catalog_cells[1].center().y*scale);
        info!("HOMESTEAD_ACTION {} {} {:.2} {:.2} {:.2} {:.2}",size.0,size.1,
            (layout.action.min.x+layout.action.max.x)*0.5*scale,(layout.action.min.y+layout.action.max.y)*0.5*scale,
            (layout.craft.min.x+layout.craft.max.x)*0.5*scale,(layout.craft.min.y+layout.craft.max.y)*0.5*scale);
        info!("EXPANSE_BOOK_RECT {} {} {:.2} {:.2} {:.2} {:.2}",size.0,size.1,
            (layout.recipe.min.x+layout.recipe.max.x)*0.5*scale,(layout.recipe.min.y+layout.recipe.max.y)*0.5*scale,
            (layout.book_rows[0].min.x+layout.book_rows[0].max.x)*0.5*scale,(layout.book_rows[0].min.y+layout.book_rows[0].max.y)*0.5*scale);
        info!("HARBOR_ACTION_RECT {} {} {:.2} {:.2} {:.2} {:.2}",size.0,size.1,layout.mine.center().x*scale,layout.mine.center().y*scale,layout.build.center().x*scale,layout.build.center().y*scale);
        info!("MEADOW_VIEW_RECT {} {} {:.2} {:.2} {:.2} {:.2}",size.0,size.1,
            layout.hand.min.x*scale,layout.hand.min.y*scale,layout.hand.max.x*scale,layout.hand.max.y*scale);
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

    hotbar.bag_page=hotbar.bag_page.min(hotbar.bag_count()-1);
    let bag=if hotbar.catalog_open{hotbar.catalog_items()}else{Vec::new()};
    let idle_stick = Vec2::new(w * 0.13, h * 0.73);
    let values=[vitals.health,vitals.hunger,vitals.oxygen];
    let meter_width=(layout.slot*2.30).min(125.0);
    let show_air=swimming || vitals.oxygen<19.99;
    let meter_left=(w-if show_air{3.0*meter_width+8.0}else{2.0*meter_width+4.0})/2.0;
    let meter_top=layout.slots[0].min.y-18.0;
    for (part, mut node, bg, vis) in &mut nodes {
        match *part {
            HudPart::BookPanel|HudPart::BookTitle|HudPart::BookRow(_)|HudPart::BookNav(_)|HudPart::BookRowBack(_)|HudPart::BookNavBack(_)|HudPart::BookIcon(_,_)=>{
                let rect=match *part{
                    HudPart::BookPanel=>layout.book,
                    HudPart::BookTitle=>Rect::new(layout.book.min.x+4.,layout.book.min.y+4.,layout.book.max.x-4.,layout.book.min.y+26.),
                    HudPart::BookRowBack(i)=>layout.book_rows[i],
                    HudPart::BookRow(i)=>{let r=layout.book_rows[i];let d=(r.height()-4.).max(9.);Rect::new(r.min.x+2.*(d+2.)+4.,r.min.y,r.max.x-d-5.,r.max.y)},
                    HudPart::BookIcon(i,j)=>{let r=layout.book_rows[i];let d=(r.height()-4.).max(9.);let left=if j==2{r.max.x-d-3.}else{r.min.x+2.+j as f32*(d+2.)};Rect::new(left,r.min.y+2.,left+d,r.min.y+2.+d)},
                    HudPart::BookNav(i)|HudPart::BookNavBack(i)=>layout.book_nav[i],_=>unreachable!()
                };place(&mut node,rect);
                if let Some(mut v)=vis{let want=if hotbar.recipe_book{Visibility::Inherited}else{Visibility::Hidden};if *v!=want{*v=want;}}
            }
            HudPart::CatalogPanel|HudPart::CatalogTitle|HudPart::CatalogCell(_)|HudPart::CatalogCount(_)|HudPart::CatalogNav(_)|HudPart::CatalogNavBack(_)|HudPart::CatalogFilter(_)|HudPart::CatalogFilterBack(_)=>{
                let rect=match *part{
                    HudPart::CatalogPanel=>layout.catalog,
                    HudPart::CatalogTitle=>Rect::new(layout.catalog.min.x+4.,layout.catalog.min.y+6.,layout.catalog.max.x-4.,layout.catalog.min.y+28.),
                    HudPart::CatalogCell(i)=>layout.catalog_cells[i],
                    HudPart::CatalogCount(i)=>{let r=layout.catalog_cells[i];Rect::new(r.min.x,r.max.y-12.,r.max.x,r.max.y)},
                    HudPart::CatalogNav(i)|HudPart::CatalogNavBack(i)=>layout.catalog_nav[i],
                    HudPart::CatalogFilter(i)|HudPart::CatalogFilterBack(i)=>layout.catalog_filters[i],_=>unreachable!()
                };place(&mut node,rect);
                if let HudPart::CatalogFilterBack(i)=*part{set_bg(bg,if hotbar.bag_filter as usize==i{Color::srgb(0.25,0.43,0.46)}else{Color::srgb(0.16,0.23,0.30)});}
                if let Some(mut v)=vis{let wanted=if hotbar.catalog_open{Visibility::Inherited}else{Visibility::Hidden};if *v!=wanted{*v=wanted;}}
            }
            HudPart::ViewModel=>place(&mut node,layout.hand),
            HudPart::NightShade=>{
                place(&mut node,Rect::new(0.0,0.0,w,h));
                set_bg(bg,Color::srgba(0.015,0.035,0.095,night_opacity(tod.0)));
            }
            HudPart::CrossShadowH=>place(&mut node,Rect::new(w/2.0-10.0,h/2.0-2.0,w/2.0+10.0,h/2.0+2.0)),
            HudPart::CrossShadowV=>place(&mut node,Rect::new(w/2.0-2.0,h/2.0-10.0,w/2.0+2.0,h/2.0+10.0)),
            HudPart::HotbarBack=>{let a=layout.slots[0];let b=layout.slots[8];place(&mut node,Rect::new(a.min.x-3.,a.min.y-3.,b.max.x+3.,b.max.y+3.));},
            HudPart::HotbarSlot(i)=>place(&mut node,layout.slots[i]),
            HudPart::Durability(i)=>{
                let r=layout.slots[i];let d=hotbar.durability(hotbar.visible_slot(i));
                let fraction=d.map(|(left,max)|left as f32/max as f32).unwrap_or(0.);
                place(&mut node,Rect::new(r.min.x+3.,r.max.y-4.,r.min.x+3.+(r.width()-6.)*fraction,r.max.y-2.));
                set_bg(bg,if fraction>0.25{Color::srgb(0.31,0.72,0.53)}else{Color::srgb(0.92,0.50,0.31)});
                if let Some(mut v)=vis{let want=if d.is_some(){Visibility::Inherited}else{Visibility::Hidden};if *v!=want{*v=want;}}
            }
            HudPart::HotbarSelection=>place(&mut node,layout.slots[hotbar.selected.min(8)]),
            HudPart::Count(i) => { let r=layout.slots[i]; place(&mut node, Rect::new(r.min.x+r.width()*0.35,r.max.y-12.0,r.max.x,r.max.y)); }
            HudPart::Page => place(&mut node,layout.page),
            HudPart::Action=>place(&mut node,layout.action),
            HudPart::Craft | HudPart::Recipe | HudPart::Eat => {
                let r=match *part {HudPart::Craft=>layout.craft,HudPart::Recipe=>layout.recipe,_=>layout.eat};place(&mut node,r);
                if let Some(mut v)=vis {let want=if hotbar.survival{Visibility::Inherited}else{Visibility::Hidden};if *v!=want{*v=want;}}
            }
            HudPart::Health => place(&mut node,Rect::new(8.0,55.0,w-8.0,70.0)),
            HudPart::RecipeInfo=>place(&mut node,Rect::new(8.0,70.0,w-8.0,84.0)),
            HudPart::VitalBack(i)|HudPart::VitalFill(i)|HudPart::VitalText(i)=>{
                let x=meter_left+(meter_width+4.0)*i as f32;
                let width=if matches!(*part,HudPart::VitalFill(_)){meter_width*(values[i]/20.0).clamp(0.0,1.0)}else{meter_width};
                place(&mut node,Rect::new(x,meter_top,x+width,meter_top+15.0));
                if let Some(mut v)=vis {let want=if hotbar.survival && (i!=2 || show_air){Visibility::Inherited}else{Visibility::Hidden};if *v!=want{*v=want;}}
            }
            HudPart::Jump => place(&mut node, layout.jump),
            HudPart::Mine|HudPart::Build=>{
                let rect=if *part==HudPart::Mine{layout.mine}else{layout.build};place(&mut node,rect);
                if let Some(mut v)=vis{let want=if rect.height()>=24.0&&!hotbar.catalog_open&&!hotbar.recipe_book{Visibility::Inherited}else{Visibility::Hidden};if *v!=want{*v=want;}}
            }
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
                set_bg(bg, Color::NONE);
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
                    Rect::new(w / 2.0 - 150.0, layout.slots[0].min.y - 43.0, w / 2.0 + 150.0, layout.slots[0].min.y - 22.0),
                );
            }
            HudPart::Debug => {
                place(&mut node, Rect::new(8.0, 4.0, w-8.0, 22.0));
            }
        }
    }

    *debug_timer += dt;
    let refresh_debug = *debug_timer > 0.25;
    if refresh_debug {
        *debug_timer = 0.0;
    }
    let book=if hotbar.recipe_book {hotbar.book_recipes()} else {Vec::new()};
    let pages=book.len().div_ceil(6).max(1);
    for (part, mut text, mut color) in &mut texts {
        match *part {
            HudPart::BookTitle=>{let line=format!("Recipes  {}/{}  •  Select then MAKE",hotbar.recipe_page.min(pages-1)+1,pages);if text.0!=line{text.0=line;}}
            HudPart::BookRow(i)=>{
                let r=book.get(hotbar.recipe_page.min(pages-1)*6+i);
                let line=r.map(|r|{
                    let b=crate::blocks::Block::from_u8;
                    let extra=r.extra.map(|(id,n)|format!(" + {n} {}",b(id).name())).unwrap_or_default();
                    format!("{} × {}  ·  {} {} {}{}{}",r.amount,b(r.output).name(),if hotbar.has_ingredients(*r){"Ready"}else{"Need"},r.cost,b(r.input).name(),extra,crate::player::recipe_station(*r).map(|b|format!(" @ {}",b.name())).unwrap_or_default())
                }).unwrap_or_default();
                if text.0!=line{text.0=line;}
                let wanted=if r.is_some_and(|r|hotbar.has_ingredients(*r)){Color::srgb(0.70,0.92,0.69)}else{Color::srgb(0.76,0.79,0.84)};
                if color.0!=wanted{color.0=wanted;}
            }
            HudPart::BookNav(i)=>{let line=["Previous",if hotbar.recipe_filter{"Show all"}else{"Owned only"},"Close","Next"][i];if text.0!=line{text.0=line.into();}}
            HudPart::CatalogTitle=>{let line=format!("{}  •  {}/{}  •  Choose slot {}, then item",if hotbar.survival{"Supplies"}else{"Creative library"},hotbar.bag_page+1,hotbar.bag_count(),hotbar.selected+1);if text.0!=line{text.0=line;}}
            HudPart::CatalogFilter(i)=>{let line=["All","Building","Ocean","Gear"][i];if text.0!=line{text.0=line.into();}}
            HudPart::CatalogNav(i)=>{let line=["Previous","Clear slot","Close","Next"][i];if text.0!=line{text.0=line.into();}}
            HudPart::CatalogCount(i)=>{let n=if hotbar.survival{bag.get(hotbar.bag_page*27+i).map(|b|hotbar.count(*b).to_string()).unwrap_or_default()}else{String::new()};if text.0!=n{text.0=n;}}
            HudPart::Count(i) => { let count=hotbar.count(hotbar.slot_block(i));let n=if hotbar.survival&&count>0 {count.to_string()}else{String::new()}; if text.0!=n{text.0=n;} }
            HudPart::Health => {if refresh_debug || text.0.is_empty() {
                let line=if protection.0 {"TEMPORARY SESSION - SAVE PROTECTED".to_string()} else if hotbar.survival && hotbar.protection()>0.0{format!("Armor {:.0}%",hotbar.protection()*100.0)}else{String::new()};
                if text.0!=line{text.0=line;}
            }}
            HudPart::VitalText(i)=>{
                let line=if hotbar.survival{format!("{} {:.0}",["HP","Food","Air"][i],values[i])}else{String::new()};
                if text.0!=line{text.0=line;}
            }
            HudPart::RecipeInfo => {
                let line=if !hotbar.survival || hotbar.recipe_override.is_none() {String::new()} else if let Some(r)=hotbar.selected_recipe(){
                    let extra=r.extra.map(|(id,c)|format!(" + {c} {}",crate::blocks::Block::from_u8(id).name())).unwrap_or_default();
                    format!("{} {}{} -> {} {}{}",r.cost,crate::blocks::Block::from_u8(r.input).name(),extra,r.amount,crate::blocks::Block::from_u8(r.output).name(),crate::player::recipe_station(r).map(|b|format!(" @ {}",b.name())).unwrap_or_default())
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
                let line = if hotbar.catalog_open {format!(
                    "{}  |  {:.0}, {:.0}, {:.0}  |  {:.0} fps  |  {:02}:{:02}{}",
                    world.biome_name(pos.x.floor() as i32,pos.z.floor() as i32),
                    pos.x,
                    pos.y,
                    pos.z,
                    *fps,
                    clock,
                    min,
                    if rafting {" RAFT"} else if flying { " FLYING" } else if swimming {" DIVING"} else { "" }
                )}else if swimming && pos.y<world.sea_level() as f32{format!("{}   Depth {:.0}",world.biome_name(pos.x.floor() as i32,pos.z.floor() as i32),world.sea_level() as f32-pos.y)}else{format!("{}   {:02}:{:02}",world.biome_name(pos.x.floor() as i32,pos.z.floor() as i32),clock,min)};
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
    #[test] fn night_curve_is_bounded_and_continuous(){
        assert_eq!(night_opacity(0.25),0.0);
        assert!(night_opacity(0.75)>0.30);
        for i in 0..9999 {
            let a=night_opacity(i as f32/10000.0);
            let b=night_opacity((i+1) as f32/10000.0);
            assert!((0.0..=0.35).contains(&a));
            assert!((a-b).abs()<0.008);
        }
    }
    #[test] fn touch_slots_do_not_overlap_action_buttons() {
        for (w,h) in [(480.,270.),(640.,360.),(1280.,720.),(1080.,480.),(2340.,1080.)] {
            let l=Layout::new(w,h);
            assert!(l.mine.height()>=24.0 && l.build.height()>=24.0);
            for b in [l.page,l.craft,l.recipe,l.eat,l.action]{assert!(!overlaps(l.mine,b)&&!overlaps(l.build,b));}
            for r in l.slots {
                assert!(!overlaps(r,l.hand));
                assert!(r.min.x>=0.0 && r.max.x<=w && r.max.y<=h);
                for b in [l.jump,l.down,l.sprint,l.fly,l.page,l.craft,l.recipe,l.eat,l.action,l.mine,l.build] {assert!(!overlaps(r,b));}
            }
        }
    }
}


/// Each slot uses an immutable, pre-uploaded icon; selection never allocates a texture.
/// Bag icons and held items use immutable precomputed textures.
pub fn update_item_images(
    hotbar:Res<Hotbar>, atlas:Res<Atlas>, mut nodes:Query<(&mut ImageNode,&HudPart)>,
){
    let held=hotbar.visible_slot(hotbar.selected);
    let bag=if hotbar.catalog_open{hotbar.catalog_items()}else{Vec::new()};
    let book=if hotbar.recipe_book{hotbar.book_recipes()}else{Vec::new()};
    for (mut image,part) in &mut nodes{
        let desired=match *part{
            HudPart::HotbarSlot(i)=>&atlas.icons[hotbar.visible_slot(i) as usize],
            HudPart::ViewModel=>&atlas.hands[held as usize],
            HudPart::CatalogCell(i)=>&atlas.icons[bag.get(hotbar.bag_page*27+i).copied().unwrap_or(Block::Air) as usize],
            HudPart::BookIcon(i,j)=>{let b=book.get(hotbar.recipe_page*6+i).map(|r|match j{0=>r.input,1=>r.extra.map(|(id,_)|id).unwrap_or(0),_=>r.output}).unwrap_or(0);&atlas.icons[b as usize]},
            _=>continue
        };
        if image.image!=*desired{image.image=desired.clone();}
    }
}
pub fn bag_click(layout:&Layout,p:Vec2,hotbar:&mut Hotbar){
    if let Some(i)=layout.slots.iter().position(|r|r.contains(p)){hotbar.select(i);return;}
    hotbar.bag_page=hotbar.bag_page.min(hotbar.bag_count()-1);
    if let Some(i)=layout.catalog_filters.iter().position(|r|r.contains(p)){hotbar.bag_filter=i as u8;hotbar.bag_page=0;return;}
    if let Some(i)=layout.catalog_cells.iter().position(|r|r.contains(p)){
        if let Some(b)=hotbar.catalog_items().get(hotbar.bag_page*27+i).copied(){
            if hotbar.assign(b){info!("ESTUARY_ASSIGN slot={} item={}",hotbar.selected,b as u8);}
        }
    }else if let Some(i)=layout.catalog_nav.iter().position(|r|r.contains(p)){
        match i{0=>hotbar.bag_page=hotbar.bag_page.saturating_sub(1),1=>{hotbar.assign(Block::Air);},2=>hotbar.catalog_open=false,_=>hotbar.bag_page=(hotbar.bag_page+1).min(hotbar.bag_count()-1)}
    }else if !layout.catalog.contains(p){hotbar.catalog_open=false;}
}

#[cfg(test)]
mod estuary_layout_tests{
    use super::*;
    #[test]fn bag_grid_inside_panel_and_above_toolbar(){
        for (w,h) in [(480.,270.),(640.,320.),(1280.,720.),(1080.,480.),(2340.,1080.)]{
            let l=Layout::new(w,h);
            for cell in l.catalog_cells{assert!(cell.min.x>=l.catalog.min.x&&cell.max.x<=l.catalog.max.x&&cell.max.y<=l.catalog_nav[0].min.y);}
            assert!(l.catalog.max.y<l.slots[0].min.y);
        }
    }
}

pub fn book_click(layout:&Layout,p:Vec2,hotbar:&mut Hotbar){
    let rows=hotbar.book_recipes();let pages=rows.len().div_ceil(6).max(1);
    hotbar.recipe_page=hotbar.recipe_page.min(pages-1);
    if let Some(i)=layout.book_rows.iter().position(|r|r.contains(p)){
        if let Some(r)=rows.get(hotbar.recipe_page*6+i){hotbar.choose_recipe(*r);info!("EXPANSE_RECIPE {}",r.output);}
    }else if layout.book_nav[0].contains(p){hotbar.recipe_page=hotbar.recipe_page.saturating_sub(1);}
    else if layout.book_nav[1].contains(p){hotbar.recipe_filter=!hotbar.recipe_filter;hotbar.recipe_page=0;}
    else if layout.book_nav[2].contains(p)||!layout.book.contains(p){hotbar.recipe_book=false;}
    else if layout.book_nav[3].contains(p){hotbar.recipe_page=(hotbar.recipe_page+1).min(pages-1);}
}

#[cfg(test)]
#[test]
fn field_actions_have_unique_legible_symbols(){
    let mut seen=std::collections::HashSet::new();
    for action in ["BAG","MAKE","CRAFTS","EAT","USE","MINE","BUILD","JUMP","SPRINT","FLY","DOWN"]{
        let rows=glyph(action);
        assert!(rows.iter().all(|&r|r<512));
        assert!(rows.iter().map(|r|r.count_ones()).sum::<u32>()>=12);
        assert!(seen.insert(rows));
    }
}
