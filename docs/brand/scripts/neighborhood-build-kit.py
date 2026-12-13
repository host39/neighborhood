"""Builds the Neighborhood brand kit: logo SVGs and PNGs, app icons, favicon.ico, social images, colour tokens.
python3 neighborhood-build-kit.py OUT_DIR Outfit.ttf Inter.otf   (needs fonttools, cairosvg, Pillow)"""
import os, sys, json, io, re
import cairosvg
from PIL import Image
from fontTools.ttLib import TTFont
from fontTools.varLib import instancer
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.boundsPen import BoundsPen
OUT, OUTFIT, INTER = sys.argv[1:4]
CLOUD='#F8FAFC'; SLATE='#334155'; LEAF='#16A34A'; WHITE='#FFFFFF'
NIGHT='#0F172A'; TEXT='#1E293B'; MUTED='#64748B'; LINE='#E2E8F0'; GREEN_T='#15803D'; GREEN_D='#4ADE80'
def P(*a):
    p=os.path.join(OUT,*a); os.makedirs(os.path.dirname(p),exist_ok=True); return p
def r(v): return f"{v:.2f}".rstrip('0').rstrip('.')
def svg(body,w=512,h=512,title='Neighborhood'):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {r(w)} {r(h)}" width="{r(w)}" height="{r(h)}" role="img" aria-label="{title}">'
            f'<title>{title}</title>{body}</svg>\n')
def save(text,*path): open(P(*path),'w').write(text); return text
def png(text,path,w,h=None):
    cairosvg.svg2png(bytestring=text.encode(),write_to=path,output_width=round(w),output_height=round(h or w))
def rr(x,y,w,h,rx,fill): return f'<rect x="{r(x)}" y="{r(y)}" width="{r(w)}" height="{r(h)}" rx="{r(rx)}" fill="{fill}"/>'

# ---- the mark: three houses side by side. The middle one, the resident's home, is in Leaf.
def house(cx,base,w,hb,rh):
    x0,x1=cx-w/2,cx+w/2
    return f'M{r(x0)} {r(base)}V{r(base-hb)}L{r(cx)} {r(base-hb-rh)}L{r(x1)} {r(base-hb)}V{r(base)}Z'
BASE=361
MID=(256,BASE,148,118,92); LEFT=(132,BASE,112,92,70); RIGHT=(380,BASE,112,92,70)
def door(cx,base,w=40,h=64): return (cx-w/2,base-h,w,h)
def window(cx,base,hb,s=28): return (cx-s/2,base-hb/2-s/2-4,s,s)
def solid(d,fill,stroke=None,sw=0):
    st=f' stroke="{stroke}" stroke-width="{sw}"' if stroke else f' stroke="{fill}" stroke-width="12"'
    return f'<path d="{d}" fill="{fill}"{st} stroke-linejoin="round"/>'
def houses(s=1.0, gap=CLOUD, sides=SLATE, mid=LEAF, hole=CLOUD, small=False):
    g=f'<g transform="translate(256 256) scale({r(s)}) translate(-256 -256)">' if s!=1 else '<g>'
    if small:  # favicon drawing: one big house with a door, reads at 16 px
        out=g+solid(house(256,430,300,196,150),mid)+rr(*door(256,430,80,120),10,hole)
        return out+'</g>'
    out=g
    for (cx,b,w,hb,rh) in (LEFT,RIGHT):
        out+=solid(house(cx,b,w,hb,rh),sides)+rr(*window(cx,b,hb),6,hole)
    out+=f'<path d="{house(*MID)}" fill="none" stroke="{gap}" stroke-width="36" stroke-linejoin="round"/>'
    out+=solid(house(*MID),mid)+rr(*door(256,BASE),8,hole)
    return out+'</g>'
def rect_path(x,y,w,h): return f'M{r(x)} {r(y)}h{r(w)}v{r(h)}h{r(-w)}Z'
def side_cut(cx,base,w,hb,rh,cut):
    """A side house trimmed by a vertical cut at x=cut, leaving the gap next to the middle house."""
    x0,x1=cx-w/2,cx+w/2; top=base-hb; ap=top-rh
    def roof_y(x): return ap+rh*abs(x-cx)/(w/2)
    if cut>cx:  # left house, cut on its right side
        return f'M{r(x0)} {r(base)}V{r(top)}L{r(cx)} {r(ap)}L{r(cut)} {r(roof_y(cut))}V{r(base)}Z'
    return f'M{r(cut)} {r(base)}V{r(roof_y(cut))}L{r(cx)} {r(ap)}L{r(x1)} {r(top)}V{r(base)}Z'
