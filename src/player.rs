//! Player entity, input aggregation, physics and block interaction.

use bevy::input::mouse::{AccumulatedMouseMotion, MouseWheel};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::gizmos::config::{DefaultGizmoConfigGroup, GizmoConfigStore};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::render::camera::Projection;

use crate::blocks::{hash2, Block, HOTBAR, BLOCK_COUNT, PAGE_COUNT};
use crate::world::{raycast, DirtyChunks, RenderDist, VoxelWorld};

const HALF_W: f32 = 0.3;
const BODY_H: f32 = 1.8;
const EYE: f32 = 1.62;
const REACH: f32 = 6.0;
pub const LOOK_SENS: f32 = 0.0045;

#[derive(Component)]
pub struct Player {
    pub vel: Vec3,
    pub on_ground: bool,
    pub flying: bool,
    pub rafting: bool,
    pub yaw: f32,
    pub pitch: f32,
}

#[derive(Resource, Default)]
pub struct PlayerInput {
    pub move_axis: Vec2,
    pub jump: bool,
    pub descend: bool,
    pub sprint: bool,
    pub look: Vec2,
    pub toggle_fly: bool,
    pub place: bool,
    pub break_: bool,
    pub craft: bool,
    pub next_recipe: bool,
    pub eat: bool,
    pub next_page: bool,
    pub action:bool,
}

#[derive(Resource)]
pub struct Hotbar {
    pub selected: usize,
    pub slots: Option<[Block;9]>,
    pub bag_page: usize,
    pub bag_filter:u8,
    pub recipe_filter:bool,
    pub tool_wear:[u16;6],
    pub recipe_override: Option<crate::launch::Recipe>,
    pub label_timer: f32,
    pub page: usize,
    pub survival: bool,
    pub inventory: [u16; BLOCK_COUNT],
    pub recipes: Vec<crate::launch::Recipe>,
    pub recipe_cursor: usize,
    pub catalog_open: bool,
    pub recipe_book:bool,
    pub recipe_page:usize,
    pub equipped: Option<Block>,
    pub mining: Option<(IVec3,Block,Block,u8)>,
    pub notice: String,
}

