"""Compare actual stationary day/night frames and a touch-driven item switch."""
import re
from PIL import Image, ImageChops, ImageStat
day = Image.open("surface-12.png").convert("RGB")
night = Image.open("night-12.png").convert("RGB")
selected = Image.open("surface-held-selected.png").convert("RGB")
w,h=day.size
assert night.size == selected.size == day.size
text=open("surface-logcat.txt",encoding="utf-8",errors="replace").read()
rects=re.findall(r"MEADOW_VIEW_RECT (\d+) (\d+) ([\d.]+) ([\d.]+) ([\d.]+) ([\d.]+)",text)
_,_,x0,y0,x1,y1=[r for r in rects if (int(r[0]),int(r[1]))==(w,h)][-1]
bounds=tuple(round(float(v)) for v in (x0,y0,x1,y1))
assert bounds[0]<bounds[2] and bounds[1]<bounds[3]
diff=ImageChops.difference(day.crop(bounds),selected.crop(bounds))
changed=sum(max(p)>25 for p in diff.getdata())/(diff.width*diff.height)
assert changed>0.035, f'held-item region did not change sufficiently: {changed:.3f}'
# Sample the near water region, away from hotbar, buttons and text.
scene=(int(.34*w),int(.42*h),int(.66*w),int(.68*h))
light=lambda img: ImageStat.Stat(img.crop(scene).convert('L')).mean[0]
d,n=light(day),light(night)
assert d>30 and n<d*0.90, f'night should darken same world region: day={d:.1f} night={n:.1f}'
print(f'MEADOW VIEWS PASS: held item changed {changed:.3f} of its region; day luminance={d:.1f}, night={n:.1f}')
