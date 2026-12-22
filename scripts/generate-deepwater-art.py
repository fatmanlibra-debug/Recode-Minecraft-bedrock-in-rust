#!/usr/bin/env python3
"""Produce original, deterministic 16px pixel-art material tiles and optional preview."""
import math, random, pathlib, argparse
from PIL import Image, ImageDraw
ROOT=pathlib.Path(__file__).resolve().parents[1]
# A compact palette with deliberately limited contrast. Each material uses its own hue.
materials={
0:('grass',(90,133,54)),1:('grass_side',(123,83,51)),2:('earth',(120,81,51)),3:('rock',(125,131,132)),4:('cobble',(112,119,120)),5:('sand',(207,185,128)),
6:('bark',(111,77,48)),7:('rings',(181,139,84)),8:('leaf',(74,116,48)),9:('plank',(181,138,84)),10:('brick',(170,87,66)),11:('cobble',(58,62,66)),12:('water',(39,123,173)),13:('sand',(227,235,235)),
14:('ore',(62,65,68)),15:('ore',(200,155,118)),16:('gravel',(132,122,111)),17:('rock',(153,165,176)),18:('strata',(204,179,125)),19:('strata',(76,91,105)),20:('ore',(192,119,72)),21:('grass',(76,113,57)),
22:('bark',(76,56,42)),23:('leaf',(48,92,68)),24:('birch',(214,205,178)),25:('leaf',(112,146,58)),26:('plank',(127,91,58)),27:('plank',(215,188,133)),28:('brick',(124,133,138)),29:('brick',(199,172,117)),30:('bark',(65,70,82)),31:('rock',(158,111,95)),32:('ore',(230,181,63)),33:('ore',(223,215,196)),34:('ore',(173,125,218)),35:('ice',(132,185,210)),36:('rock',(191,215,227)),37:('strata',(171,99,74)),38:('lamp',(238,179,79)),39:('berries',(73,117,53)),
40:('blade',(58,120,75)),41:('blade',(102,151,68)),42:('coral',(223,151,73)),43:('coral',(210,99,130)),44:('coral',(126,111,189)),45:('rings',(214,181,144)),47:('cobble',(89,149,137)),48:('brick',(87,154,145)),49:('ice',(95,192,197)),50:('lamp',(162,231,193)),51:('rock',(194,209,192)),52:('bark',(142,119,88)),53:('weave',(162,171,97)),54:('lamp',(135,188,199)),60:('sponge',(210,184,80)),61:('sponge',(125,151,79)),62:('tile',(220,199,176)),63:('weave',(164,130,75)),64:('metal',(98,121,135)),65:('ore',(205,197,173)),67:('vent',(72,96,100)),68:('vent',(57,64,85)),69:('crate',(136,104,65)),75:('brick',(68,114,128)),76:('ice',(222,213,190)),84:('crate',(156,109,62)),85:('kiln',(118,106,91)),86:('ice',(113,185,196)),87:('metal',(183,122,77)),88:('metal',(222,180,71)),89:('tile',(212,178,175)),90:('weave',(147,159,101)),91:('brick',(91,124,76)),93:('tile',(181,105,133)),94:('tile',(81,99,117)),99:('crate',(132,91,54)),100:('weave',(154,93,61)),103:('tile',(171,105,83)),104:('strata',(102,68,45)),105:('blade',(70,126,54)),106:('blade',(118,154,64)),107:('blade',(204,166,68)),113:('metal',(104,140,127)),114:('lamp',(207,236,160)),115:('brick',(119,111,98)),116:('tile',(74,78,90)),117:('metal',(151,111,76)),118:('ice',(150,208,220)),119:('tile',(204,137,71)),120:('lamp',(223,220,178))}
def shade(c,v):return tuple(max(0,min(255,round(i+v))) for i in c)
def tile(i,kind,base):
    r=random.Random(12881+i*9349)
    # Organic, toroidally wrapping clusters, independently seeded for each surface.
    centers=[(r.randrange(16),r.randrange(16),r.choice([-12,-7,0,0,5,10,14])) for _ in range(24)]
    cob=[(x+r.randrange(-1,2),y+r.randrange(-1,2),r.randrange(-12,13)) for y in (1,6,11,15) for x in (2,7,12)]
    flecks={(r.randrange(16),r.randrange(16)) for _ in range(24)}
    gems=[(3,3),(11,5),(6,10),(13,13),(1,13)]
    def d(x,y,a,b):return min(abs(x-a)%16,16-abs(x-a)%16)**2+min(abs(y-b)%16,16-abs(y-b)%16)**2
    def cl(x,y):return min(centers,key=lambda a:d(x,y,*a[:2]))[2]
    def rock(x,y,b=base):return shade(b,cl(x,y)+(4 if (x,y) in flecks else 0))
    def grass(x,y,b=base):
        v=cl(x,y); blade=(x+2*y+r.randrange(3))%7
        return shade(b,v+ (9 if blade==0 else -5 if blade==1 else 0))
    data=[]
    for y in range(16):
        for x in range(16):
            v=cl(x,y); f=(x,y) in flecks; c=rock(x,y)
            if kind=='grass':c=grass(x,y)
            elif kind=='grass_side':
                edge=(3,3,4,5,4,3,5,5,4,4,3,5,6,4,3,3)[x]
                c=grass(x,y,(84,127,51)) if y<edge else shade((111,74,46),v-12 if y==edge else v+(8 if f else 0))
            elif kind in ('earth','sand'):c=shade(base,round(v*.65)+(12 if f else 0))
            elif kind=='leaf':
                a,b,_=min(centers,key=lambda q:d(x,y,*q[:2]))
                c=shade(base,v+(12 if d(x,y,a,b)<=1 else -8 if d(x,y,a,b)>=5 else 0))
            elif kind in ('cobble','gravel'):
                a,b,t=min(cob,key=lambda q:d(x,y,*q[:2]));n=sorted(d(x,y,*q[:2]) for q in cob)
                c=shade(base,-29 if n[1]-n[0]<4 else t+13 if d((x-1)%16,(y-1)%16,a,b)>n[0]+3 else t-9 if d((x+1)%16,(y+1)%16,a,b)>n[0]+3 else t+v//3)
            elif kind in ('bark','birch'):
                bend=round(math.sin(y*math.tau/16+(x//4))*1.1); u=(x+bend)%5
                c=shade(base,v//2+(-26 if u==0 else 12 if u==1 else -7 if u==4 else 0))
                if kind=='birch' and any(abs(y-yy)==0 and abs(x-xx)<ww for xx,yy,ww in [(3,3,3),(12,6,2),(6,11,3),(14,14,2)]):c=(91,86,76)
            elif kind=='rings':
                dx=x-7.5;dy=y-7.5; radius=round(max(abs(dx),abs(dy))*.7+math.hypot(dx,dy)*.3)
                c=shade(base,-48 if radius>=7 else -17 if radius%3==0 else 11 if radius%3==1 else v//3)
            elif kind=='plank':
                row=y//4; joint=(row*5+3)%16
                c=shade(base,-35 if y%4==3 or x==joint else (11 if y%4==0 or x==(joint+1)%16 else -6 if y%4==2 else 0)+v//2+((row*7)%12-5))
            elif kind in ('brick','tile','kiln'):
                w=8 if kind!='tile' else 4; ht=4 if kind!='tile' else 8; xx=(x+(y//ht%2)*w//2)%16
                u,wv=xx%w,y%ht
                c=shade(base,-40 if u==w-1 or wv==ht-1 else v//2+(14 if u==0 or wv==0 else -8 if wv==ht-2 else 0))
                if kind=='kiln' and 4<=x<=11 and 5<=y<=11:c=shade((55,48,43),17 if y==10 else v//2)
            elif kind=='ore':
                c=rock(x,y,(116,123,126) if i not in (32,33,34,65) else (87,103,108))
                for j,(a,b) in enumerate(gems):
                    a=(a+i%3)%16; q=d(x,y,a,b)
                    if q<= (3 if j%2 else 5):c=shade(base,14 if y<b else -13 if y>b else 0)
            elif kind=='strata':c=shade(base,v//2+(-14 if (y+round(math.sin(x*math.tau/16)))%5==0 else 6))
            elif kind=='water':
                wave=math.sin(math.tau*(y/8+0.13*math.sin(x*math.tau/16)))+0.45*math.sin(math.tau*(x/8+y/16))
                c=shade(base,round(wave*3))
            elif kind=='ice':
                line=(x+2*y)%11
                c=shade(base,v//2+(16 if line==0 else -12 if line==1 else 0))
            elif kind=='berries':
                c=grass(x,y)
                if any(d(x,y,a,b)<=2 for a,b in gems):c=shade((177,59,75),10 if f else 0)
            elif kind=='blade':
                q=(x+round(math.sin(y*math.tau/16)*1.5))%5
                c=shade(base,v//2+(-25 if q==0 else 17 if q==1 else 0))
            elif kind in ('coral','sponge'):
                a,b,_=min(centers,key=lambda q:d(x,y,*q[:2])); dist=d(x,y,a,b)
                c=shade(base,-34 if dist==0 else -12 if dist<=1 else 14 if dist<=4 else v//2)
            elif kind=='weave':c=shade(base,(-17 if (x+y)%4==0 else 12 if (x-y)%4==0 else v//2))
            elif kind in ('lamp','metal','vent','crate'):
                edge=min(x,15-x,y,15-y)
                if kind=='lamp':c=shade(base,(-65 if edge==0 else -32 if edge==1 else 13 if edge==2 else v//2))
                elif kind=='vent':c=shade(base,-35 if 5<=x<=10 and 5<=y<=10 else (16 if edge==0 or edge==6 else v))
                elif kind=='crate':c=shade(base,-36 if edge==0 or y in (7,8) else 16 if edge==1 or (x in (3,12)) else v//2); c=(198,162,93) if x in (7,8) and y in (7,8) else c
                else:c=shade(base,-40 if edge==0 else 15 if edge==1 or (x,y) in ((3,3),(12,3),(3,12),(12,12)) else v//2)
            data.append(c)
    return data
def main():
    p=argparse.ArgumentParser();p.add_argument('--preview');args=p.parse_args()
    out=['//! Original Deepwater art, generated by scripts/generate-deepwater-art.py.', 'pub fn pixel(tile:usize,x:i32,y:i32)->Option<[u8;4]>{','    let (palette, rows):(&[[u8;3]],&[&str;16])=match tile {']
    sheet=Image.new('RGB',(10*80,math.ceil(len(materials)/10)*92),(27,35,43)); draw=ImageDraw.Draw(sheet)
    for n,(i,(k,b)) in enumerate(materials.items()):
        a=tile(i,k,b)
        # Quantize to 16 colors with no dithering, to avoid noisy speckles.
        img=Image.new('RGB',(16,16));img.putdata(a); q=img.quantize(colors=16,dither=Image.Dither.NONE)
        vals=list(q.getdata());pals=q.getpalette();num=max(vals)+1
        pal=[pals[j*3:j*3+3] for j in range(num)]
        out.append(f'        {i}=>(&{str(pal)},&['+','.join('"'+''.join(format(v,'x') for v in vals[y*16:(y+1)*16])+'"' for y in range(16))+']),')
        xx=(n%10)*80+8; yy=(n//10)*92+3;sheet.paste(q.convert('RGB').resize((64,64),Image.Resampling.NEAREST),(xx,yy));draw.text((xx,yy+65),f'{i} {k}',fill=(220,230,230))
    out+=['        _=>return None,','    };','    let code=rows[y.rem_euclid(16) as usize].as_bytes()[x.rem_euclid(16) as usize];','    let idx=if code<=b\'9\'{code-b\'0\'}else{code-b\'a\'+10};','    let [r,g,b]=palette[idx as usize]; Some([r,g,b,255])','}']
    (ROOT/'src/deepwater_tiles.rs').write_text('\n'.join(out)+'\n')
    if args.preview:sheet.save(args.preview)
if __name__=='__main__':main()