impl Default for Hotbar {
 fn default()->Self{Self{selected:0,slots:None,bag_page:0,bag_filter:0,recipe_filter:false,tool_wear:[0;6],recipe_override:None,label_timer:0.0,page:0,survival:false,inventory:[0;BLOCK_COUNT],recipes:Vec::new(),recipe_cursor:0,catalog_open:false,recipe_book:false,recipe_page:0,equipped:None,mining:None,notice:String::new()}}
}
impl Hotbar {
    pub fn select(&mut self, i: usize) {
        self.selected = i.min(8);self.mining=None;
        self.recipe_cursor=0;self.recipe_override=None;self.notice.clear();
        self.label_timer = 1.6;
    }
    pub fn block(&self) -> Block {
        self.slot_block(self.selected)
    }
    pub fn slot_block(&self,i:usize)->Block {
        self.slots.map(|s|s[i.min(8)]).unwrap_or(HOTBAR[self.page*9+i.min(8)])
    }
    pub fn visible_slot(&self,i:usize)->Block{
        let b=self.slot_block(i);if self.survival && self.count(b)==0{Block::Air}else{b}
    }
    pub fn bag_items(&self)->Vec<Block>{
        if self.survival { (1..BLOCK_COUNT).map(|i|Block::from_u8(i as u8)).filter(|b|!b.is_flow()&&self.count(*b)>0).collect() }
        else { HOTBAR.iter().copied().chain(std::iter::once(Block::Water)).collect() }
    }
    pub fn catalog_items(&self)->Vec<Block>{
        self.bag_items().into_iter().filter(|&b|match self.bag_filter{
            1=>b.is_placeable()&&!b.is_aquatic_plant()&&b!=Block::Water,
            2=>b.is_aquatic_plant()||matches!(b,Block::ReefStone|Block::ReefBrick|Block::TideCrystal|Block::SeaLamp|Block::AirBell|Block::Water|Block::DiveMask|Block::DiveFins|Block::ReefSpear|Block::SoundingCompass|Block::PearlLamp|Block::ReefSlab),
            3=>b.is_item(),
            _=>true,
        }).collect()
    }
    pub fn bag_count(&self)->usize {self.catalog_items().len().div_ceil(27).max(1)}
    pub fn tool_index(b:Block)->Option<(usize,u16)>{match b{
        Block::StonePick=>Some((0,72)),Block::IronPick=>Some((1,192)),Block::Hatchet=>Some((2,128)),
        Block::Cutlass=>Some((3,160)),Block::Hoe=>Some((4,96)),Block::ReefSpear=>Some((5,128)),_=>None
    }}
    pub fn durability(&self,b:Block)->Option<(u16,u16)>{
        let (i,max)=Self::tool_index(b)?;if !self.survival||self.count(b)==0{return None;}
        Some((max-self.tool_wear[i].min(max-1),max))
    }
    pub fn wear(&mut self,b:Block){
        if !self.survival||self.count(b)==0{return;}
        let Some((i,max))=Self::tool_index(b)else{return;};
        self.tool_wear[i]=self.tool_wear[i].saturating_add(1);
        if self.tool_wear[i]>=max{
            self.tool_wear[i]=0;self.consume(b);self.notice=format!("{} wore out",b.name());self.label_timer=3.0;
        }
    }
    pub fn assign(&mut self,b:Block)->bool{
        if b!=Block::Air && (!self.bag_items().contains(&b)){return false}
        let selected=self.selected.min(8);
        let mut slots=self.slots.unwrap_or_else(||std::array::from_fn(|i|HOTBAR[self.page*9+i]));
        if b!=Block::Air{if let Some(old)=slots.iter().position(|&v|v==b){slots.swap(old,selected);}else{slots[selected]=b;}}
        else{slots[selected]=b;}
        self.slots=Some(slots);self.select(selected);true
    }
    pub fn cycle_page(&mut self) {
        if self.slots.is_some(){self.catalog_open=true;self.bag_page=(self.bag_page+1)%self.bag_count();}
        else{self.choose_page((self.page + 1) % PAGE_COUNT);}
    }
    pub fn choose_page(&mut self, page:usize) {self.page=page.min(PAGE_COUNT-1);self.catalog_open=false;self.mining=None;self.recipe_cursor=0;self.notice.clear();self.label_timer=1.6;}
    pub fn count(&self, block: Block) -> u16 { self.inventory.get(block as usize).copied().unwrap_or(0) }
    pub fn add(&mut self, block: Block, amount: u16) {
        let Some(n)=self.inventory.get_mut(block as usize)else{return};*n=n.saturating_add(amount).min(999);
        if *n>0 && block!=Block::Air {if let Some(slots)=&mut self.slots{
            if !slots.contains(&block){
                if let Some(i)=slots.iter().position(|&b|b==Block::Air||self.inventory[b as usize]==0){slots[i]=block;}
            }
        }}
    }
    pub fn selected_recipe(&self)->Option<crate::launch::Recipe> {
        if let Some(r)=self.recipe_override{return Some(r);}
        let id=self.block() as u8;
        let n=self.recipes.iter().filter(|r|r.input==id).count();
        if n==0 {None} else {self.recipes.iter().filter(|r|r.input==id).nth(self.recipe_cursor%n).copied()}
    }
    pub fn has_ingredients(&self,r:crate::launch::Recipe)->bool{
        self.inventory[r.input as usize]>=r.cost&&r.extra.is_none_or(|(id,c)|self.inventory[id as usize]>=c)
            &&self.inventory[r.output as usize]<=999-r.amount
    }
    pub fn book_recipes(&self)->Vec<crate::launch::Recipe>{
        let mut rows:Vec<_>=self.recipes.iter().copied().filter(|r|HOTBAR.iter().any(|b|*b as u8==r.input)).collect();
        if self.recipe_filter {rows.retain(|r|self.has_ingredients(*r));}
        rows.sort_by_key(|r|(!self.has_ingredients(*r),r.output,r.input,r.cost));
        rows.dedup();rows
    }
    pub fn choose_recipe(&mut self,r:crate::launch::Recipe)->bool{
        let Some(i)=HOTBAR.iter().position(|b|*b as u8==r.input) else{return false};
        let Some(j)=self.recipes.iter().filter(|x|x.input==r.input).position(|x|*x==r)else{return false};
        if self.slots.is_some(){self.recipe_override=Some(r);self.recipe_book=false;self.notice=format!("Recipe: {}",Block::from_u8(r.output).name());self.label_timer=3.0;}
        else{self.choose_page(i/9);self.select(i%9);self.recipe_cursor=j;self.recipe_book=false;}true
    }
    pub fn next_recipe(&mut self){self.recipe_override=None;self.recipe_cursor=self.recipe_cursor.wrapping_add(1);self.notice.clear();self.label_timer=3.0;}
    pub fn craft(&mut self) {
        if !self.survival {return;}
        let Some(r)=self.selected_recipe() else {self.notice="No recipe for selected block".into();self.label_timer=3.0;return;};
        if self.inventory[r.input as usize]<r.cost || r.extra.map(|(id,c)|self.inventory[id as usize]<c).unwrap_or(false) {
            self.notice="Need more ingredients".into();
        } else if self.inventory[r.output as usize]>999-r.amount {
            self.notice="Output stack is full".into();
        } else {
            self.inventory[r.input as usize]-=r.cost;
            if let Some((id,c))=r.extra {self.inventory[id as usize]-=c;}
            self.add(Block::from_u8(r.output),r.amount);
            self.notice=format!("Made {} x {}",r.amount,Block::from_u8(r.output).name());
        }
        self.label_timer=3.0;
    }
    pub fn protection(&self)->f32{match self.equipped.filter(|&b|self.count(b)>0){Some(Block::ReedVest)=>0.20,Some(Block::IronVest)=>0.45,_=>0.0}}
    pub fn has_selected(&self, block:Block)->bool{self.block()==block&&(!self.survival||self.count(block)>0)}
    pub fn consume(&mut self, block: Block) -> bool { if !self.survival { return true; } let Some(n)=self.inventory.get_mut(block as usize)else{return false}; if *n == 0 { return false; } *n -= 1; if *n==0{if let Some((i,_))=Self::tool_index(block){self.tool_wear[i]=0;}} true }
}

#[derive(Resource, Default)]
pub struct Selection {
    pub hit: Option<(IVec3, IVec3)>,
}

#[derive(Resource)]
pub struct SpawnPoint(pub Vec3);

/// State restored from a save file (or defaults) before the player spawns.
#[derive(Resource)]
pub struct InitialState {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub slot: usize,
    pub time: f32,
    pub flying: bool,
    pub page: usize,
    pub hotbar_slots:Option<[u8;9]>,
    pub inventory: [u16; BLOCK_COUNT],
    pub health: f32,
    pub hunger:f32,
    pub equipped:Option<Block>,
    pub tool_wear:[u16;6],
}

