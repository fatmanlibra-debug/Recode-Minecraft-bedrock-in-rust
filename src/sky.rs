//! Day/night cycle, sun and moon, stars, fog, clouds and underwater tint.
//!
//! Terrain materials stay immutable. Dynamic sky and fog uniforms carry the day/night
//! transition without forcing chunk material re-uploads on the render thread.

use std::f32::consts::TAU;

use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::asset::RenderAssetUsages;

use crate::blocks::hash2;
use crate::player::{Player, Underwater};
use crate::world::{RenderDist, VoxelWorld};

pub const DAY_LENGTH: f32 = 900.0;

#[derive(Resource)]
pub struct TimeOfDay(pub f32);

#[derive(Component, Clone, Copy, PartialEq)]
pub enum SkyBody {
    Sun,
    Moon,
}

#[derive(Component)]
pub struct Cloud {
    speed: f32,
}

#[derive(Component)]
pub struct Stars;

#[derive(Resource)]
pub struct StarMat(Handle<StandardMaterial>);

#[derive(Resource)]
pub struct CloudMat(Handle<StandardMaterial>);

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn star_mesh() -> Mesh {
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let radius = 480.0;
    for i in 0..220 {
        // Uniform direction on the sphere.
        let z = hash2(i, 1, 31) * 2.0 - 1.0;
        let a = hash2(i, 2, 31) * TAU;
        let r = (1.0 - z * z).sqrt();
        let dir = Vec3::new(r * a.cos(), z, r * a.sin());
        let up = if dir.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let t = dir.cross(up).normalize();
        let b = dir.cross(t).normalize();
        let size = 1.2 + hash2(i, 3, 31) * 1.6;
        let c = dir * radius;
        let base = pos.len() as u32;
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let p = c + t * sx * size + b * sy * size;
            pos.push(p.to_array());
        }
        idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);

    }
    let n = pos.len();
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; n]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0f32, 0.0]; n]);
    mesh.insert_indices(Indices::U32(idx));
    mesh
}

fn cloud_mesh(w:f32,d:f32)->Mesh{
    // Three adjoining, non-overlapping rectangular lobes share a flat base.
    // A single mesh keeps draw overhead low on mobile.
    let mut pos:Vec<[f32;3]>=Vec::new();let mut nor:Vec<[f32;3]>=Vec::new();let mut uv:Vec<[f32;2]>=Vec::new();let mut col:Vec<[f32;4]>=Vec::new();let mut idx:Vec<u32>=Vec::new();
    let faces=[
        ([1.,0.,0.],[0.,1.,0.],[0.,0.,1.]),([-1.,0.,0.],[0.,0.,1.],[0.,1.,0.]),
        ([0.,1.,0.],[0.,0.,1.],[1.,0.,0.]),([0.,-1.,0.],[1.,0.,0.],[0.,0.,1.]),
        ([0.,0.,1.],[1.,0.,0.],[0.,1.,0.]),([0.,0.,-1.],[0.,1.,0.],[1.,0.,0.])
    ];
    for (a,b,z0,z1) in [(-0.50,-0.20,-0.27,0.30),(-0.20,0.25,-0.50,0.50),(0.25,0.50,-0.10,0.35)]{
        let lo=[a*w,0.,z0*d];let hi=[b*w,1.5,z1*d];
        for (n,u,v) in faces {
            let base=pos.len() as u32;
            let shade=if n[1]>0.{1.0}else if n[1]<0.{0.8}else{0.9};
            for (cu,cv) in [(0.,0.),(1.,0.),(1.,1.),(0.,1.)]{
                let p:[f32;3]=std::array::from_fn(|i|lo[i]+(hi[i]-lo[i])*(f32::max(n[i],0.)+cu*u[i]+cv*v[i]));
                pos.push(p);nor.push(n);uv.push([cu,cv]);col.push([shade,shade,shade,1.0]);
            }
            idx.extend([base,base+1,base+2,base,base+2,base+3]);
        }
    }
    let mut mesh=Mesh::new(PrimitiveTopology::TriangleList,RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION,pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL,nor);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0,uv);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR,col);
    mesh.insert_indices(Indices::U32(idx));mesh
}

