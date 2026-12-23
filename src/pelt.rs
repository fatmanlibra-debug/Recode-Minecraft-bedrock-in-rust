//! Shared, immutable pixel patterns. Tint in the material keeps each coat distinct.
use bevy::prelude::*;
pub fn coat(images:&mut Assets<Image>,style:u32)->Handle<Image>{
    let mut data=Vec::with_capacity(1024);
    for y in 0..16i32 {for x in 0..16i32 {
        let k=crate::blocks::hash2(x/2,y/2,style+18);
        let shade:u8=match style {
            0=>if y>12{248}else if (x+y/4)%5==0{142}else if (x+2*(y/2))%4==0&&y%2==0{236}else{198},
            1=>if (x+2*y.rem_euclid(3))%8<2{136}else if k>0.68{242}else{208},
            2=>if y>11{244}else if k<0.25{145}else if k>0.76{225}else{184},
            _=>if x%8==0||y%8==0{102}else if (x+y)%7==0{214}else{170}
        };
        data.extend_from_slice(&[shade,shade,shade.saturating_add(5),255]);
    }}
    images.add(crate::blocks::make_image(data,16,16,1,bevy::image::ImageSampler::nearest()))
}