#[derive(Component)]
pub struct Particle {
    vel: Vec3,
    life: f32,
}

#[derive(Resource)]
pub struct ParticleMesh(pub Handle<Mesh>);

#[derive(Resource, Default)]
pub struct Underwater(pub bool);

/// 1.0 right after placing/breaking, decays to 0; drives the hand animation.
#[derive(Resource, Default)]
pub struct Swing(pub f32);


pub fn setup_gizmos(mut store: ResMut<GizmoConfigStore>) {
    let (config, _) = store.config_mut::<DefaultGizmoConfigGroup>();
    // Draw the block outline slightly in front of the terrain so it never z-fights.
    config.depth_bias = -0.02;
    config.line_width = 2.5;
}

pub fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    init: Res<InitialState>,
    dist: Res<RenderDist>,
    mut hotbar: ResMut<Hotbar>,
    protection: Res<crate::save::SaveProtection>,
) {
    if protection.0{hotbar.notice="TEMPORARY SESSION - original save protected".into();hotbar.label_timer=12.0;}
    hotbar.selected = init.slot.min(8);
    hotbar.page = init.page.min(PAGE_COUNT-1);
    hotbar.inventory = init.inventory;hotbar.equipped=init.equipped;
    hotbar.tool_wear=init.tool_wear;
    for b in [Block::StonePick,Block::IronPick,Block::Hatchet,Block::Cutlass,Block::Hoe,Block::ReefSpear]{
        let (i,max)=Hotbar::tool_index(b).unwrap();hotbar.tool_wear[i]=if hotbar.count(b)>0{hotbar.tool_wear[i].min(max-1)}else{0};
    }
    let mut slots=init.hotbar_slots.map(|ids|ids.map(Block::from_u8)).unwrap_or_else(||std::array::from_fn(|i|HOTBAR[hotbar.page*9+i]));
    if hotbar.survival && init.hotbar_slots.is_none(){
        for b in &mut slots{if hotbar.count(*b)==0{*b=Block::Air;}}
        for b in hotbar.bag_items(){if !slots.contains(&b){if let Some(i)=slots.iter().position(|&b|b==Block::Air){slots[i]=b;}}}
    }
    hotbar.slots=Some(slots);
    commands.insert_resource(ParticleMesh(meshes.add(Cuboid::new(0.12, 0.12, 0.12))));
    let end = (dist.0 * 16) as f32;
    commands
        .spawn((
            Camera3d::default(),
            Msaa::Off,
            // All lighting is baked, so skip tone mapping for consistent original texture colours.
            Tonemapping::None,
            Projection::Perspective(PerspectiveProjection {
                fov: 62.0_f32.to_radians(),
                near: 0.1,
                far: 600.0,
                ..default()
            }),
            DistanceFog {
                color: Color::srgb(0.47, 0.68, 0.96),
                falloff: FogFalloff::Linear {
                    start: end * 0.5,
                    end: end - 4.0,
                },
                ..default()
            },
            Transform::from_translation(init.pos + Vec3::Y * EYE),
            Player {
                vel: Vec3::ZERO,
                on_ground: false,
                flying: init.flying,
                rafting:false,
                yaw: init.yaw,
                pitch: init.pitch,
            },
        ))
        ;
}

pub fn reset_input(mut input: ResMut<PlayerInput>) {
    *input = PlayerInput::default();
}

const DIGITS: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

pub fn desktop_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut wheel: EventReader<MouseWheel>,
    mut input: ResMut<PlayerInput>,
    mut hotbar: ResMut<Hotbar>,
    mut cooldown: Local<f32>,
    windows:Query<&Window,With<bevy::window::PrimaryWindow>>,
) {
    if keys.just_pressed(KeyCode::KeyI){hotbar.recipe_book=false;hotbar.catalog_open=!hotbar.catalog_open;return;}
    if keys.just_pressed(KeyCode::Escape)&&(hotbar.catalog_open||hotbar.recipe_book){hotbar.catalog_open=false;hotbar.recipe_book=false;return;}
    if hotbar.catalog_open{
        if mouse.just_pressed(MouseButton::Left){if let Ok(w)=windows.get_single(){if let Some(p)=w.cursor_position(){crate::hud::bag_click(&crate::hud::Layout::new(w.width(),w.height()),p,&mut hotbar);}}}
        return;
    }
    if keys.just_pressed(KeyCode::KeyK)&&hotbar.survival{hotbar.recipe_book=!hotbar.recipe_book;hotbar.catalog_open=false;hotbar.recipe_filter=false;hotbar.recipe_page=0;return;}
    if hotbar.recipe_book{
        if mouse.just_pressed(MouseButton::Left){if let Ok(w)=windows.get_single(){if let Some(p)=w.cursor_position(){crate::hud::book_click(&crate::hud::Layout::new(w.width(),w.height()),p,&mut hotbar);}}}
        return;
    }
    let mut m = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        m.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        m.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        m.x += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        m.x -= 1.0;
    }
    if m != Vec2::ZERO {
        input.move_axis = m;
    }
    if keys.pressed(KeyCode::Space) {
        input.jump = true;
    }
    if keys.pressed(KeyCode::ShiftLeft) {
        input.descend = true;
    }
    input.sprint = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    if keys.just_pressed(KeyCode::KeyQ) { input.next_page = true; }
    if keys.just_pressed(KeyCode::KeyC) { input.craft = true; }
    if keys.just_pressed(KeyCode::KeyR) {input.next_recipe=true;}
    if keys.just_pressed(KeyCode::KeyH) {input.eat=true;}
    if keys.just_pressed(KeyCode::KeyG) {input.action=true;}
    if keys.just_pressed(KeyCode::KeyF) {
        input.toggle_fly = true;
    }
    if mouse.pressed(MouseButton::Right) {
        input.look += motion.delta;
    }
    let dt = time.delta_secs();
    let arrows = Vec2::new(
        (keys.pressed(KeyCode::ArrowRight) as i32 - keys.pressed(KeyCode::ArrowLeft) as i32) as f32,
        (keys.pressed(KeyCode::ArrowDown) as i32 - keys.pressed(KeyCode::ArrowUp) as i32) as f32,
    );
    input.look += arrows * 450.0 * dt;

    *cooldown -= dt;
    if mouse.pressed(MouseButton::Left) {
        if *cooldown <= 0.0 {
            input.break_ = true;
            *cooldown = 0.25;
        }
    } else {
        *cooldown = 0.0;
    }
    if mouse.just_pressed(MouseButton::Middle) || keys.just_pressed(KeyCode::KeyE) {
        input.place = true;
    }
    for (i, k) in DIGITS.iter().enumerate() {
        if keys.just_pressed(*k) {
            hotbar.select(i);
        }
    }
    for ev in wheel.read() {
        let dir = if ev.y > 0.0 { -1 } else { 1 };
        let n = 9;
        let next = (hotbar.selected as i32 + dir).rem_euclid(n);
        hotbar.select(next as usize);
    }
}

