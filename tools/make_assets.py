#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (dark premium UI mock)."""
import os
from PIL import Image, ImageDraw, ImageFont

N = 1859; TITLE = 'Island Hopping Planner'; ACCENT = '#22d3ee'; ACCENT2 = '#60a5fa'; KIND = 'islands'
CHIPS = [(5, 'Ferry hops'), (435, 'Time on ferries (min)'), (12, 'Total nights'), (850.0, 'Total cost')]
HERE = os.path.dirname(os.path.abspath(__file__)); ASSETS = os.path.join(HERE, "..", "assets")

def font(size, bold=True):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else
              "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
              "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default(size=size)

def hexc(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))

def hero(d, x, y, w, h, t=1.0):
    ac, ac2 = hexc(ACCENT), hexc(ACCENT2)
    if KIND == "boxes":
        boxes = [(0,.55,.30,.42),(0.32,.55,.28,.42),(.62,.55,.30,.42),(.14,.22,.28,.34),(.46,.22,.26,.34),(.30,0,.24,.24)]
        for i,(bx,by,bw,bh) in enumerate(boxes):
            if i/ len(boxes) > t: continue
            X,Y,W,H = x+bx*w, y+by*h, bw*w, bh*h
            d.rounded_rectangle([X,Y,X+W,Y+H], 10, outline=ac if i%2==0 else ac2, width=4)
            d.line([X+W/2,Y,X+W/2,Y+H], fill=ac2, width=3)
    elif KIND == "carrier":
        d.rounded_rectangle([x,y+h*.15,x+w,y+h*.85], 44, outline=ac, width=5)
        for i in range(8):
            vx = x+w*.12+i*w*.075
            d.rounded_rectangle([vx,y+h*.32,vx+w*.035,y+h*.68], 8, fill=ac2)
        cx, cy = x+w*.82, y+h*.5
        d.ellipse([cx-34,cy-34,cx+34,cy+34], fill=ac)
        d.ellipse([cx-44,cy-52,cx-18,cy-26], fill=ac); d.ellipse([cx+18,cy-52,cx+44,cy-26], fill=ac)
        d.ellipse([cx-16,cy-8,cx-6,cy+2], fill=(20,16,28)); d.ellipse([cx+8,cy-8,cx+18,cy+2], fill=(20,16,28))
    elif KIND == "bike":
        pts = [(x,y+h*.8),(x+w*.2,y+h*.5),(x+w*.38,y+h*.68),(x+w*.55,y+h*.25),(x+w*.72,y+h*.58),(x+w*.88,y+h*.4),(x+w,y+h*.66)]
        d.line(pts[:max(2,int(len(pts)*t)+1)], fill=ac2, width=4)
        for cx in (x+w*.3, x+w*.74):
            d.ellipse([cx-h*.22,y+h*.55,cx+h*.22,y+h*.99], outline=ac, width=6)
        d.line([(x+w*.3,y+h*.77),(x+w*.5,y+h*.42),(x+w*.74,y+h*.77),(x+w*.56,y+h*.77),(x+w*.42,y+h*.48)],
               fill=(238,247,216), width=6, joint="curve")
        d.rounded_rectangle([x+w*.13,y+h*.4,x+w*.25,y+h*.58], 8, fill=ac2)
        d.rounded_rectangle([x+w*.76,y+h*.36,x+w*.87,y+h*.54], 8, fill=ac)
    elif KIND == "shell":
        pts = [(.06,.75),(.2,.45),(.36,.62),(.52,.3),(.68,.52),(.84,.24),(.96,.42)]
        d.line([(x+px*w,y+py*h) for px,py in pts], fill=ac2, width=4)
        for i,(px,py) in enumerate(pts):
            if i/len(pts) > t: continue
            cx, cy, r = x+px*w, y+py*h, h*.13
            d.pieslice([cx-r,cy-r,cx+r,cy+r], 180, 360, outline=ac, width=4)
            for dx in (-.7,-.35,0,.35,.7):
                d.line([cx,cy,cx+dx*r,cy-r*.92], fill=ac, width=3)
            d.ellipse([cx-5,cy-5,cx+5,cy+5], fill=ac2)
    else:
        isl = [(.08,.72),(.3,.42),(.52,.66),(.74,.3),(.93,.58)]
        for i in range(len(isl)-1):
            x1,y1 = x+isl[i][0]*w, y+isl[i][1]*h; x2,y2 = x+isl[i+1][0]*w, y+isl[i+1][1]*h
            if i/(len(isl)-1) <= t:
                d.arc([x1,min(y1,y2)-h*.28,x2,max(y1,y2)+h*.1], 180, 360, fill=ac, width=4)
        for px,py in isl:
            cx, cy = x+px*w, y+py*h
            d.ellipse([cx-w*.07,cy,cx+w*.07,cy+h*.1], outline=ac2, width=3)
            d.pieslice([cx-w*.055,cy-h*.16,cx+w*.055,cy+h*.06], 180, 360, fill=ac)

def frame(W, H, t=1.0):
    img = Image.new("RGB", (W,H), (11,14,20)); d = ImageDraw.Draw(img, "RGBA")
    ac, ac2 = hexc(ACCENT), hexc(ACCENT2)
    for i in range(60):
        d.ellipse([W*.72-i*6,-H*.35-i*3,W*1.25-i*2,H*.3-i*2], fill=ac+(2,))
    d.rounded_rectangle([36,30,250,66], 18, outline=ac, width=2)
    d.text((52,40), f"ARA {N}", font=font(20), fill=ac)
    for i,lbl in enumerate(("EN","PT","ES")):
        bx = W-250+i*72
        d.rounded_rectangle([bx,30,bx+60,66], 18, fill=ac if i==0 else (255,255,255,18))
        d.text((bx+16,40), lbl, font=font(19), fill=(17,19,26) if i==0 else (232,236,243))
    d.text((36,84), TITLE, font=font(40), fill=(242,244,248))
    d.rounded_rectangle([36,150,W*.58,H-110], 24, fill=(255,255,255,14), outline=(255,255,255,36), width=2)
    hero(d, 66, 185, W*.58-96, H-330, t)
    cw = (W*.34-24)/2
    for i,(val,lbl) in enumerate(CHIPS[:4]):
        cx = W*.62+(i%2)*(cw+18); cy = 150+(i//2)*150
        d.rounded_rectangle([cx,cy,cx+cw,cy+132], 20, fill=(255,255,255,14), outline=(255,255,255,32), width=2)
        d.text((cx+20,cy+18), str(val), font=font(38), fill=ac)
        d.text((cx+20,cy+72), lbl, font=font(17, False), fill=(185,194,209))
    by = H-78
    d.rounded_rectangle([36,by,W-36,by+16], 8, fill=(255,255,255,22))
    d.rounded_rectangle([36,by,36+(W-72)*t,by+16], 8, fill=ac)
    return img

def main():
    os.makedirs(ASSETS, exist_ok=True)
    frame(1200,750,1.0).save(os.path.join(ASSETS,"print.png"))
    frames = [frame(720,450,(i+1)/12) for i in range(12)]
    frames[0].save(os.path.join(ASSETS,"demo.gif"), save_all=True, append_images=frames[1:],
                   duration=160, loop=0)
    print("assets ok", N)

if __name__ == "__main__":
    main()
