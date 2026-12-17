#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACCENT="#facc15"; ACCENT2="#fde047"; HERO="bars"
TITLE="ARA 1267 · Team Dashboard"; SUB="Goal attainment by team"
CARDS=[('PEOPLE', '43'), ('OVERALL', '85.3%'), ('ON TRACK', '2 / 4')]
def font(s,b=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,s) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=0.0):
    W,H=1200,750; img=Image.new("RGB",(W,H),(8,10,18)); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H):
        d.line([(0,y),(W,y)],fill=(8+int(10*y/H),10+int(12*y/H),18+int(16*y/H)))
    d.ellipse([-180,-220,420,320],fill=hx(ACCENT)+(50,)); d.ellipse([820,420,1360,900],fill=hx(ACCENT2)+(42,))
    d.rounded_rectangle([48,36,600,92],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((72,50),TITLE,font=font(26,True),fill=(241,245,249))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72; d.rounded_rectangle([x,36,x+60,92],28,fill=hx(ACCENT) if i==0 else (255,255,255,20))
        d.text((x+16,52),lab,font=font(20,True),fill=(17,24,39) if i==0 else (226,232,240))
    d.text((52,118),SUB,font=font(30,True),fill=(248,250,252))
    d.rounded_rectangle([48,180,700,690],32,fill=(255,255,255,16),outline=(255,255,255,50),width=2)
    if HERO=="bars":
        rows=[("Alpha",95),("Bravo",70),("Charlie",100),("Delta",40)]
        for i,(lab,v) in enumerate(rows):
            y=225+i*112; d.text((90,y),lab,font=font(24,True),fill=(241,245,249))
            d.text((560,y-6),f"{v}%",font=font(34,True),fill=hx(ACCENT))
            d.rounded_rectangle([90,y+44,660,y+72],14,fill=(255,255,255,30))
            d.rounded_rectangle([90,y+44,90+570*v/100*(0.82+0.18*t),y+72],14,fill=hx(ACCENT))
    elif HERO=="timeline":
        rows=[("Weekly report","overdue 2d",(248,113,113)),("Reminder digest","due today",hx(ACCENT)),("Shift schedule","due in 2d",hx(ACCENT)),("Onboarding checklist","due in 4d",hx(ACCENT2))]
        d.line([(130,235),(130,635)],fill=(255,255,255,70),width=5)
        for i,(lab,when,col) in enumerate(rows):
            y=235+i*128; r=15+int(3*t) if i==0 else 13
            d.ellipse([130-r,y-r,130+r,y+r],fill=col,outline=(255,255,255),width=3)
            d.rounded_rectangle([175,y-42,660,y+42],20,fill=(255,255,255,16),outline=(255,255,255,40))
            d.text((200,y-30),lab,font=font(24,True),fill=(241,245,249))
            d.text((200,y+4),when,font=font(21,True),fill=col)
    elif HERO=="sliders":
        rows=[("People","12",0.30),("Cost / person","5,200",0.32),("Revenue / person","7,500",0.42),("Months","6",0.24)]
        for i,(lab,val,p) in enumerate(rows):
            y=235+i*112; d.text((90,y),lab,font=font(23,True),fill=(241,245,249))
            d.text((545,y-4),val,font=font(30,True),fill=hx(ACCENT))
            d.rounded_rectangle([90,y+46,660,y+60],7,fill=(255,255,255,35))
            x=90+570*min(p+0.12*t,1); d.rounded_rectangle([90,y+46,x,y+60],7,fill=hx(ACCENT))
            d.ellipse([x-17,y+36,x+17,y+70],fill=(255,255,255),outline=hx(ACCENT),width=5)
    else:
        rows=[("Applied",420,1.0),("Screened",210,0.72),("Interview",84,0.52),("Final",28,0.40),("Hired",11,0.30)]
        for i,(lab,v,p) in enumerate(rows):
            y=215+i*92; w=560*p*(0.94+0.06*t); x=374-w/2
            d.rounded_rectangle([x,y,x+w,y+66],16,fill=hx(ACCENT) if i%2==0 else hx(ACCENT2))
            d.text((x+22,y+18),lab,font=font(23,True),fill=(8,20,32))
            d.text((x+w-78,y+16),str(v),font=font(26,True),fill=(8,20,32))
    for i,(lab,val) in enumerate(CARDS):
        y=180+i*132; d.rounded_rectangle([732,y,1152,y+112],28,fill=(255,255,255,18),outline=(255,255,255,45))
        d.text((762,y+18),lab,font=font(19,True),fill=hx(ACCENT))
        d.text((762,y+48),val,font=font(36,True),fill=(255,255,255))
    d.text((732,600),"EN · PT · ES",font=font(24,True),fill=(203,213,225))
    return img
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(1.0).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(i/11) for i in range(12)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
print("assets ok")