fn collides(world: &VoxelWorld, feet: Vec3) -> bool {
    let x0 = (feet.x - HALF_W).floor() as i32;
    let x1 = (feet.x + HALF_W - 0.001).floor() as i32;
    let y0 = feet.y.floor() as i32;
    let y1 = (feet.y + BODY_H - 0.001).floor() as i32;
    let z0 = (feet.z - HALF_W).floor() as i32;
    let z1 = (feet.z + HALF_W - 0.001).floor() as i32;
    for x in x0..=x1 {
        for y in y0..=y1 {
            for z in z0..=z1 {
                let cell=IVec3::new(x,y,z);
                if world.solid_for_physics(cell) && overlaps_shape(feet,cell,world.get(cell)) {return true;}
            }
        }
    }
    false
}

/// Surface travel only where a liquid surface is actually present and there is headroom.
pub fn raft_waterline(world:&VoxelWorld,feet:Vec3)->Option<f32>{
    let p=feet.floor().as_ivec3();
    for dy in -2..=1 {
        let c=p+IVec3::Y*dy;
        if world.get(c).is_water() && world.get(c+IVec3::Y)==Block::Air {
            let y=world.liquid_surface(c)+0.20;
            if (feet.y-y).abs()<2.1 && !collides(world,Vec3::new(feet.x,y,feet.z)){return Some(y);}
        }
    }
    None
}
pub fn player_physics(
    time: Res<Time>,
    input: Res<PlayerInput>,
    world: Res<VoxelWorld>,
    spawn: Res<SpawnPoint>,
    hotbar: Res<Hotbar>,
    mut vitals: ResMut<crate::survival::Vitals>,
    mut q: Query<(&mut Transform, &mut Player)>,
) {
    let Ok((mut tf, mut p)) = q.get_single_mut() else { return; };
    let dt = time.delta_secs().min(0.05);

    p.yaw -= input.look.x * LOOK_SENS;
    p.pitch = (p.pitch - input.look.y * LOOK_SENS).clamp(-1.54, 1.54);
    tf.rotation = Quat::from_euler(EulerRot::YXZ, p.yaw, p.pitch, 0.0);

    if input.toggle_fly && !hotbar.survival {
        p.flying = !p.flying;p.rafting=false;
        p.vel = Vec3::ZERO;
    }

    let mut feet = tf.translation - Vec3::Y * EYE;

    let in_water = world.submerged(feet+Vec3::Y*0.5) || world.submerged(tf.translation);


    let fwd = Vec3::new(-p.yaw.sin(), 0.0, -p.yaw.cos());
    let right = Vec3::new(p.yaw.cos(), 0.0, -p.yaw.sin());
    let mut wish = right * input.move_axis.x + fwd * input.move_axis.y;
    // Diving follows the aim vector rather than adding unbounded diagonal speed.
    if in_water&&!p.flying&&!p.rafting&&!input.jump&&!input.descend {
        wish=right*input.move_axis.x+fwd*input.move_axis.y*p.pitch.cos();
    }
    if wish.length() > 1.0 {
        wish = wish.normalize();
    }
    if p.rafting {
        if input.jump||input.descend || raft_waterline(&world,feet).is_none(){p.rafting=false;}
        else if let Some(y)=raft_waterline(&world,feet){
            let next=feet+wish*6.4*dt;feet.y=y;
            if let Some(y)=raft_waterline(&world,next){feet=Vec3::new(next.x,y,next.z);}
            p.vel=Vec3::ZERO;p.on_ground=false;tf.translation=feet+Vec3::Y*EYE;return;
        }
    }
    let fins=if hotbar.count(Block::DiveFins)>0 {1.25}else{1.0};
    let speed = if p.flying {
        11.0
    } else if in_water {
        (if input.sprint && (!hotbar.survival || vitals.hunger>3.0) {4.5}else{3.2})*fins
    } else if input.sprint && (!hotbar.survival || vitals.hunger>3.0) {
        7.2
    } else {
        4.8
    };
    let accel = if p.on_ground || p.flying || in_water { 14.0 } else { 5.0 };
    let k = 1.0 - (-accel * dt).exp();
    let flow=if in_water&&!p.flying{world.horizontal_current(feet+Vec3::Y*0.5)}else{Vec2::ZERO};
    p.vel.x += (wish.x * speed + flow.x - p.vel.x) * k;
    p.vel.z += (wish.z * speed + flow.y - p.vel.z) * k;

    if p.flying {
        p.vel.y = (input.jump as i32 - input.descend as i32) as f32 * 8.0;
    } else if in_water {
        // Swim along the view pitch. Explicit ascent/descent overrides pitch and idle sinks gently.
        let target=if input.jump {3.8*fins} else if input.descend {-3.3*fins}
            else if input.move_axis.y.abs()>0.12 {p.pitch.sin()*input.move_axis.y*speed}
            else {-0.35};
        let current=world.vertical_current(feet+Vec3::Y*0.5);
        let target=(target+current).clamp(-5.5,5.5);
        p.vel.y+=(target-p.vel.y)*(1.0-(-7.0*dt).exp());
        p.vel.y=p.vel.y.clamp(-5.5,5.5);
    } else {
        p.vel.y = (p.vel.y - 28.0 * dt).max(-45.0);
        if input.jump && p.on_ground {
            p.vel.y = 8.6;
        }
    }

    let was_grounded = p.on_ground;
    let mut step_up = false;

    let nx = feet + Vec3::new(p.vel.x * dt, 0.0, 0.0);
    if !collides(&world, nx) {
        feet = nx;
    } else if was_grounded && !p.flying && !in_water && !collides(&world,nx+Vec3::Y*0.51){feet=nx+Vec3::Y*0.51;} else {
        if !collides(&world, nx + Vec3::Y * 1.05) {
            step_up = true;
        }
        p.vel.x = 0.0;
    }
    let nz = feet + Vec3::new(0.0, 0.0, p.vel.z * dt);
    if !collides(&world, nz) {
        feet = nz;
    } else if was_grounded && !p.flying && !in_water && !collides(&world,nz+Vec3::Y*0.51){feet=nz+Vec3::Y*0.51;} else {
        if !collides(&world, nz + Vec3::Y * 1.05) {
            step_up = true;
        }
        p.vel.z = 0.0;
    }
    let vertical=p.vel.y*dt;
    let slices=(vertical.abs()/0.25).ceil().max(1.0) as usize;
    p.on_ground=false;
    for _ in 0..slices {
        let ny=feet+Vec3::Y*(vertical/slices as f32);
        if !collides(&world,ny) {feet=ny;} else {
            p.on_ground=p.vel.y<0.0;
            if hotbar.survival && p.on_ground && !in_water && p.vel.y < -12.0 {
                vitals.health=(vitals.health-((-p.vel.y-12.0)*0.6)).max(0.0);
            }
            p.vel.y=0.0;break;
        }
    }

    // Auto-jump up single-block steps, handy on touch screens.
    if step_up && was_grounded && !p.flying && !in_water && input.move_axis.length() > 0.1 {
        p.vel.y = 8.2;
    }

    if feet.y < -30.0 {
        feet = spawn.0;
        p.vel = Vec3::ZERO;
    }
    feet.y = feet.y.min(world.height_limit() as f32 + 100.0);
    tf.translation = feet + Vec3::Y * EYE;
}

