#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL). Deterministic, offline."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ACC="#7dd3fc"; ACC2="#38bdf8"; NAME="Aviation Basics Notebook"; N="1867"; HERO="winglet"
ITEMS=[('Airbus A350-900', 15000), ('Airbus A380', 14800), ('Boeing 747-8', 14310), ('Boeing 787-9', 14140), ('Boeing 777-300ER', 13650), ('Boeing 737 MAX 8', 6570), ('Airbus A320neo', 6300), ('Embraer E195-E2', 4815), ('ATR 72-600', 1528), ('Cessna 172', 1289)]
def font(s,b=False):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",):
        if os.path.exists(p): return ImageFont.truetype(p,s)
    return ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=1.0):
    im=Image.new("RGB",(1200,750),(7,13,24)); d=ImageDraw.Draw(im,"RGBA")
    for i in range(26): d.ellipse([900-i*18,-160+i*6,1400-i*10,340-i*4],fill=hx(ACC)+(7,))
    d.rounded_rectangle([48,40,150,84],22,fill=hx(ACC)); d.text((66,50),"ARA "+N,font=font(24,1),fill=(8,17,31))
    d.text((48,104),NAME,font=font(42,1),fill=(240,246,255))
    d.text((48,158),"Local-first explorer · EN / PT / ES",font=font(24),fill=(174,189,210))
    # hero motif
    if HERO=="cables":
        d.line([80,360,1120,360],fill=hx(ACC),width=7)
        for x in (300,900): d.line([x,360,x,215],fill=hx(ACC2),width=12)
        pts=[(80+i*20,300-70*math.sin(math.pi*i/52)) for i in range(53)]; d.line(pts,fill=hx(ACC),width=4)
        for x in range(120,1120,60): d.line([x,300-70*math.sin(math.pi*(x-80)/1040),x,360],fill=hx(ACC),width=2)
    elif HERO=="cranes":
        for j,x in enumerate((150,470,790)):
            d.line([x,380,x,225+j*16],fill=hx(ACC),width=10); d.line([x,225+j*16,x+240,225+j*16],fill=hx(ACC),width=8)
            d.line([x+190,225+j*16,x+190,300],fill=hx(ACC2),width=3); d.rectangle([x+158,300,x+222,332],fill=hx(ACC2))
        d.line([60,392,1140,392],fill=hx(ACC2),width=5)
    elif HERO=="runway":
        d.polygon([(500,410),(575,205),(635,205),(740,410)],fill=(24,36,58),outline=hx(ACC),width=4)
        for i in range(7): y=225+i*26; w=7+i*2; d.rectangle([602-w//2,y,602+w//2,y+15],fill=hx(ACC2))
        d.line([110,270,500,300],fill=hx(ACC),width=12); d.line([720,350,1090,320],fill=hx(ACC),width=12)
        d.ellipse([130,330,205,405],outline=hx(ACC2),width=5)
    elif HERO=="winglet":
        for i in range(60): d.line([60,410-i*3,1140,250-i*2],fill=hx(ACC)+(3,))
        d.polygon([(90,405),(760,255),(1080,205),(1115,200),(850,330),(330,420)],fill=(13,25,45),outline=hx(ACC2),width=5)
        d.arc([1000,185,1130,330],300,80,fill=hx(ACC2),width=10)
    else:
        d.arc([330,180,870,560],180,360,fill=hx(ACC),width=12)
        d.line([330,370,330,430],fill=hx(ACC),width=12); d.line([870,370,870,430],fill=hx(ACC),width=12)
        d.ellipse([525,245,675,395],fill=(17,24,39),outline=hx(ACC2),width=7)
        ang=-math.pi/2+t*2*math.pi; d.line([600,320,600+55*math.cos(ang),320+55*math.sin(ang)],fill=hx(ACC2),width=7)
        d.line([600,320,650,345],fill=hx(ACC2),width=6)
    mx=max(v for _,v in ITEMS)
    for i,(name,v) in enumerate(ITEMS[:4]):
        x=48+i*282; d.rounded_rectangle([x,470,x+258,650],22,fill=(255,255,255,18),outline=(255,255,255,45))
        d.text((x+20,492),name[:24],font=font(19,1),fill=(232,238,247))
        d.text((x+20,528),f"{v*t:g}",font=font(44,1),fill=hx(ACC2))
        d.rounded_rectangle([x+20,600,x+238,616],8,fill=(255,255,255,35))
        d.rounded_rectangle([x+20,600,x+20+max(18,min(218,218*(v/mx)*t)),616],8,fill=hx(ACC))
    d.text((48,690),"127.0.0.1 · zero dependencies · no telemetry",font=font(20),fill=(132,150,176))
    return im
def main():
    root=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","assets"); os.makedirs(root,exist_ok=True)
    frame(1.0).save(os.path.join(root,"print.png"))
    frames=[frame(0.15+0.85*i/11) for i in range(12)]
    frames[0].save(os.path.join(root,"demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
if __name__=="__main__": main()
