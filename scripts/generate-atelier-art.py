#!/usr/bin/env python3
"""Create original deterministic indexed pixel art and a launcher illustration.
The Rust source is the game asset, not a runtime generator or external dependency."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
import random, math, argparse
ROOT=Path(__file__).resolve().parents[1]
N=16
tiles={}
def palette(*s): return [tuple(bytes.fromhex(v)) for v in s]
def new(name,p,center=2):
    g=[[center]*16 for _ in range(16)];tiles[name]=(p,g);return g
def dot(g,x,y,c): g[y%16][x%16]=c
def cluster(g,x,y,shape,c):
    for dy,row in enumerate(shape):
        for dx,ch in enumerate(row):
            if ch!='.':dot(g,x+dx,y+dy,c if ch=='x' else int(ch))
def grain(g,r,lo=1,hi=3,num=25):
    for _ in range(num):dot(g,r.randrange(16),r.randrange(16),r.choice([lo,hi]))
def substrate(name,p,seed,kind):
    g=new(name,p);r=random.Random(seed)
    if kind=='turf':
        # Staggered clusters of tapered blades, each with shadow and sunlit tips.
        for y in range(0,16,4):
            for x in range(0,16,4):
                u=x+r.randrange(4);v=y+r.randrange(3)
                cluster(g,u,v,[".4.","34.","232"],3)
                if r.random()<.75:cluster(g,u+2,v+2,["1.", "11"],1)
        grain(g,r,2,3,12)
    elif kind=='earth':
        for _ in range(22):
            x=r.randrange(16);y=r.randrange(16)
            cluster(g,x,y,r.choice([["11","1."],[".3","33"],["4","3"],["1"]]),3)
        for _ in range(8):dot(g,r.randrange(16),r.randrange(16),r.choice([0,4]))
    elif kind=='rock':
        # Periodic broad mineral grains with smooth irregular outlines.
        pts=[(r.randrange(16),r.randrange(16),r.choice([1,2,2,2,3])) for _ in range(19)]
        for y in range(16):
            for x in range(16):
                ds=sorted((min(abs(x-u),16-abs(x-u))**2+min(abs(y-v),16-abs(y-v))**2,i,c) for i,(u,v,c) in enumerate(pts))
                d,i,c=ds[0];d2,j,c2=ds[1]
                g[y][x]=c if d2-d>1 else min(3,(c+c2+1)//2)
        for _ in range(10):
            x,y=r.randrange(16),r.randrange(16)
            cluster(g,x,y,r.choice([[".4","33"],["1.","11"],[".3","3."]]),3)
    elif kind=='sand':
        for y in range(16):
            for x in range(16):g[y][x]=3 if math.sin((x*.45+y*.62)+.6*math.sin(y*.39))>.76 else 2
        grain(g,r,1,4,41)
    elif kind=='leaves':
        for y in range(0,16,4):
            for x in range(0,16,4):
                u=x+r.randrange(3);v=y+r.randrange(3)
                cluster(g,u,v,[".34.","3442","2331",".11."],3)
        for _ in range(8):
            x,y=r.randrange(16),r.randrange(16);cluster(g,x,y,["00","0."],0)
    elif kind=='bark':
        for x in range(0,16,3):
            base=x+r.randrange(2)
            length=r.randrange(3,7)
            for y in range(16):
                off=(y//length+r.randrange(3)//2)%3-1
                dot(g,base+off,y,1);dot(g,base+off+1,y,3)
                if (y+base)%7==0:dot(g,base+off,y,0)
        grain(g,r,2,4,13)
    elif kind=='planks':
        for y in range(16):
            row=y//4;j=(row*7+2)%16
            for x in range(16):
                g[y][x]=0 if y%4==3 or x==j else 4 if y%4==0 or x==(j+1)%16 else 1 if y%4==2 else 2
            if y%4==1:
                for _ in range(3):
                    a=r.randrange(16)
                    for t in range(r.randrange(2,6)): 
                        if (a+t)%16!=j:dot(g,a+t,y,3)
    elif kind=='cobble':
        # Flagstones are rounded, staggered polygons, not a uniform brick grid.
        points=[(2,2),(8,1),(13,3),(5,7),(11,7),(1,11),(8,13),(14,12)]
        points=[((u+r.randint(-1,1))%16,(v+r.randint(-1,1))%16,r.choice([2,2,3])) for u,v in points]
        for y in range(16):
            for x in range(16):
                near=sorted((min(abs(x-u),16-abs(x-u))**2+min(abs(y-v),16-abs(y-v))**2,i,c) for i,(u,v,c) in enumerate(points))
                d,i,c=near[0];d2,j,c2=near[1]
                if d2-d<=2:g[y][x]=0
                elif d2-d<=6:
                    u,v,_=points[i];dy=(y-v+8)%16-8;dx=(x-u+8)%16-8
                    g[y][x]=4 if dy+dx<0 else 1
                else:g[y][x]=c
        grain(g,r,2,3,8)
    elif kind=='brick':
        for y in range(16):
            row=y//4;off=(row%2)*4
            for x in range(16):
                q=(x+off)%8;v=y%4
                g[y][x]=0 if v==3 or q==7 else 4 if v==0 else 1 if q==6 or v==2 and q>4 else 2+(row+((x+off)//8)%2)%2
    elif kind=='coral':
        # Asymmetrical porous coral lobes with occasional shadowed holes.
        for y in range(0,16,4):
            for x in range(0,16,4):
                u=x+r.randrange(3);v=y+r.randrange(3)
                cluster(g,u,v,r.choice([[".44.","4331","4310",".10."],[".4.","4431","3310",".1.."],[".3.","344.","3101",".1.."]]),3)
        for _ in range(9):dot(g,r.randrange(16),r.randrange(16),r.choice([1,3,4]))
    elif kind=='reeds':
        for x in range(0,16,4):
            a=x+r.randrange(2)
            for y in range(16):
                u=a+int(round(math.sin((y+x)*.39)))
                dot(g,u-1,y,1);dot(g,u,y,3)
                if (y+x)%5==0:dot(g,u+1,y,4)
    return g
def p(*s):return palette(*s)
turf=p('415a35','55743b','71984a','83aa54','a0bc64')
earth=p('533d2f','735039','936c49','af8155','c9a377')
rock=p('596266','707b7e','8b9493','a4aca5','b9c1b7')
sand=p('b5a27e','cbb78d','dfcaa1','e9d8b6','f1e4c4')
oak=p('46362b','654c35','846641','9b7a4c','b68c55')
leaf=p('324a36','466843','648b4d','7ea356','a1b96a')
substrate('GRASS_TOP',turf,21,'turf')
eg=substrate('DIRT',earth,12,'earth')
g=new('GRASS_SIDE',earth+turf)
edge=[4,4,5,6,4,3,4,5,5,4,6,5,4,3,4,4]
tg=tiles['GRASS_TOP'][1]
for y in range(16):
    for x in range(16):
        g[y][x]=tg[y][x]+5 if y<edge[x] else 1 if y==edge[x] else eg[y][x]
substrate('STONE',rock,61,'rock')
substrate('COBBLE',p('394346','566062','748082','8a9390','a8b0a8'),42,'cobble')
substrate('SAND',sand,88,'sand')
substrate('LOG_SIDE',oak,50,'bark')
lg=new('LOG_TOP',p('594331','8c6846','bd9564','d2b27d','e0c48f'))
for y in range(16):
    for x in range(16):
        rad=max(abs(x-7.3),abs(y-7.7))+.13*min(abs(x-7.3),abs(y-7.7))
        lg[y][x]=0 if rad>7.25 else 1 if int(rad*1.2)%3==0 else 3 if int(rad*1.2)%3==1 else 2
        if rad<1.3:lg[y][x]=4
substrate('LEAVES',leaf,47,'leaves')
substrate('PLANKS',p('725332','9c7044','c59a65','b78b58','d8b781'),57,'planks')
substrate('BRICKS',p('5d514a','925a4a','b46e58','c78065','d49878'),68,'brick')
substrate('BEDROCK',p('29353b','414e53','526267','69767a','87948f'),72,'rock')
substrate('GRAVEL',p('5b514b','80746b','a09282','b7a998','c9baa5'),49,'cobble')
substrate('CLAY',p('6b7b83','87999e','a2b0af','b7c6c3','d1dcd2'),53,'rock')
substrate('SANDSTONE',p('9e8862','b9a079','d2b98a','e2ca99','eee0b2'),44,'rock')
substrate('SLATE',p('293c49','415769','536d80','688898','899eab'),51,'rock')
substrate('MOSS',p('2e4a35','46623a','607e48','77974f','96ad65'),65,'leaves')
substrate('PINE_LOG',p('342b26','4e3a31','674b36','805f43','967552'),17,'bark')
substrate('PINE_LEAVES',p('233f3d','31554b','49725d','618e6e','80a17e'),31,'leaves')
substrate('BIRCH_LOG',p('4d5150','8f9585','cdd0ba','dfe1cb','f1efd9'),48,'bark')
substrate('BIRCH_LEAVES',p('3c5632','54743b','76984b','92af56','bccb74'),67,'leaves')
substrate('PINE_PLANKS',p('4d3528','725035','946d47','88613e','b08b62'),66,'planks')
substrate('BIRCH_PLANKS',p('8c7653','b7a076','d7c19a','cbb38a','e8d7b2'),55,'planks')
substrate('REEF_STONE',p('305d5c','487c77','619991','78b2a5','9cc8b4'),33,'rock')
substrate('REEF_BRICK',p('285356','497c7b','679d9a','7db5ab','a2ccb9'),34,'brick')
substrate('AMBER_CORAL',p('6d433b','aa6747','d19560','e9b575','f9d397'),17,'coral')
substrate('ROSE_CORAL',p('703f54','a55c75','cc8091','e4a2ac','f5c7c3'),19,'coral')
substrate('INDIGO_CORAL',p('4b426e','6e6094','9b86bf','b4a2d1','d2c6e8'),20,'coral')
substrate('KELP',p('244638','3c6950','588e61','78ac73','a6c58d'),91,'reeds')
substrate('SEAGRASS',p('355c42','508458','719e69','91b97c','bccd92'),92,'reeds')
substrate('DRIFTWOOD',p('4d483b','70644e','9a8969','b0a083','c7bca0'),46,'bark')
substrate('SNOW',p('a2bcc4','bcced2','d7e2df','e8ede8','fafaf4'),42,'rock')
# Ores share the host rock pattern so deposits feel embedded, not pasted on.
for name,colors,seed in [('COAL',p('252c32','3e4447','4f5859'),25),('IRON',p('8b6a51','bc936f','e0b895'),27),('COPPER',p('835442','b67b58','db9b6b'),28),('GOLD',p('987131','d4aa4b','f4d881'),29)]:
    g=new(name,rock+colors)
    for y in range(16):g[y]=tiles['STONE'][1][y][:]
    r=random.Random(seed)
    for x,y in [(2,3),(11,5),(7,12),(14,14)]:
        u=x+r.randrange(-1,2);v=y+r.randrange(-1,2)
        cluster(g,u,v,[".7.","766","65."],6)
# Water is static and deliberately subtle. No animation, bright grid or flashing.
g=new('WATER',p('397a96','4387a0','4d92a9','549bb0','60a5b7'))
for y in range(16):
    for x in range(16):
        a=math.sin(2*math.pi*(y/8+.09*math.sin(x*math.pi/8)))
        b=math.sin(2*math.pi*(x/16+y/16))
        g[y][x]=3 if a>.75 and b>.05 else 1 if a<-.70 else 2
        if a>.92 and b>.85:g[y][x]=4
def texture(name):
    pal,g=tiles[name]
    im=Image.new('RGB',(16,16));im.putdata([pal[c] for row in g for c in row]); return im
def render_code():
    s=['//! Atelier original indexed material tiles. Generated by scripts/generate-atelier-art.py.','use crate::blocks::*;','pub fn pixel(tile:usize,x:i32,y:i32)->Option<[u8;4]>{','    let (palette,rows):(&[[u8;3]],&[&str;16])=match tile {']
    for name,(pal,g) in tiles.items():
        s.append('        T_'+name+' => (&['+','.join(str(list(c)).replace(' ','') for c in pal)+'],&[')
        s += ['            "'+''.join(format(c,'x') for c in row)+'",' for row in g]
        s.append('        ]),')
    s += ['        _=>return None,','    };','    let n=rows[y.rem_euclid(16) as usize].as_bytes()[x.rem_euclid(16) as usize];','    let i=if n<=b\'9\'{n-b\'0\'}else{n-b\'a\'+10};','    let [r,g,b]=palette[i as usize];Some([r,g,b,255])','}']
    (ROOT/'src/atelier_tiles.rs').write_text('\n'.join(s)+'\n')
def review(out):
    cols=6;w=cols*122;h=math.ceil(len(tiles)/cols)*122+35
    im=Image.new('RGB',(w,h),'#19232e');d=ImageDraw.Draw(im)
    d.text((12,9),'ATELIER / original material studies',fill='#e6f2ea')
    for i,name in enumerate(tiles):
        x=i%cols*122+13;y=i//cols*122+34
        im.paste(texture(name).resize((96,96),Image.Resampling.NEAREST),(x,y))
        d.text((x,y+99),name.replace('_',' ').title()[:20],fill='#d8e3e4')
    im.save(out)
def cover(out):
    # Brand illustration: undulating block coastline, using the exact generated palette.
    # Not a gameplay screenshot; no logos or borrowed game assets.
    W,H=384,180;im=Image.new('RGB',(W,H));d=ImageDraw.Draw(im)
    for y in range(H):
        k=y/H;d.line((0,y,W,y),fill=tuple(round(a*(1-k)+b*k) for a,b in zip((99,159,181),(228,216,167))))
    d.ellipse((264,14,298,48),fill='#f2dfa1')
    d.polygon([(0,88),(48,51),(83,64),(120,31),(151,61),(174,57),(219,86),(260,53),(300,67),(352,42),(384,66),(384,120),(0,120)],fill='#789b97')
    d.polygon([(0,104),(42,80),(80,93),(114,67),(158,90),(199,63),(231,87),(264,70),(309,89),(340,64),(384,88),(384,145),(0,145)],fill='#527d78')
    d.rectangle((0,101,W,H),fill='#448da7')
    r=random.Random(16)
    for i in range(107):
        y=r.randrange(104,H);x=r.randrange(W);d.line((x,y,min(W-1,x+r.randrange(3,17)),y),fill=r.choice(['#4f9bb0','#5da7b6','#3b849d']))
    # Isometric raised islands: tiles of turf and rough earth, viewed at a distance.
    def iso(cx,cy,z):return (cx,cy-z)
    def block(x,y,sz,top,side,z=9):
        hw=sz;hh=sz//2
        d.polygon([(x-hw,y),(x,y+hh),(x,y+hh+z),(x-hw,y+z)],fill=side[0])
        d.polygon([(x+hw,y),(x,y+hh),(x,y+hh+z),(x+hw,y+z)],fill=side[1])
        d.polygon([(x,y-hh),(x+hw,y),(x,y+hh),(x-hw,y)],fill=top)
        if sz>=12:
            d.line((x-hw+3,y,x-2,y+hh-2),fill=side[0])
    # terrain shown from high oblique angle, gently receding away from foreground.
    for row in range(10):
        for col in range(16):
            px=14+(col-row)*14+66;py=72+(col+row)*7
            edge=col+row
            if not (-20<px<W+20 and py<192):continue
            if col>7+round(2*math.sin(row*.43)) or (row>=8 and col>5):continue
            coast=col>=7+round(2*math.sin(row*.43))-1 or row==9
            top=r.choice(['#d8c49a','#e6d3a8']) if coast else r.choice(['#71984a','#83aa54','#80a452','#779b4e'])
            sides=('#997449','#b38e5e') if not coast else ('#ae9670','#c8af82')
            block(px,py,14,top,sides,12)
    # Tall cypress-like trees in distinct silhouette, not a copied game asset.
    for x,y,scale in [(55,86,1),(104,102,1),(144,114,1),(47,125,1),(192,128,1),(102,68,.8)]:
        d.rectangle((x-3,y-25,x+3,y+1),fill='#705239')
        for offset,sz,col in [(17,13,'#365a47'),(25,11,'#49765a'),(33,7,'#639163')]:
            d.polygon([(x,y-offset-15),(x+sz,y-offset+8),(x,y-offset+13),(x-sz,y-offset+8)],fill=col)
    # shore reeds, stones and calm water glints
    for x,y in [(231,137),(244,143),(257,150),(262,155),(275,161)]:
        d.line((x,y,x-2,y-7),fill='#789b65',width=2);d.line((x+2,y,x+5,y-5),fill='#a5b789')
    # Native image scales without interpolation-like texture blur.
    im=im.resize((768,360),Image.Resampling.NEAREST);im.save(out,optimize=True)
if __name__=='__main__':
    render_code();review('/tmp/atelier-materials.png')
    cover(ROOT/'android/app/src/main/res/drawable-nodpi/atelier_cover.png')
    print(f'{len(tiles)} original indexed tiles generated')