pub fn update_selection(
    world: Res<VoxelWorld>,
    mut selection: ResMut<Selection>,
    hotbar:Res<Hotbar>,
    q: Query<&Transform, With<Player>>,
) {
    let Ok(tf) = q.get_single() else { return; };
    selection.hit = crate::world::raycast_liquids(&world, tf.translation, *tf.forward(), REACH,!hotbar.survival&&hotbar.block()==Block::Water);
}

fn overlaps_shape(feet:Vec3,cell:IVec3,b:Block)->bool{
    let (lo,hi)=b.shape().unwrap_or(([0.;3],[1.;3]));
    let c=cell.as_vec3();let a=c+Vec3::from_array(lo);let z=c+Vec3::from_array(hi);
    feet.x+HALF_W>a.x&&feet.x-HALF_W<z.x&&feet.z+HALF_W>a.z&&feet.z-HALF_W<z.z&&feet.y+BODY_H>a.y&&feet.y<z.y
}

fn salvage_rewards(seed:u32,pos:IVec3)->[(Block,u16);4] {
    let n=hash2(pos.x,pos.z,seed^0xabc63);
    [(Block::Copper,2+(n*3.0) as u16),(Block::Gold,1+(n*2.0) as u16),
        (Block::Pearl,1),(Block::TideCrystal,1)]
}

/// Full-inventory preflight is atomic: no partial rewards, no consumed cache.
fn claim_salvage(hotbar:&mut Hotbar,seed:u32,hit:IVec3)->bool {
    let reward=salvage_rewards(seed,hit);
    if reward.iter().any(|&(b,n)|hotbar.count(b)>999-n){return false;}
    for (b,n) in reward {hotbar.add(b,n);}
    true
}