pub fn setup_sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    config:Res<crate::launch::LaunchConfig>,
    world:Res<VoxelWorld>,
) {
    let quad = meshes.add(Cuboid::new(40.0, 40.0, 1.0));
    let sun_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.95, 0.6),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    let moon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.88, 0.95),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    commands.spawn((Mesh3d(quad.clone()), MeshMaterial3d(sun_mat), Transform::default(), SkyBody::Sun));
    commands.spawn((Mesh3d(quad), MeshMaterial3d(moon_mat), Transform::default(), SkyBody::Moon));

    let star_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.0),
        unlit: true,
        fog_enabled: false,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    if config.graphics!=0 {commands.spawn((
        Mesh3d(meshes.add(star_mesh())),
        MeshMaterial3d(star_mat.clone()),
        Transform::default(),
        Visibility::Hidden,
        Stars,
    ));}
    commands.insert_resource(StarMat(star_mat));

    let cloud_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.95, 1.0),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    for i in 0..(if config.graphics==0 {8} else {16}) {
        let angle=i as f32*2.399963;
        let radius=28.0+hash2(i,1,7)*135.0;
        let x=angle.cos()*radius;
        let z=angle.sin()*radius;
        let sx = 13.0 + hash2(i, 3, 7) * 20.0;
        let sz = 8.0 + hash2(i, 4, 7) * 12.0;
        commands.spawn((
            Mesh3d(meshes.add(cloud_mesh(sx,sz))),
            MeshMaterial3d(cloud_mat.clone()),
            Transform::from_xyz(x, if world.generator>=7{196.0}else if world.generator>=5{164.0}else{68.0}, z),
            Cloud { speed: 0.35 + hash2(i, 5, 7) * 0.45 },
        ));
    }
    commands.insert_resource(CloudMat(cloud_mat));
}

