//! Estuary texture set: original, deterministic sixteen-pixel material tiles.
//! Deliberate clusters, bevels and directional grain replace per-pixel white noise.
//! IDs and dimensions remain unchanged for existing worlds and imported packs.
use crate::blocks::*;
#[path="atelier_tiles.rs"] mod atelier_tiles;
#[path="deepwater_tiles.rs"] mod deepwater_tiles;

type Rgb=[u8;3];
fn rgb(p:Rgb)->[u8;4]{[p[0],p[1],p[2],255]}
fn tint(p:Rgb,t:i32)->[u8;4]{rgb(p.map(|v|(v as i32+t).clamp(0,255) as u8))}
fn mix(a:Rgb,b:Rgb,k:f32)->Rgb{std::array::from_fn(|i|(a[i] as f32*(1.-k)+b[i] as f32*k).round() as u8)}
fn h(x:i32,y:i32,s:u32)->f32{hash2(x,y,s)}
fn variation(x:i32,y:i32,s:u32)->i32{
    // Sparse detail on broad, low-contrast patches: stable even when minified.
    ((h(x/3,y/3,s)-0.5)*14.0+(h(x,y,s+91)-0.5)*5.0).round() as i32
}
// Periodic, irregular mineral/leaf clusters. Neighbouring tiles join
// visually without a rigid grid; seeded centers are shared across tile edges.
fn patch(x:i32,y:i32,seed:u32)->(f32,f32) {
    let (cx,cy)=(x.div_euclid(4),y.div_euclid(4));
    let mut nearest=100.0; let mut value=0.0;
    for gy in cy-1..=cy+1 {for gx in cx-1..=cx+1{
        let (u,v)=(gx.rem_euclid(4),gy.rem_euclid(4));
        let px=(gx*4) as f32+0.5+3.0*h(u,v,seed);
        let py=(gy*4) as f32+0.5+3.0*h(u,v,seed+1);
        let d=(x as f32-px).powi(2)+(y as f32-py).powi(2);
        if d<nearest{nearest=d;value=h(u,v,seed+2);}
    }}
    (nearest,value)
}
fn mineral(x:i32,y:i32,seed:u32,base:Rgb,dark:Rgb,light:Rgb)->[u8;4]{
    let (d,a)=patch(x,y,seed);
    let p=if a<0.25{mix(base,dark,0.62)}else if a>0.72{mix(base,light,0.58)}else{base};
    tint(p,variation(x,y,seed)/2+if d<1.4{4}else{0})
}
fn stone(x:i32,y:i32,seed:u32,p:Rgb)->[u8;4]{
    mineral(x,y,seed,p,p.map(|v|v.saturating_sub(30)),p.map(|v|v.saturating_add(25)))
}
fn soil(x:i32,y:i32,seed:u32,base:Rgb,pebble:Rgb)->[u8;4]{
    let cx=x.div_euclid(4);let cy=y.div_euclid(4);
    let dot_x=(h(cx,cy,seed)*3.0) as i32+1;
    let dot_y=(h(cx,cy,seed+4)*3.0) as i32+1;
    let d=(x%4-dot_x).abs()+(y%4-dot_y).abs();
    let p=if d==0&&h(cx,cy,seed+5)>0.47{pebble}else{base};
    tint(p,variation(x,y,seed))
}
fn foliage(x:i32,y:i32,seed:u32,shade:Rgb,mid:Rgb,tip:Rgb)->[u8;4]{
    let (d,a)=patch(x,y,seed);
    let base=if a<0.22 {mix(mid,shade,0.73)} else if a>0.72 {mix(mid,tip,0.78)} else {mid};
    let micro=h(x,y,seed+41);
    let p=if d<1.30&&micro>0.48 {mix(base,tip,0.50)}
        else if micro<0.12 {mix(base,shade,0.48)}else{base};
    tint(p,variation(x,y,seed)/3)
}
fn bark(x:i32,y:i32,seed:u32,base:Rgb,deep:Rgb,light:Rgb)->[u8;4]{
    let bend=((y/5)+(h(x/4,0,seed)*3.) as i32)%3;
    let n=(x+bend)%5;
    let p=if n==0{deep}else if n==1{light}else if n==4&&h(x/5,y/4,seed)>0.64{deep}else{base};
    tint(p,variation(x,y,seed))
}
fn rings(x:i32,y:i32,base:Rgb,edge:Rgb,light:Rgb)->[u8;4]{
    let dx=(x as f32-7.5).abs();let dy=(y as f32-7.5).abs();
    let r=(dx.max(dy)*0.76+(dx*dx+dy*dy).sqrt()*0.24).floor() as i32;
    tint(if x==0||y==0||x==15||y==15||r>=7{edge}else if r%3==0{mix(base,edge,0.3)}else if r%3==1{light}else{base},variation(x,y,22)/2)
}
fn slats(x:i32,y:i32,p:Rgb,seed:u32)->[u8;4]{
    let row=y/4;let join=(row*5+3)%16;
    if y%4==3||x==join{return tint(p,-44)}
    let bevel=if y%4==0||x==(join+1)%16 {14}else if y%4==2{-7}else{0};
    let grain=if (x+row*3)%7<3&&h(x/5,row,seed)>0.4{-8}else{4};
    tint(p,bevel+grain+((h(row,0,seed)-0.5)*18.) as i32+variation(x,y,seed)/2)
}
fn masonry(x:i32,y:i32,base:Rgb,mortar:Rgb,w:i32,height:i32,seed:u32)->[u8;4]{
    let row=y/height;let xx=x+(row%2)*w/2;let u=xx%w;let v=y%height;
    if u==w-1||v==height-1{return tint(mortar,variation(x,y,seed)/2)}
    let bevel=if u==0||v==0{15}else if u==w-2||v==height-2{-10}else{0};
    tint(base,bevel+((h(xx/w,row,seed)-0.5)*20.0) as i32+variation(x,y,seed)/2)
}
fn cobbles(x:i32,y:i32,base:Rgb,seed:u32)->[u8;4]{
    // Four staggered irregular stones per row with bevelled edges; no square grid.
    let row=y/5;let off=(row%2)*3;let xx=x+off;
    let local=xx%6;let v=y%5;
    let corner=(v==0||v==4)&&(local==0||local>=4);
    let stone=((h(xx/6,row,seed)-0.5)*35.) as i32;
    tint(base,if v==4||local==5||corner{-38}else if v==0||local==0{stone+17}else if local==4||v==3{stone-10}else{stone+variation(x,y,seed)})
}
fn ore(x:i32,y:i32,host:Rgb,gem:Rgb,seed:u32)->[u8;4]{
    // Small asymmetrical embedded veins, not random square speckles.
    let shift=(seed%5) as i32-2;
    let a=[(3,4),(11,3),(7,9),(12,13),(2,13)];
    for (i,(cx,cy)) in a.into_iter().enumerate(){
        let dx=(x-cx-shift).abs();let dy=(y-cy).abs();
        if dx+dy*2<=3+(i%2) as i32{
            return tint(gem,if y<cy{20}else if dy==0&&dx<2{7}else{-18});
        }
    }
    stone(x,y,seed,host)
}
fn patterned(x:i32,y:i32,base:Rgb,seed:u32,style:u8)->[u8;4]{
    let d=match style{
        0=>if (x+y*2)%9==0 {18}else if (x+y*2)%9==1{-11}else{0}, // crystal strata
        1=>if (x+y/2)%5==0 {-25}else if (x+y/2)%5==1{12}else{0}, // reed grain
        2=>if y%6==0 {-17}else if y%6==1{9}else{0}, // layered sediment
        3=>{let a=h(x/3,y/3,seed);if a<0.24{-30}else if a>0.78{12}else{0}}, // porous
        _=>0
    };
    tint(base,d+variation(x,y,seed))
}
fn hardware(x:i32,y:i32,base:Rgb,inset:Rgb,seed:u32)->[u8;4]{
    let edge=x.min(15-x).min(y.min(15-y));
    let p=if edge<=1{base}else if edge==2{mix(base,inset,0.30)}else if x==3||y==3{mix(inset,[255,255,230],0.22)}else if x==12||y==12{mix(inset,base,0.45)}else{inset};
    tint(p,variation(x,y,seed)/2)
}
fn coral(x:i32,y:i32,base:Rgb,seed:u32)->[u8;4]{
    let cx=x%5-2;let cy=y%5-2;
    let d=cx.abs()+cy.abs();
    tint(base,if d==0{-44}else if d<=2{16}else{-6}+variation(x,y,seed))
}
fn icon(tile:usize,x:i32,y:i32)->[u8;4]{
    let bg=[28,39,44];let steel=[161,189,185];let wood=[149,112,66];let gold=[223,181,98];
    let dx=x-7;let dy=y-7;
    let (draw,color)=match tile{
        T_DIVE_MASK=>((2..=13).contains(&x)&&(5..=10).contains(&y),if y==5||y==10||x==7||x==2||x==13{steel}else{[69,139,155]}),
        T_FISH|T_DRIED_FISH=>((dx.abs()<=5&&dy.abs()<=2)||(x>=11&&(y-7).abs()<=x-10),if tile==T_FISH{[108,179,198]}else{[190,135,79]}),
        T_RAFT=>((2..=13).contains(&x)&&(4..=12).contains(&y),if y%3==1||x==4||x==11{[96,69,44]}else{wood}),
        T_FISHING_ROD=>((x+y-15).abs()<=1||x==12&&(2..=11).contains(&y),if x>=12{steel}else{wood}),
        T_REEF_SPEAR=>((x+y-15).abs()<=1||x>=9&&y<=5&&(x+y-13).abs()<=3,if x>=9&&y<=5{steel}else{wood}),
        T_WATER_JAR|T_FISH_JAR=>((3..=12).contains(&x)&&(3..=13).contains(&y),if y<=4||x==3||x==12||y==13{steel}else if tile==T_FISH_JAR&&dx.abs()+dy.abs()<=3{gold}else{[59,124,145]}),
        T_SOUNDING_COMPASS=>(dx*dx+dy*dy<39,if (dx+dy).abs()<=1{[196,101,72]}else if dx*dx+dy*dy>25{gold}else{[64,97,102]}),
        T_DIVE_FINS=>((x==3||x==4||x==10||x==11)&&(2..=6).contains(&y)||(2..=6).contains(&x)&&(6..=13).contains(&y)||(9..=13).contains(&x)&&(6..=13).contains(&y),[76,147,144]),
        T_PEARL=>(dx*dx+dy*dy<27,if dx+dy<0{[224,238,220]}else{[160,192,187]}),
        T_BOUGH=>((x+y-15).abs()<=1&&(2..=13).contains(&x),wood),
        T_STONE_PICK|T_IRON_PICK=>(((x+y-15).abs()<=1&&(3..=12).contains(&x))||((x-y-7).abs()<=1&&(8..=14).contains(&x)),if x>=8&&y<=6 {if tile==T_STONE_PICK {[115,126,129]}else{steel}}else{wood}),
        T_HATCHET=>(((x+y-15).abs()<=1&&(2..=12).contains(&x))||(x>=9&&x<=14&&y>=2&&y<=7),if x>=9&&y<=7{[194,113,68]}else{wood}),
        T_CUTLASS=>(((x+y-15).abs()<=1&&(2..=13).contains(&x))||((x-y).abs()<=1&&(5..=10).contains(&x)),if x>=7&&y<=8{steel}else{gold}),
        T_IRON_INGOT|T_COPPER_INGOT=>((3..=12).contains(&x)&&(5..=10).contains(&y)&&(y!=5||x>=5),if tile==T_IRON_INGOT{steel}else{[199,127,79]}),
        T_KELP_CAKE=>((dx.abs()<=5&&dy.abs()<=3)||(dx.abs()<=3&&dy.abs()<=4),if (x+y)%4==0 {[149,163,80]}else{[72,110,53]}),
        T_RAW_GAME=>((dx*dx+dy*dy*2)<34||(x>=11&&dy.abs()<=1),if x>=11{[220,210,185]}else{[162,69,74]}),
        T_ROAST=>((dx*dx+dy*dy*2)<34||(x>=11&&dy.abs()<=1),if x>=11{[220,210,185]}else if (x+y)%5==0{[116,65,40]}else{[191,113,62]}),
        T_HIDE=>((dx.abs()<=4&&dy.abs()<=5)||(dx.abs()<=6&&dy.abs()<=2),if (x+y*3)%7==0{[227,193,141]}else{[151,104,63]}),
        T_BANDAGE=>((3..=12).contains(&x)&&(4..=11).contains(&y),if x==6||x==7||y==7||y==8{[165,82,68]}else{[213,219,199]}),
        T_BERRY_PRESERVE=>((4..=11).contains(&x)&&(5..=13).contains(&y)||(5..=10).contains(&x)&&y==4,if y<=5{gold}else{[117,49,91]}),
        T_HOE=>(((x+y-15).abs()<=1&&(3..=13).contains(&x))||(y==3&&(7..=13).contains(&x))||(x==12&&(3..=6).contains(&y)),if x>=8&&y<=6{steel}else{wood}),
        T_SEED_POUCH=>((dx.abs()<=4&&dy>=-4&&dy<=5)||(dx.abs()<=2&&dy==-5),if y==3||x==5{gold}else{[111,133,75]}),
        T_GRAIN=>((x+y-15).abs()<=1&&(3..=12).contains(&x)||(x>=7&&y<=8&&(x+y-12).abs()<=2),if y<8{[220,175,72]}else{wood}),
        T_FLATBREAD=>((dx.abs()*dx.abs()+dy.abs()*dy.abs()*2)<43,if (x+2*y)%5==0{[162,105,58]}else{[207,170,107]}),
        T_REED_VEST|T_IRON_VEST=>((3..=12).contains(&x)&&(3..=12).contains(&y)&&!(y<6&&(6..=9).contains(&x)),if tile==T_IRON_VEST{steel}else{[134,146,72]}),
        T_SEA_SALT=>(dy>=-4&&dy<=5&&dx.abs()<=2+((dy+4)/2),[223,220,191]),
        _=>(dx.abs()<=5&&dy.abs()<=5,steel),
    };
    if draw{tint(color,if y<6{12}else if y>10{-16}else{0})}else{rgb(bg)}
}
// Original material studies. Small tapered blade/dirt clusters and rock
// fracture motifs are sampled without white-noise checkerboards.
const TURF:[&str;16]=[
    "2332233232223322","2343222334322323","2232334232323432","3323232233232322",
    "4322323234322333","2323432322234232","3232234323322323","2233232232323432",
    "3322323432323223","2343232233432322","2232323322323432","3234322323232323",
    "2332233234322322","3223432322323323","4322323233432322","2323234322323432"];