/// Number of deliberate mining pulses. Tools are reusable in this preview.
fn mining_pulses(block:Block,tool:Block)->Option<u8>{
    use Block::*;
    let pick=matches!(tool,StonePick|IronPick);
    let iron=tool==IronPick;
    if matches!(block,Gold|Crystal|TideCrystal)&&!iron{return None;}
    if matches!(block,Iron|Copper|Quartz)&&!pick{return None;}
    Some(match block {
        Stone|Cobble|Slate|Granite|Basalt|ReefStone|ReefBrick|StoneBricks|Coal|Iron|Copper|Quartz|Gold|Crystal|TideCrystal|PressureBrick=>if iron{1}else if pick{2}else{5},
        Log|PineLog|BirchLog|Driftwood|Planks|PinePlanks|BirchPlanks=>if tool==Hatchet{1}else{3},
        _=>1,
    })
}
pub fn recipe_station(r:crate::launch::Recipe)->Option<Block>{
    match r.output {81|82|85|87=>Some(Block::Kiln),77..=80|86|88..=90|92|93|94|98|100|101|112|113|127..=130|132=>Some(Block::Workbench),97|102|108|114|115|131=>Some(Block::Kiln),_=>None}
}
fn near_station(world:&VoxelWorld,eye:Vec3,station:Block)->bool {
    let p=eye.floor().as_ivec3();
    (-3..=3).any(|x|(-3..=3).any(|z|(-2..=1).any(|y|{
        let c=p+IVec3::new(x,y,z);
        world.get(c)==station&&eye.distance_squared(c.as_vec3()+Vec3::splat(0.5))<=16.0
    })))
}

pub fn block_interaction(
    input: Res<PlayerInput>,
    mut hotbar: ResMut<Hotbar>,
    selection: Res<Selection>,
    mut world: ResMut<VoxelWorld>,
    mut dirty: ResMut<DirtyChunks>,
    mut swing: ResMut<Swing>,
    q: Query<&Transform, With<Player>>,
) {
    let Ok(tf) = q.get_single() else { return; };
    if input.next_page { hotbar.cycle_page(); }
    if hotbar.catalog_open || hotbar.recipe_book{return;}
    if input.next_recipe {hotbar.next_recipe();}
    if input.craft {
        let station=hotbar.selected_recipe().and_then(recipe_station);
        if hotbar.survival && station.is_some_and(|b|!near_station(&world,tf.translation,b)){
            hotbar.notice=format!("Craft near a {}",station.unwrap().name());hotbar.label_timer=3.0;
        }else{hotbar.craft();}
    }
    if input.break_ || input.place {
        swing.0 = 1.0;
    }
    let Some((hit, normal)) = selection.hit else { hotbar.mining=None;return; };
    if hotbar.mining.is_some_and(|(p,_,_,_)|p!=hit) {hotbar.mining=None;}
    if input.place{hotbar.mining=None;}
    if input.break_ {
        let b = world.get(hit);
        if !hotbar.survival&&hotbar.block()==Block::Water&&b.water_level().is_some(){dirty.0.extend(world.set_block(hit,Block::Air));return;}
        if b.is_breakable() {
            if b==Block::SalvageCache {
                if hotbar.survival {
                    if !claim_salvage(&mut hotbar,world.seed,hit) {
                        hotbar.notice="Make room for the salvage".into();hotbar.label_timer=4.0;return;
                    }
                    hotbar.notice="Salvaged copper, gold, pearls and a tide crystal".into();hotbar.label_timer=5.0;
                }
                let replacement=world.replacement_after_break(hit);
                dirty.0.extend(world.set_block(hit,replacement));return;
            }
            if hotbar.survival {
                let tool=if hotbar.count(hotbar.block())>0{hotbar.block()}else{Block::Air};
                let Some(required)=mining_pulses(b,tool) else {
                    hotbar.notice="Use the correct pick to mine this ore".into();hotbar.label_timer=2.0;hotbar.mining=None;return;
                };
                let pulses=match hotbar.mining{Some((p,t,old,n)) if p==hit&&t==b&&old==tool=>n.saturating_add(1),_=>1};
                if pulses<required {
                    hotbar.mining=Some((hit,b,tool,pulses));
                    hotbar.notice=format!("Mining {} {}/{}",b.name(),pulses,required);hotbar.label_timer=1.0;return;
                }
                hotbar.mining=None;
            }
            if hotbar.survival { let drop=if b==Block::Stone {Block::Cobble} else {b}; if hotbar.count(drop)>=999 {return;} hotbar.add(drop,if b==Block::BerryBush {2} else {1}); }
            let replacement=world.replacement_after_break(hit);
            if hotbar.survival && b==Block::Shell && hash2(hit.x,hit.z,world.seed^2201)>0.48 {
                hotbar.add(Block::Pearl,1);
                hotbar.notice="Found a pearl".into();hotbar.label_timer=3.0;
            }
            dirty.0.extend(world.set_block(hit,replacement));
            let tool=hotbar.block();
            if hotbar.survival&&matches!(tool,Block::StonePick|Block::IronPick|Block::Hatchet){hotbar.wear(tool);}
            // Keep block breaking visually calm: no burst particles.
        }
    } else if input.place {
        if normal==IVec3::ZERO{return;}
        let feet=tf.translation-Vec3::Y*EYE;
        let block=hotbar.block();
        if normal==IVec3::Y&&world.get(hit)==block{
            if let Some(full)=block.full_block(){
                if !overlaps_shape(feet,hit,full)&&hotbar.consume(block){dirty.0.extend(world.set_block(hit,full));info!("TRAILCRAFT_SLAB_MERGE");}
                return;
            }
        }
        let target = hit + normal;
        let cur = world.get(target);
        if (cur == Block::Air || cur.water_level().is_some())
            && target.y >= 0
            && target.y < world.height_limit()
            && world.chunks.contains_key(&crate::world::chunk_of(target))
            && !overlaps_shape(feet, target,block)
        {
            let block = hotbar.block();
            if (block==Block::Water||block==Block::WaterJar)&&cur==Block::Water{return;}
            if !(block.is_placeable() || (block==Block::Water&&!hotbar.survival) || (block==Block::WaterJar&&world.generator>=5)) {
                hotbar.notice=format!("{} is an inventory item",block.name());hotbar.label_timer=3.0;return;
            }
            if block.is_aquatic_plant() && !cur.is_water() {
                hotbar.notice="Marine plants need water".into();hotbar.label_timer=3.0;return;
            }
            if hotbar.consume(block) {
                if block==Block::Sponge && cur.water_level().is_some() {
                    // Drain at most a 33-cell sphere; never destroy waterlogged flora or natural solids.
                    dirty.0.extend(world.set_block(target,Block::WetSponge));
                    for y in -2i32..=2 {for z in -2i32..=2 {for x in -2i32..=2 {
                        if x*x+y*y+z*z<=4 {
                            let p=target+IVec3::new(x,y,z);
                            if world.get(p).water_level().is_some() {dirty.0.extend(world.set_block(p,Block::Air));}
                        }
                    }}}
                }else{dirty.0.extend(world.set_block(target,if block==Block::WaterJar{Block::Water}else{block}));}
            }
        }
    }
}