def mono(color,s=1.0):
    """One colour on transparent: the gaps, door and windows are cut out (even-odd fill)."""
    g=f'<g transform="translate(256 256) scale({r(s)}) translate(-256 -256)">'
    mx0=MID[0]-MID[2]/2; mx1=MID[0]+MID[2]/2; GAP=30  # 18 px gap plus the 6 px stroke on each shape
    out=g
    for h,cut in ((LEFT,mx0-GAP),(RIGHT,mx1+GAP)):
        wx,wy,ww,wh=window(h[0],h[1],h[3],40)
        out+=f'<path fill-rule="evenodd" d="{side_cut(*h,cut)}{rect_path(wx,wy,ww,wh)}" fill="{color}" stroke="{color}" stroke-width="12" stroke-linejoin="round"/>'
    dx,dy,dw,dh=door(256,BASE,52,70)
    cx,b,w,hb,rh=MID; notch=f'M{r(cx-w/2)} {r(b)}V{r(b-hb)}L{r(cx)} {r(b-hb-rh)}L{r(cx+w/2)} {r(b-hb)}V{r(b)}H{r(dx+dw)}V{r(dy)}H{r(dx)}V{r(b)}Z'
    out+=f'<path d="{notch}" fill="{color}" stroke="{color}" stroke-width="12" stroke-linejoin="round"/>'
    return out+'</g>'
def tile(fill=CLOUD,stroke=SLATE): return f'<rect x="4" y="4" width="504" height="504" rx="112" fill="{fill}" stroke="{stroke}" stroke-opacity=".18" stroke-width="8"/>'
def bleed(fill=CLOUD): return f'<rect width="512" height="512" fill="{fill}"/>'

icon      = tile()+houses()
icon_dark = tile(SLATE,WHITE)+houses(gap=SLATE,sides='#94A3B8',mid=GREEN_D,hole=SLATE)
fav       = tile()+houses(small=True)
L=('logo','svg'); LP=('logo','png')
save(svg(icon),*L,'neighborhood-icon.svg')
save(svg(icon_dark),*L,'neighborhood-icon-dark.svg')
save(svg(mono(SLATE,1.15)),*L,'neighborhood-monochrome.svg')
save(svg(mono(WHITE,1.15)),*L,'neighborhood-monochrome-white.svg')

# ---- wordmark and lockups: "neighborhood" in Outfit SemiBold, outlined
outfit=instancer.instantiateVariableFont(TTFont(OUTFIT),{"wght":600})
inter=TTFont(INTER)
def text_path(font,s,size,tracking=0):
    gs=font.getGlyphSet(); cmap=font.getBestCmap(); upm=font['head'].unitsPerEm; sc=size/upm
    pen=SVGPathPen(gs); bp=BoundsPen(gs); cx=0
    for ch in s:
        g=cmap[ord(ch)]
        gs[g].draw(TransformPen(pen,(sc,0,0,-sc,cx*sc,0))); gs[g].draw(TransformPen(bp,(sc,0,0,-sc,cx*sc,0)))
        cx+=gs[g].width+tracking
    return pen.getCommands(), bp.bounds
d,(x0,y0,x1,y1)=text_path(outfit,'neighborhood',112,tracking=-8)
WW=x1-x0; asc=-y0; desc=y1
def wordmark(color):
    pad=4
    return svg(f'<path transform="translate({r(pad-x0)} {r(asc+pad)})" d="{d}" fill="{color}"/>',WW+2*pad,asc+desc+2*pad)
def lockup(ic_body,color):
    ic=144; gap=40; sc=ic/512; ty=ic/2+asc/2
    b=f'<g transform="scale({r(sc)})">{ic_body}</g><path transform="translate({r(ic+gap-x0)} {r(ty)})" d="{d}" fill="{color}"/>'
    return svg(b,ic+gap+WW+4,ic)
save(wordmark(SLATE),*L,'neighborhood-wordmark.svg')
save(wordmark(CLOUD),*L,'neighborhood-wordmark-light.svg')
save(lockup(icon,SLATE),*L,'neighborhood-lockup.svg')
save(lockup(icon,CLOUD),*L,'neighborhood-lockup-light.svg')

for f in sorted(os.listdir(os.path.join(OUT,*L))):
    t=open(os.path.join(OUT,*L,f)).read()
    w,h=[float(v) for v in re.search(r'viewBox="0 0 ([\d.]+) ([\d.]+)"',t).groups()]
    if abs(w-h)<1: png(t,P(*LP,f.replace('.svg','.png')),1024)
    else: png(t,P(*LP,f.replace('.svg','.png')),w*4,h*4)

# ---- app icons
I='icons'
save(svg(fav),I,'favicon.svg')
for s in (16,32,48,64,128,256,512,1024): png(svg(fav if s<=48 else icon),P(I,f'icon-{s}.png'),s)
ims=[Image.open(io.BytesIO(cairosvg.svg2png(bytestring=svg(fav).encode(),output_width=s,output_height=s))).convert('RGBA') for s in (16,32,48)]
ims[2].save(P(I,'favicon.ico'),format='ICO',sizes=[(16,16),(32,32),(48,48)],append_images=ims[:2])
apple=save(svg(bleed()+houses(s=1.12)),I,'apple-touch-icon.svg'); png(apple,P(I,'apple-touch-icon-180.png'),180)
for s in (192,512): png(svg(icon),P(I,f'android-chrome-{s}.png'),s)
mask=save(svg(bleed()+houses(s=0.98)),I,'maskable.svg')
for s in (192,512): png(mask,P(I,f'maskable-{s}.png'),s)
monoic=save(svg(mono(WHITE,0.95)),I,'monochrome.svg'); png(monoic,P(I,'monochrome-432.png'),432)