pub fn update_sky(
    time: Res<Time>,
    mut tod: ResMut<TimeOfDay>,
    world: Res<VoxelWorld>,
    dist: Res<RenderDist>,
    star_mat: Res<StarMat>,
    cloud_mat: Res<CloudMat>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut clear: ResMut<ClearColor>,
    mut underwater_res: ResMut<Underwater>,
    mut fog: Query<&mut DistanceFog>,
    player: Query<&Transform, With<Player>>,
    mut bodies: Query<(&mut Transform, &mut Visibility, &SkyBody), Without<Player>>,
    mut stars: Query<(&mut Transform, &mut Visibility), (With<Stars>, Without<Player>, Without<SkyBody>)>,
    mut clouds: Query<
        (&mut Transform, &mut Visibility, &Cloud),
        (Without<Player>, Without<SkyBody>, Without<Stars>),
    >,
    mut transition: Local<(Vec4, f32)>,
) {
    let dt = time.delta_secs();
    tod.0 = (tod.0 + dt / DAY_LENGTH).fract();
    let Ok(pt) = player.get_single() else { return; };

    let a = tod.0 * TAU;
    let elev = a.sin();
    let sun_dir = Vec3::new(a.cos() * 0.85, elev, 0.35).normalize();
    let day = smooth(-0.08, 0.22, elev);
    let dusk = (1.0 - elev.abs() / 0.28).clamp(0.0, 1.0);
    let night = 1.0 - day;

    let day_col = Vec3::new(0.50, 0.73, 0.96);
    let night_col = Vec3::new(0.025, 0.035, 0.075);
    let dusk_col = Vec3::new(0.90, 0.48, 0.30);
    let mut sky = night_col.lerp(day_col, day);
    sky = sky.lerp(dusk_col, dusk * 0.6);

    // Hysteresis follows actual rendered triangle heights, including flowing edges.
    let margin=if underwater_res.0{-0.045}else{0.045};
    let underwater=world.submerged(pt.translation+Vec3::Y*margin);
    let target=if underwater {1.0} else {0.0};
    transition.1 += (target-transition.1)*(1.0-(-dt.min(0.1)*9.0).exp());
    if underwater_res.0 != underwater {
        underwater_res.0 = underwater;
        info!("TIDES_ENV submerged={} position={:?}",underwater,pt.translation);
    }
    let end = (dist.0 * 16) as f32;
    let depth=(world.sea_level() as f32+0.875-pt.translation.y).max(0.0);
    let deep=(depth/64.0).clamp(0.0,1.0);
    let wet=if world.generator>=7{Vec3::new(0.065,0.34,0.52).lerp(Vec3::new(0.025,0.12,0.23),deep)}else{Vec3::new(0.075,0.30,0.42)};
    let fog_col=sky.lerp(wet*(0.55+0.45*day),transition.1);
    let underwater_far=if world.generator>=7{(34.0-depth*0.30).max(14.0)}else{(29.0-depth*0.45).max(15.0)};
    // Keep nearby surfaces legible at night; darken farther terrain through fog.
    let dry_start=end*(0.14+0.48*day);
    let start=dry_start+(1.5-dry_start)*transition.1;
    let far=end-4.0+(underwater_far-(end-4.0))* transition.1;
    let fog_color = Color::srgb(fog_col.x, fog_col.y, fog_col.z);
    if clear.0!=fog_color {clear.0 = fog_color;}
    for mut f in &mut fog {
        f.color = fog_color;
        f.falloff = FogFalloff::Linear { start, end: far };
    }

    // Only background stars and clouds change material tint; terrain/water assets are immutable.
    let night_tint = Vec3::new(0.20, 0.24, 0.40);
    let dusk_tint = Vec3::new(1.0, 0.80, 0.66);
    let mut tint = night_tint.lerp(Vec3::ONE, day);
    tint = tint.lerp(tint * dusk_tint, dusk * 0.6);
    // Underwater tint is baked per face; only fog changes on crossing the surface.
    let new_tint = tint.extend(0.0);
    if (new_tint - transition.0).abs().max_element() > 0.004 {
        transition.0 = new_tint;
        if let Some(m) = materials.get_mut(&cloud_mat.0) {
            let c = Vec3::new(0.92, 0.95, 1.0) * (0.22 + 0.78 * day);
            m.base_color = Color::srgb(c.x, c.y, c.z);
        }
        if let Some(m) = materials.get_mut(&star_mat.0) {
            m.base_color = Color::srgba(1.0, 1.0, 1.0, (night * 1.4 - 0.4).clamp(0.0, 1.0));
        }
    }

    for (mut tf, mut vis, body) in &mut bodies {
        let dir = if *body == SkyBody::Sun { sun_dir } else { -sun_dir };
        tf.translation = pt.translation + dir * 450.0;
        tf.look_at(pt.translation, Vec3::Y);
        let up = if *body == SkyBody::Sun { elev > -0.15 } else { elev < 0.15 };
        *vis = if up && !underwater { Visibility::Inherited } else { Visibility::Hidden };
    }
    for (mut tf, mut vis) in &mut stars {
        tf.translation = pt.translation;
        tf.rotation = Quat::from_rotation_z(a);
        *vis = if night > 0.45 && !underwater { Visibility::Inherited } else { Visibility::Hidden };
    }

    for (mut tf, mut vis, cloud) in &mut clouds {
        *vis=if underwater {Visibility::Hidden}else{Visibility::Inherited};
        tf.translation.x += cloud.speed * dt;
        let dx = tf.translation.x - pt.translation.x;
        let dz = tf.translation.z - pt.translation.z;
        if dx > 200.0 {
            tf.translation.x -= 400.0;
        } else if dx < -200.0 {
            tf.translation.x += 400.0;
        }
        if dz > 200.0 {
            tf.translation.z -= 400.0;
        } else if dz < -200.0 {
            tf.translation.z += 400.0;
        }
    }
}