pub fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut Particle)>,
) {
    let dt = time.delta_secs();
    for (e, mut tf, mut p) in &mut q {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        p.vel.y -= 18.0 * dt;
        tf.translation += p.vel * dt;
        tf.scale = Vec3::splat((p.life / 0.7).clamp(0.1, 1.0));
    }
}

pub fn draw_selection(selection: Res<Selection>, world:Res<VoxelWorld>, mut gizmos: Gizmos) {
    if let Some((hit, _)) = selection.hit {
        let (lo,hi)=world.get(hit).shape().unwrap_or(([0.;3],[1.;3]));let lo=Vec3::from_array(lo);let hi=Vec3::from_array(hi);
        gizmos.cuboid(
            Transform::from_translation(hit.as_vec3()+(lo+hi)*0.5).with_scale(hi-lo+Vec3::splat(0.003)),
            Color::srgba(0.0, 0.0, 0.0, 0.9),
        );
    }
}

#[cfg(test)]
mod inventory_tests {
    use super::*;
    use crate::launch::{LaunchConfig,Recipe};
    #[test] fn mining_progression_and_stations(){
        assert_eq!(mining_pulses(Block::Log,Block::Air),Some(3));
        assert_eq!(mining_pulses(Block::Log,Block::Hatchet),Some(1));
        assert_eq!(mining_pulses(Block::Iron,Block::Air),None);
        assert_eq!(mining_pulses(Block::Iron,Block::StonePick),Some(2));
        assert_eq!(mining_pulses(Block::Gold,Block::IronPick),Some(1));
        assert_eq!(recipe_station(Recipe::double(14,1,13,1,81,1)),Some(Block::Kiln));
    }
    #[test] fn creative_and_survival_spending() {
        let mut h=Hotbar::default();
        assert!(h.consume(Block::Dirt));
        h.survival=true;
        assert!(!h.consume(Block::Dirt));
        h.add(Block::Dirt,2);
        assert!(h.consume(Block::Dirt));assert_eq!(h.count(Block::Dirt),1);
        h.add(Block::Dirt,u16::MAX);assert_eq!(h.count(Block::Dirt),999);
    }
    #[test] fn all_eight_pages_and_recipe_are_safe() {
        let mut h=Hotbar{survival:true,recipes:vec![Recipe::single(6,1,8,4)],..Default::default()};
        h.select(5);assert_eq!(h.block(),Block::Log);
        h.craft();assert_eq!(h.count(Block::Planks),0);
        h.add(Block::Log,1);h.craft();assert_eq!(h.count(Block::Log),0);assert_eq!(h.count(Block::Planks),4);
        h.cycle_page();h.select(8);assert_eq!(h.block(),Block::Moss);h.select(999);assert_eq!(h.selected,8);
        h.cycle_page();assert_eq!(h.block(),Block::Basalt);h.cycle_page();assert_eq!(h.block(),Block::BerryBush);h.cycle_page();assert_eq!(h.block(),Block::ReefBrick);h.cycle_page();assert_eq!(h.block(),Block::DriedFish);h.cycle_page();assert_eq!(h.block(),Block::SeaSalt);h.cycle_page();assert_eq!(h.block(),Block::PolishedShell);h.cycle_page();assert_eq!(h.block(),Block::Kiln);h.cycle_page();assert_eq!(h.block(),Block::SlateTile);h.cycle_page();assert_eq!(h.block(),Block::HearthTile);h.cycle_page();assert_eq!(h.block(),Block::BasaltTile);h.cycle_page();assert_eq!(h.block(),Block::PearlLamp);h.cycle_page();assert_eq!(h.block(),Block::Bricks);assert_eq!(h.page,0);
        assert_eq!(LaunchConfig::default().slot,0);
        let mut h=Hotbar{survival:true,recipes:vec![Recipe::double(1,1,13,1,37,1)],..Default::default()};
        h.add(Block::Grass,1);h.craft();assert_eq!(h.count(Block::Grass),1);
        h.add(Block::Coal,1);h.craft();assert_eq!(h.count(Block::Lantern),1);assert_eq!(h.count(Block::Coal),0);
    }
}