# ---- social
S='social'
av=save(svg(bleed()+houses(s=1.2)),S,'github-avatar-500.svg'); png(av,P(S,'github-avatar-500.png'),500)
def line(font,s,size,x,y,fill,tracking=0):
    dd,_=text_path(font,s,size,tracking); return f'<path transform="translate({x} {y})" d="{dd}" fill="{fill}"/>'
dots=''.join(f'<circle cx="{x}" cy="{y}" r="1.4" fill="{LINE}"/>' for x in range(14,1280,28) for y in range(14,640,28))
ban=f'<rect width="1280" height="640" fill="{CLOUD}"/>{dots}'
ban+=f'<g transform="translate(116 290)"><path transform="translate({r(-x0*1.0)} 0) scale(1.0)" d="{d}" fill="{SLATE}"/></g>'
ban+=line(inter,'A self-hosted app for your community.',30,118,372,MUTED)
ban+=f'<circle cx="124" cy="470" r="6" fill="{LEAF}"/>'+line(inter,'github.com/host39/neighborhood',22,140,478,MUTED)
ban+=f'<g transform="translate(852 176) scale(0.5625)">{icon}</g>'
ban=save(svg(ban,1280,640),S,'banner-1280x640.svg'); png(ban,P(S,'banner-1280x640.png'),1280,640)

# ---- colours
C='colors'
tokens={"color":{
 "accent":{"light":GREEN_T,"dark":GREEN_D,"usage":"Buttons, links, selection"},
 "accent-hover":{"light":"#166534","dark":"#86EFAC","usage":"Hover and pressed"},
 "on-accent":{"light":WHITE,"dark":NIGHT,"usage":"Text and icons on an accent fill"},
 "canvas":{"light":CLOUD,"dark":NIGHT,"usage":"Page background"},
 "surface":{"light":WHITE,"dark":TEXT,"usage":"Cards, dialogs"},
 "line":{"light":LINE,"dark":SLATE,"usage":"Borders, dividers"},
 "fg":{"light":TEXT,"dark":"#F1F5F9","usage":"Body text"},
 "muted":{"light":MUTED,"dark":"#94A3B8","usage":"Secondary text"},
 "approved":{"light":GREEN_T,"dark":GREEN_D,"usage":"Approved entry, paid bill"},
 "pending":{"light":"#B45309","dark":"#FBBF24","usage":"Waiting for a resident or an admin"},
 "denied":{"light":"#B91C1C","dark":"#F87171","usage":"Denied entry, overdue bill"},
 "brand":{"cloud":CLOUD,"slate":SLATE,"leaf":LEAF,"usage":"Logo and artwork only"}},
 "font":{"heading":"Outfit","body":"Inter"}}
json.dump(tokens,open(P(C,'tokens.json'),'w'),indent=2)
css=['/* Neighborhood colour tokens for the app.',
     '   Text tokens are 4.5:1 or more (WCAG AA) on canvas and surface in their theme. */',':root {','  color-scheme: light dark;']
for k,v in tokens['color'].items():
    if k=='brand':
        for n,c in v.items():
            if n!='usage': css.append(f'  --nh-brand-{n}: {c}; /* logo and artwork only */')
    else: css.append(f'  --nh-{k}: light-dark({v["light"]}, {v["dark"]}); /* {v["usage"]} */')
css+=['  --nh-font-heading: "Outfit", "Inter", system-ui, sans-serif;','  --nh-font-body: "Inter", system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;','}',
      ':root[data-theme="light"] { color-scheme: light; }',':root[data-theme="dark"]  { color-scheme: dark; }']
open(P(C,'tokens.css'),'w').write('\n'.join(css)+'\n')
sw=[('Cloud',CLOUD),('Slate',SLATE),('Leaf',LEAF),('Green text',GREEN_T),('Green on dark',GREEN_D),('Night',NIGHT)]
pb=f'<rect width="964" height="300" fill="#FFFFFF"/>'
for i,(n,c) in enumerate(sw):
    x=24+i*156; pb+=f'<rect x="{x}" y="24" width="140" height="180" rx="18" fill="{c}" stroke="{LINE}" stroke-width="2"/>'
    pb+=line(inter,n,20,x+2,240,TEXT)+line(inter,c,18,x+2,270,MUTED)
pal=save(svg(pb,964,300,'Neighborhood palette'),C,'palette.svg'); png(pal,P(C,'palette.png'),964,300)
print('built', OUT)