const EARTH:[&str;16]=[
    "2222332222232223","2133322232322232","1232232322231322","2232223322322223",
    "2322322222232232","3232223322133222","2321332232212323","2223222323222232",
    "3322232322323222","2232322133222232","2322232212322323","2133222232232222",
    "1232223322321322","2232322232222323","2322233322133222","3232222322212323"];
const ROCK:[&str;16]=[
    "2233332222211222","2333222222122222","3322222333222233","2222233332222333",
    "2222333222223322","2233322221233222","2332222212322222","3222222332222233",
    "2222333332222333","2233322222223322","2332222212222222","3322222122333222",
    "2222233323332222","2222333233222222","2223332222221222","2233322222212222"];
fn motif(a:&[&str;16],x:i32,y:i32,palette:&[Rgb;5])->[u8;4]{
    rgb(palette[(a[y.rem_euclid(16) as usize].as_bytes()[x.rem_euclid(16) as usize]-b'0') as usize])
}
fn turf(x:i32,y:i32)->[u8;4]{motif(&TURF,x,y,&[[43,75,40],[60,92,47],[86,125,55],[101,142,65],[127,155,78]])}
fn earth(x:i32,y:i32)->[u8;4]{motif(&EARTH,x,y,&[[87,57,42],[102,70,48],[128,89,61],[148,106,69],[173,132,88]])}
fn rock(x:i32,y:i32)->[u8;4]{motif(&ROCK,x,y,&[[85,89,88],[105,111,108],[130,136,129],[146,151,144],[164,169,157]])}
fn dune(x:i32,y:i32)->[u8;4]{
    let f=(x as f32*0.3926991+(y as f32*0.3926991).sin()*1.4).sin();
    let grain=if h(x,y,455)>0.86{7}else{0};
    tint([215,194,153],(f*6.0) as i32+grain)
}
pub fn pixel(tile:usize,x:i32,y:i32)->[u8;4]{
    // Broad material shapes stay readable through mip levels. The periodic
    // patterns below are sampled once when creating the atlas and hand icons.
    let (u,v)=(x.rem_euclid(16),y.rem_euclid(16));
    let grain=|seed|((h(u,v,seed)-0.5)*9.0) as i32;
    match tile {
        T_KELP|T_SEAGRASS=>{
            let blade=(u+[0,0,1,1,2,2,2,1,1,0,0,0,-1,-1,-1,0][v as usize]).rem_euclid(8);
            let green=if tile==T_KELP{[37,116,91]}else{[94,160,85]};
            let vein=(v+blade*2)%6;
            return tint(green,grain(44)+match blade{0=>-35,1=>-19,4=>34,5=>16,_ if vein<=1=>10,_=>-3});
        }
        T_AMBER_CORAL|T_ROSE_CORAL|T_INDIGO_CORAL=>{
            let base=match tile{T_AMBER_CORAL=>[229,133,49],T_ROSE_CORAL=>[212,75,106],_=>[122,92,201]};
            let (d,a)=patch(u,v,tile as u32+97);
            let light=if d<0.9{-53}else if d<2.7{38}else if d<4.5{10}else{-18};
            return tint(base,light+(a*20.) as i32-10);
        }
        T_REEF_BRICK=>return masonry(u,v,[51,143,134],[24,79,85],8,8,257),
        T_BRICKS=>return masonry(u,v,[176,83,58],[216,166,123],8,4,455),
        T_COBBLE|T_REEF_STONE|T_GRAVEL=>{
            let (d,a)=patch(u,v,62+tile as u32);
            let base=match tile{T_COBBLE=>[120,126,133],T_REEF_STONE=>[57,127,126],_=>[143,132,125]};
            let edge=if d>7.{-34}else if d<1.6{14}else{0};
            return tint(base,edge+grain(88)+(a*38.) as i32-19);
        }
        T_SLATE|T_SANDSTONE=>{
            let layer=(v+if (3..9).contains(&u){1}else{0})%8;
            return tint(if tile==T_SLATE{[68,80,101]}else{[211,173,116]},grain(37)+[-22,12,6,1,-4,-9,8,5][layer as usize]);
        }
        T_BIRCH_LEAVES|T_MOSS=>{
            let (d,a)=patch(u,v,312);
            return tint(if tile==T_MOSS{[77,125,68]}else{[135,168,64]},grain(12)+(a*48.) as i32-24+if d>6.{-30}else{0});
        }
        T_BIRCH_LOG=>{
            let grain_line=if (u+v*3)%8<3 && v%4==1{-94}else{0};
            return tint([217,204,172],grain_line+grain(12)-(u%4)*5);
        }
        T_BIRCH_PLANKS=>return slats(u,v,[215,186,131],213),
        T_WATER=>return water_pixel(u,v),
        T_GRASS_TOP|T_GRASS_SIDE|T_DIRT=>{
            let edge=[4,4,5,7,5,4,3,3,5,6,6,4,4,5,3,4][u as usize];
            if tile==T_GRASS_TOP || (tile==T_GRASS_SIDE && v<edge){
                let (d,a)=patch(u,v,332);
                let sprig=(u+2*v)%8;
                let p=if sprig<2 && h(u/4,v/2,113)>0.58{[164,193,80]}
                    else if a<0.24{[76,133,60]}else if a>0.7{[132,176,66]}else{[106,157,60]};
                return tint(p,grain(17)+if d>6.{-16}else if d<1.2{10}else{0}+if tile==T_GRASS_SIDE{-5*v}else{0})
            }
            let (d,a)=patch(u,v,51);
            let p=if d<1.4 && a>0.68{[171,137,98]}else if a<0.32{[111,73,54]}else{[140,96,65]};
            return tint(p,grain(44)+if tile==T_GRASS_SIDE && v==edge{-28}else{0})
        }
        T_STONE=>{
            let k=(v+[0,0,1,1,1,1,0,0,0,0,0,1,2,2,1,0][u as usize])%16;
            let a=h((u+k/4*3)%16/4,k/2,41);
            let p=if a<0.22{[102,108,119]}else if a>0.76{[147,151,151]}else{[125,130,137]};
            return tint(p,grain(18)+if (k==4 && u<7)||(k==11 && u>=9){-17}else{0})
        }
        T_SAND=>{
            let (_,a)=patch(u,v,623);
            let ripple=(v+[0,0,1,1,1,1,2,2,2,1,1,1,0,0,0,0][u as usize])%8;
            return tint([229,202,152],grain(51)+if ripple==0 && a>0.35{14}else if ripple==1{-9}else{0})
        }
        T_LEAVES=>{
            let (d,a)=patch(u,v,121);
            let p=if d>5.0{[28,72,53]}else if a<0.28{[44,97,54]}else if d<1.6{[113,163,70]}else{[66,130,60]};
            return tint(p,grain(222))
        }
        T_LOG_TOP=>return rings(u,v,[185,132,78],[80,48,34],[213,166,99]),
        T_LOG_SIDE=>{
            let band=(u+if (6..=10).contains(&v)&&u<8{1}else{0})%8;
            return tint([122,80,45],grain(88)+[-33,-12,16,8,-8,-26,9,1][band as usize])
        }
        T_PLANKS=>return slats(u,v,[193,138,80],37),
        T_STONE_BRICKS=>return masonry(u,v,[134,139,148],[67,74,86],8,4,721),
        _=>{}
    }
    if let Some(p)=deepwater_tiles::pixel(tile,x,y){return p;}
    if let Some(p)=atelier_tiles::pixel(tile,x,y){return p;}
    let s=tile as u32*37+17;
    match tile {
        T_GRASS_TOP=>turf(x,y),
        T_DIRT=>earth(x,y),
        T_GRASS_SIDE=>{
            let edge=[4,5,5,4,3,4,6,6,5,4,3,4,5,4,4,4][x as usize];
            if y<edge{turf(x,y)}else if y==edge{tint([112,80,53],-13)}else{earth(x,y)}
        }
        T_STONE=>rock(x,y),
        T_COBBLE=>cobbles(x,y,[116,121,119],s),
        T_SAND=>dune(x,y),
        T_LOG_SIDE=>bark(x,y,s,[111,78,49],[70,48,32],[147,108,65]),
        T_LOG_TOP=>rings(x,y,[175,130,79],[90,62,38],[194,153,99]),
        T_LEAVES=>foliage(x,y,s,[46,78,39],[76,111,51],[113,143,68]),
        T_PLANKS=>slats(x,y,[180,137,86],s),
        T_BRICKS=>masonry(x,y,[158,77,59],[98,92,83],8,4,s),
        T_BEDROCK=>cobbles(x,y,[65,72,75],s),
        T_WATER=>water_pixel(x,y),
        T_SNOW=>stone(x,y,s,[224,234,232]),
        T_COAL=>ore(x,y,[124,129,128],[49,53,54],s),
        T_IRON=>ore(x,y,[124,129,128],[193,152,113],s),
        T_GRAVEL=>cobbles(x,y,[129,117,106],s),
        T_CLAY=>stone(x,y,s,[151,166,171]),
        T_SANDSTONE=>patterned(x,y,[195,169,116],s,2),
        T_SLATE=>patterned(x,y,[82,96,109],s,2),
        T_COPPER=>ore(x,y,[112,123,120],[181,107,68],s),
        T_MOSS=>foliage(x,y,s,[48,79,45],[78,111,51],[111,137,66]),
        T_PINE_LOG=>bark(x,y,s,[82,57,40],[48,34,28],[111,79,53]),
        T_PINE_LEAVES=>foliage(x,y,s,[28,67,55],[46,95,75],[71,126,89]),
        T_BIRCH_LOG=>bark(x,y,s,[203,197,167],[78,79,71],[225,219,189]),
        T_BIRCH_LEAVES=>foliage(x,y,s,[65,94,37],[104,139,54],[142,169,69]),
        T_PINE_PLANKS=>slats(x,y,[116,81,52],s),
        T_BIRCH_PLANKS=>slats(x,y,[202,177,120],s),
        T_STONE_BRICKS=>masonry(x,y,[124,132,133],[65,73,78],8,5,s),
        T_SAND_BRICKS=>masonry(x,y,[199,169,112],[128,104,74],8,5,s),
        T_BASALT=>bark(x,y,s,[57,66,73],[34,42,48],[83,91,94]),
        T_GRANITE=>stone(x,y,s,[151,105,89]),
        T_GOLD=>ore(x,y,[91,105,114],[218,166,64],s),
        T_QUARTZ=>ore(x,y,[101,110,118],[223,213,185],s),
        T_CRYSTAL=>ore(x,y,[87,96,106],[155,114,199],s),
        T_ICE=>patterned(x,y,[133,190,210],s,0),
        T_PACKED_SNOW=>stone(x,y,s,[193,218,226]),
        T_TERRACOTTA=>patterned(x,y,[169,94,72],s,2),
        T_LANTERN=>hardware(x,y,[96,71,48],[239,191,87],s),
        T_BERRY=>if (x%5==1&&y%4==1)||(x%7==2&&y%6==3){tint([185,64,81],8)}else{foliage(x,y,s,[37,79,48],[63,115,59],[104,151,76])},
        T_KELP=>patterned(x,y,[63,116,74],s,1),
        T_SEAGRASS=>patterned(x,y,[97,157,80],s,1),
        T_AMBER_CORAL=>coral(x,y,[215,133,68],s),
        T_ROSE_CORAL=>coral(x,y,[199,93,123],s),
        T_INDIGO_CORAL=>coral(x,y,[118,116,187],s),
        T_SHELL=>rings(x,y,[210,178,142],[154,125,97],[231,213,180]),
        T_REEF_STONE=>cobbles(x,y,[80,144,132],s),
        T_REEF_BRICK=>masonry(x,y,[84,151,142],[42,88,85],8,5,s),
        T_TIDE_CRYSTAL=>patterned(x,y,[85,185,187],s,0),
        T_SEA_LAMP=>hardware(x,y,[63,112,111],[171,221,185],s),
        T_SALTSTONE=>stone(x,y,s,[188,204,191]),
        T_DRIFTWOOD=>bark(x,y,s,[133,111,83],[83,69,52],[169,144,109]),
        T_WOVEN_REED=>patterned(x,y,[154,165,90],s,1),
        T_AIR_BELL=>hardware(x,y,[78,117,132],[158,200,205],s),
        T_SPONGE=>patterned(x,y,[201,177,75],s,3),
        T_WET_SPONGE=>patterned(x,y,[125,146,69],s,3),
        T_SHELL_TILE=>masonry(x,y,[218,196,174],[141,126,113],4,4,s),
        T_ROPE=>patterned(x,y,[161,132,76],s,1),
        T_ANCHOR=>hardware(x,y,[63,84,94],[131,151,155],s),
        T_BARNACLE_STONE=>ore(x,y,[99,132,127],[202,196,166],s),
        T_VENT_STONE=>hardware(x,y,[71,90,94],[65,151,135],s),
        T_SINKWELL=>hardware(x,y,[90,91,105],[36,61,81],s),
        T_SALVAGE_CACHE=>hardware(x,y,[84,121,116],[140,105,63],s),
        T_PRESSURE_BRICK=>masonry(x,y,[66,106,116],[38,65,73],8,5,s),
        T_WORKBENCH=>hardware(x,y,[117,76,44],[176,138,81],s),
        T_KILN=>if (4..=11).contains(&x)&&(5..=11).contains(&y){hardware(x,y,[83,76,69],[47,43,38],s)}else{masonry(x,y,[115,105,91],[64,60,55],8,4,s)},
        T_SEA_GLASS=>hardware(x,y,[76,139,151],[147,204,203],s),
        T_COPPER_PLATE=>hardware(x,y,[103,92,65],[166,121,78],s),
        T_GOLD_TILE=>hardware(x,y,[140,111,51],[222,183,91],s),
        T_SHELL_MOSAIC=>masonry(x,y,[220,183,177],[109,116,125],4,4,s),
        T_REED_PANEL=>slats(x,y,[139,152,93],s),
        T_MOSS_BRICK=>masonry(x,y,[95,126,78],[53,75,63],8,4,s),
        T_CORAL_MOSAIC=>masonry(x,y,[174,97,124],[83,92,126],4,4,s),
        T_SLATE_TILE=>masonry(x,y,[78,96,109],[38,54,67],8,4,s),
        T_SUPPLY_CRATE=>if y==7||y==8 {tint([78,53,36],if x==7||x==8{50}else{0})}else{slats(x,y,[125,89,54],s)},
        T_CAMP_MAT=>patterned(x,y,[134,87,57],s,1),
        T_HEARTH_TILE=>masonry(x,y,[171,107,83],[77,78,75],4,4,s),
        T_TILLED_EARTH=>patterned(x,y,[96,66,43],s,1),
        T_CROP_SHOOT=>foliage(x,y,s,[37,83,43],[74,132,64],[124,172,83]),
        T_CROP_YOUNG=>foliage(x,y,s,[58,98,42],[112,155,69],[167,187,86]),
        T_TRAIL_MARKER=>hardware(x,y,[57,96,96],[183,132,55],s),
        T_BEACON_STONE=>hardware(x,y,[58,91,92],[210,239,167],s),
        T_SILT_BRICK=>masonry(x,y,[115,108,97],[58,56,51],6,4,s),
        T_BASALT_TILE=>masonry(x,y,[70,73,86],[33,35,42],8,8,s),
        T_CROP_RIPE=>foliage(x,y,s,[139,102,44],[197,162,68],[236,208,119]),
        T_POLISHED_SHELL=>patterned(x,y,[206,204,185],s,0),
        T_RAW_GAME|T_ROAST|T_HIDE|T_BANDAGE|T_BERRY_PRESERVE|T_HOE|T_SEED_POUCH|T_GRAIN|T_FLATBREAD|T_REED_VEST|T_IRON_VEST|T_BOUGH|T_STONE_PICK|T_IRON_PICK|T_HATCHET|T_CUTLASS|T_IRON_INGOT|T_COPPER_INGOT|T_KELP_CAKE|T_DIVE_MASK|T_FISH|T_DRIED_FISH|T_RAFT|T_FISHING_ROD|T_PEARL|T_SEA_SALT|T_REEF_SPEAR|T_WATER_JAR|T_FISH_JAR|T_SOUNDING_COMPASS|T_DIVE_FINS=>icon(tile,x,y),
        _=>rgb([72,81,84]),
    }
}
/// Original stationary, seamless rippled water texture. Low contrast and no temporal phase.
pub fn water_pixel(x:i32,y:i32)->[u8;4]{
    let (u,v)=(x.rem_euclid(16),y.rem_euclid(16));
    let wave=(v+[0,0,0,1,1,1,2,2,2,2,1,1,1,0,0,0][u as usize])%16;
    let light=match wave {2 if u<6=>17,3 if u<7=>6,9 if u>8=>13,10 if u>7=>5,5|13=>-5,_=>0};
    tint([65,174,196],light)
}