#[cfg(test)]
mod salvage_tests {
    use super::*;
    #[test]
    fn salvage_is_atomic_when_one_stack_is_full(){
        let mut h=Hotbar{survival:true,..Default::default()};
        let pos=IVec3::new(-17,12,39);
        h.add(Block::Pearl,999);let before=h.inventory;
        assert!(!claim_salvage(&mut h,42,pos));assert_eq!(h.inventory,before);
        h.inventory[Block::Pearl as usize]=998;
        assert!(claim_salvage(&mut h,42,pos));
        assert_eq!(h.count(Block::Pearl),999);
        assert_eq!(h.count(Block::TideCrystal),1);
        assert!(h.count(Block::Copper)>=2&&h.count(Block::Gold)>=1);
    }
}

#[cfg(test)]
mod recipe_book_tests{
    use super::*;
    use crate::{launch::Recipe,blocks::Block};
    #[test]fn book_prioritizes_owned_ingredients_and_selects_correct_recipe(){
        let a=Recipe::single(6,1,8,4);let b=Recipe::double(107,1,13,1,108,1);
        let mut h=Hotbar{survival:true,recipes:vec![a,b],..Default::default()};
        h.add(Block::RawGame,1);h.add(Block::Coal,1);
        assert_eq!(h.book_recipes()[0],b);assert!(h.choose_recipe(b));assert_eq!(h.selected_recipe(),Some(b));
        h.craft();assert_eq!(h.count(Block::Roast),1);assert_eq!(h.count(Block::RawGame),0);
    }
}

#[cfg(test)]
mod estuary_inventory_tests{
    use super::*;
    #[test]fn owned_bag_assigns_without_duplicating_or_replacing_other_slots(){
        let mut h=Hotbar{survival:true,slots:Some([Block::Air;9]),..Default::default()};
        h.add(Block::Log,5);h.add(Block::Stone,12);
        assert_eq!(h.slot_block(0),Block::Log);assert_eq!(h.slot_block(1),Block::Stone);
        assert_eq!(h.bag_items(),vec![Block::Stone,Block::Log]);
        assert!(!h.assign(Block::Gold));h.select(4);
        assert!(h.assign(Block::Log));assert_eq!(h.slot_block(4),Block::Log);
        assert_eq!(h.slot_block(0),Block::Air);assert_eq!(h.slot_block(1),Block::Stone);
        assert_eq!(h.count(Block::Log),5);
        h.assign(Block::Air);assert_eq!(h.count(Block::Log),5);
    }
    #[test]fn recipe_only_changes_recipe_not_toolbar(){
        let r=crate::launch::Recipe::single(6,1,8,4);
        let mut h=Hotbar{survival:true,slots:Some([Block::Air;9]),recipes:vec![r],..Default::default()};
        h.add(Block::Log,1);let old=h.slots;
        assert!(h.choose_recipe(r));assert_eq!(h.slots,old);assert_eq!(h.selected_recipe(),Some(r));
        h.craft();assert_eq!(h.count(Block::Planks),4);assert_eq!(h.count(Block::Log),0);
    }
}

#[cfg(test)]
mod trailcraft_tests{
    use super::*;
    #[test]fn slab_height_matches_player_collision(){
        let mut w=VoxelWorld::new(1,7);w.chunks.insert(IVec2::ZERO,vec![Block::Air;(crate::world::CS*crate::world::CS*w.height_limit()) as usize]);
        let p=IVec3::new(4,10,4);w.set_block(p,Block::StoneSlab);
        assert!(collides(&w,Vec3::new(4.5,10.3,4.5)));
        assert!(!collides(&w,Vec3::new(4.5,10.5,4.5)));
        w.set_block(p,Block::TimberPost);
        assert!(!collides(&w,Vec3::new(4.01,10.,4.01)));
        assert!(collides(&w,Vec3::new(4.5,10.,4.5)));
    }
    #[test]fn worn_tool_consumes_only_one_and_resets_next_tool(){
        let mut h=Hotbar{survival:true,..Default::default()};h.add(Block::StonePick,2);
        for _ in 0..71{h.wear(Block::StonePick);}
        assert_eq!(h.durability(Block::StonePick),Some((1,72)));
        h.wear(Block::StonePick);assert_eq!(h.count(Block::StonePick),1);
        assert_eq!(h.durability(Block::StonePick),Some((72,72)));
        h.survival=false;h.wear(Block::StonePick);assert_eq!(h.tool_wear[0],0);
    }
    #[test]fn filters_do_not_change_inventory(){
        let mut h=Hotbar{survival:true,..Default::default()};h.add(Block::StoneSlab,2);h.add(Block::Pearl,3);h.add(Block::DiveFins,1);
        let original=h.inventory;h.bag_filter=1;assert_eq!(h.catalog_items(),vec![Block::StoneSlab]);
        h.bag_filter=3;assert!(h.catalog_items().contains(&Block::DiveFins));assert_eq!(original,h.inventory);
    }
}
