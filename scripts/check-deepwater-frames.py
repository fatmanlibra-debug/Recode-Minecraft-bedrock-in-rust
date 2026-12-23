"""Check captured real emulator frames for broad flash and hotbar regressions.
Not a photosensitivity certification; sample captures cannot prove every frame.
"""
import glob
import re
import sys
from PIL import Image, ImageChops, ImageStat

prefix, logfile = sys.argv[1:3]
files = sorted(glob.glob(prefix + '-*.png'))
assert len(files) >= 10, f'{prefix}: insufficient frames'
frames = [Image.open(p).convert('RGB') for p in files]
w, h = frames[0].size
assert all(f.size == (w,h) for f in frames), 'frame dimensions changed'
logs = open(logfile, encoding='utf-8', errors='replace').read()
rects = re.findall(r'CLEARWATER_HUD_RECT (\d+) (\d+) ([\d.]+) ([\d.]+) ([\d.]+) ([\d.]+)', logs)
matches = [r for r in rects if (int(r[0]),int(r[1])) == (w,h)]
assert matches, 'HUD rectangle telemetry missing for actual screen size'
_,_,x0,y0,x1,y1 = matches[-1]
x0,y0,x1,y1 = map(float,(x0,y0,x1,y1))
assert 0<=x0<x1<=w+1 and 0<=y0<y1<=h+1, 'hotbar bounds invalid'
slot = (x1-x0)/9.44
# Sample the interior of all nine icons separately, excluding borders, gaps and count text.
regions = []
for i in range(9):
    left = x0 + i*slot*1.055
    regions.append(tuple(map(round,(left+slot*.18,y0+slot*.18,left+slot*.82,y0+slot*.60))))
assert all(a<c and b<d for a,b,c,d in regions)
colors=[tuple(int(v)//24 for v in ImageStat.Stat(frames[0].crop(r)).mean) for r in regions]
# Empty slots now actually contain no phantom inventory icons. Test the
# expected content for each fixture instead of weakening the stability gate.
def occupied(image,region):
    crop=image.crop(region)
    bg=(42,60,65)
    ratio=sum(max(abs(a-b) for a,b in zip(pixel,bg))>24 for pixel in crop.getdata())/(crop.width*crop.height)
    return ratio>0.04
occupied_slots=[occupied(frames[0],r) for r in regions]
if prefix=='stationary':
    assert occupied_slots==[False]*9, f'fresh survival inventory is not empty: {occupied_slots}'
    assert all(c==(1,2,2) for c in colors),f'empty toolbar was not rendered with its own background: {colors}'
elif prefix=='reef-stationary':
    assert occupied_slots[:2]==[True,True] and not any(occupied_slots[2:]),f'reef kit should occupy exactly the first two slots: {occupied_slots}'
else:
    assert len(set(colors))>=5, f'creative hotbar icon colors lack diversity: {colors}'
print(f'TOOLBAR CONTENT PASS {prefix}: {sum(occupied_slots)}/9 visible items')
max_hud=0.0
max_world=0.0
for prev,cur in zip(frames,frames[1:]):
    for region in regions:
        diff=ImageChops.difference(prev.crop(region),cur.crop(region))
        changed=sum(max(p)>18 for p in diff.getdata())/(diff.width*diff.height)
        max_hud=max(max_hud,changed)
    # Large, abrupt changes over much of the scene indicate missing frames or a flash.
    # Small fish/player movement and gradual sky transition are permitted.
    a=prev.crop((0,0,w,int(h*.78))).resize((128,72)).convert('L')
    b=cur.crop((0,0,w,int(h*.78))).resize((128,72)).convert('L')
    d=ImageChops.difference(a,b)
    frac=sum(p>45 for p in d.getdata())/(d.width*d.height)
    max_world=max(max_world,frac)
assert max_hud<0.08, f'{prefix}: hotbar abrupt pixel-change fraction {max_hud:.3f}'
assert max_world<0.35, f'{prefix}: broad scene flash fraction {max_world:.3f}'
print(f'FRAME STABILITY PASS {prefix}: {len(files)} frames; max hotbar change={max_hud:.3f}; max broad scene change={max_world:.3f}')
