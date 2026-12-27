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
CLOUD='#F8FAFC'; SLATE='#334155'; LEAF='#16A34A'; WHITE='#FFFFFF'; MINT='#A7F3D0'; DEEP='#15803D'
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
def rect(x,y,w,h,rx,fill): return f'<rect x="{r(x)}" y="{r(y)}" width="{r(w)}" height="{r(h)}" rx="{r(rx)}" fill="{fill}"/>'

# ---- the mark: a fan of three passes. The front one has a check and a scan code.
CARD=(146,104,220,306,32)                       # x, y, width, height, corner radius
SLOT=(224,128,64,18,9)
BADGE=(256,214,52)                              # circle behind the check
CODE=[(196,292),(234,292),(286,292),(196,330),(268,330),(320,330),(196,368),(244,368),(282,368),(320,368)]
TILT=17; PIVOT=(256,440)
def card(angle,fill): return f'<g transform="rotate({angle} {PIVOT[0]} {PIVOT[1]})">{rect(*CARD,fill)}</g>'
def check(cx,cy,k,color,width):
    return (f'<path d="M{r(cx-26*k)} {r(cy)}l{r(19*k)} {r(19*k)}l{r(35*k)} {r(-39*k)}" fill="none" stroke="{color}" '
            f'stroke-width="{r(width)}" stroke-linecap="round" stroke-linejoin="round"/>')
def mark(small=False):
    out=card(-TILT,MINT)+card(TILT,DEEP)+rect(*CARD,LEAF)
    if small:   # favicon drawing: the fan and one big check, reads at 16 px
        return out+check(256,258,2.3,WHITE,46)
    out+=rect(*SLOT,WHITE)
    out+=f'<circle cx="{BADGE[0]}" cy="{BADGE[1]}" r="{BADGE[2]}" fill="{WHITE}"/>'+check(256,216,0.95,LEAF,18)
    return out+''.join(rect(x,y,30,30,6,WHITE) for x,y in CODE)

def rpath(x,y,w,h,rx):
    return (f'M{r(x+rx)} {r(y)}H{r(x+w-rx)}A{rx} {rx} 0 0 1 {r(x+w)} {r(y+rx)}V{r(y+h-rx)}A{rx} {rx} 0 0 1 {r(x+w-rx)} {r(y+h)}'
            f'H{r(x+rx)}A{rx} {rx} 0 0 1 {r(x)} {r(y+h-rx)}V{r(y+rx)}A{rx} {rx} 0 0 1 {r(x+rx)} {r(y)}Z')
# the two back passes with the front pass and a 14 px gap taken out
BEHIND="M80.2 142.6L77.4 143.9L74.7 145.5L72.2 147.4L69.9 149.5L67.7 151.8L65.9 154.4L64.3 157.1L62.9 159.9L61.9 162.9L61.1 165.9L60.7 169.0L60.5 172.2L60.7 175.3L61.2 178.4L61.9 181.4L132.7 412.9L133.7 415.8L135.1 418.7L136.7 421.4L138.6 423.9L140.7 426.2L143.0 428.3L145.6 430.2L148.3 431.8L151.1 433.1L154.1 434.2L157.1 434.9L160.2 435.4L163.4 435.5L166.5 435.4L169.6 434.9L205.7 424.0L178.0 424.0L173.5 423.8L169.0 423.1L164.6 422.0L160.4 420.5L156.3 418.6L152.4 416.2L148.8 413.6L145.5 410.5L142.4 407.2L139.8 403.6L137.4 399.7L135.5 395.6L134.0 391.4L132.9 387.0L132.2 382.5L132.0 378.0L132.0 136.0L132.2 131.5L133.1 126.2ZM306.3 424.0L342.4 434.9L345.5 435.4L348.6 435.5L351.8 435.4L354.9 434.9L357.9 434.2L360.9 433.1L363.7 431.8L366.4 430.2L369.0 428.3L371.3 426.2L373.4 423.9L375.3 421.4L376.9 418.7L378.3 415.8L379.3 412.9L450.1 181.4L450.8 178.4L451.3 175.3L451.5 172.2L451.3 169.0L450.9 165.9L450.1 162.9L449.1 159.9L447.7 157.1L446.1 154.4L444.3 151.8L442.1 149.5L439.8 147.4L437.3 145.5L434.6 143.9L431.8 142.6L428.8 141.5L378.9 126.2L379.8 131.5L380.0 136.0L380.0 378.0L379.8 382.5L379.1 387.0L378.0 391.4L376.5 395.6L374.6 399.7L372.2 403.6L369.6 407.2L366.5 410.5L363.2 413.6L359.6 416.2L355.7 418.6L351.6 420.5L347.4 422.0L343.0 423.1L338.5 423.8L334.0 424.0Z"
def mono(color):
    """One colour on transparent: the gap round the front pass and its details are cut out."""
    x,y,w,h,rx=CARD; gap=14
    out=f'<path d="{BEHIND}" fill="{color}"/>'
    cx,cy,cr=BADGE
    holes=rpath(*SLOT)+f'M{cx-cr} {cy}a{cr} {cr} 0 1 0 {2*cr} 0a{cr} {cr} 0 1 0 {-2*cr} 0Z'+''.join(rpath(a,b,30,30,6) for a,b in CODE)
    return out+f'<path fill-rule="evenodd" d="{rpath(*CARD)}{holes}" fill="{color}"/>'+check(256,216,0.95,color,18)

# ---- framing: measure the mark once, then centre and scale it into each canvas
def bbox(body):
    im=Image.open(io.BytesIO(cairosvg.svg2png(bytestring=svg(body).encode(),output_width=2048,output_height=2048)))
    return [v/4 for v in im.convert('RGBA').getbbox()]
X0,Y0,X1,Y1=bbox(mark()); MW,MH=X1-X0,Y1-Y0; MX,MY=(X0+X1)/2,(Y0+Y1)/2
def place(body,width,cx=256,cy=256):
    s=width/MW
    return f'<g transform="translate({r(cx-MX*s)} {r(cy-MY*s)}) scale({s:.4f})">{body}</g>'
def tile(fill,stroke): return f'<rect x="4" y="4" width="504" height="504" rx="112" fill="{fill}" stroke="{stroke}" stroke-opacity=".18" stroke-width="8"/>'
def bleed(fill=CLOUD): return f'<rect width="512" height="512" fill="{fill}"/>'

icon        = place(mark(),496)                              # the main logo, no square
square      = tile(CLOUD,SLATE)+place(mark(),400)
square_dark = tile(TEXT,WHITE)+place(mark(),400)
fav         = place(mark(small=True),504)
maskable    = bleed()+place(mark(),308)                      # inside the 80% safe circle
L=('logo','svg'); LP=('logo','png')
for name,body in (('icon',icon),('icon-square',square),('icon-square-dark',square_dark),('favicon',fav),('maskable',maskable),
                  ('monochrome',place(mono(SLATE),496)),('monochrome-white',place(mono(WHITE),496))):
    save(svg(body),*L,f'neighborhood-{name}.svg')

# ---- wordmark and lockups: "Neighborhood" in Outfit SemiBold, outlined
outfit=TTFont(OUTFIT)
if 'fvar' in outfit: outfit=instancer.instantiateVariableFont(outfit,{"wght":600})
inter=TTFont(INTER)
def text_path(font,s,size,tracking=0):
    gs=font.getGlyphSet(); cmap=font.getBestCmap(); upm=font['head'].unitsPerEm; sc=size/upm
    pen=SVGPathPen(gs); bp=BoundsPen(gs); cx=0
    for ch in s:
        g=cmap[ord(ch)]
        gs[g].draw(TransformPen(pen,(sc,0,0,-sc,cx*sc,0))); gs[g].draw(TransformPen(bp,(sc,0,0,-sc,cx*sc,0)))
        cx+=gs[g].width+tracking
    return pen.getCommands(), bp.bounds
d,(x0,y0,x1,y1)=text_path(outfit,'Neighborhood',112,tracking=-8)
WW=x1-x0; asc=-y0; desc=y1
def wordmark(color):
    pad=4
    return svg(f'<path transform="translate({r(pad-x0)} {r(asc+pad)})" d="{d}" fill="{color}"/>',WW+2*pad,asc+desc+2*pad)
def lockup(color):
    iw=152; gap=32; H=160
    b=place(mark(),iw,iw/2,H/2)+f'<path transform="translate({r(iw+gap-x0)} {r(H/2+asc/2-4)})" d="{d}" fill="{color}"/>'
    return svg(b,iw+gap+WW+4,H)
save(wordmark(SLATE),*L,'neighborhood-wordmark.svg')
save(wordmark(CLOUD),*L,'neighborhood-wordmark-light.svg')
save(lockup(SLATE),*L,'neighborhood-lockup.svg')
save(lockup(CLOUD),*L,'neighborhood-lockup-light.svg')
for f in sorted(os.listdir(os.path.join(OUT,*L))):
    t=open(os.path.join(OUT,*L,f)).read()
    w,h=[float(v) for v in re.search(r'viewBox="0 0 ([\d.]+) ([\d.]+)"',t).groups()]
    if abs(w-h)<1: png(t,P(*LP,f.replace('.svg','.png')),1024)
    else: png(t,P(*LP,f.replace('.svg','.png')),w*4,h*4)

# ---- app icons
I='icons'
save(svg(fav),I,'favicon.svg')
for s in (16,32,48,64,128,256,512,1024): png(svg(fav if s<=48 else icon),P(I,f'icon-{s}.png'),s)
for s in (512,1024): png(svg(square),P(I,f'icon-square-{s}.png'),s); png(svg(square_dark),P(I,f'icon-square-dark-{s}.png'),s)
ims=[Image.open(io.BytesIO(cairosvg.svg2png(bytestring=svg(fav).encode(),output_width=s,output_height=s))).convert('RGBA') for s in (16,32,48)]
ims[2].save(P(I,'favicon.ico'),format='ICO',sizes=[(16,16),(32,32),(48,48)],append_images=ims[:2])
apple=save(svg(bleed()+place(mark(),400)),I,'apple-touch-icon.svg'); png(apple,P(I,'apple-touch-icon-180.png'),180)
for s in (192,512): png(svg(icon),P(I,f'android-chrome-{s}.png'),s)
mask=save(svg(maskable),I,'maskable.svg')
for s in (192,512): png(mask,P(I,f'maskable-{s}.png'),s)
monoic=save(svg(place(mono(WHITE),340)),I,'monochrome.svg'); png(monoic,P(I,'monochrome-432.png'),432)

# ---- social
S='social'
av=save(svg(bleed()+place(mark(),400)),S,'github-avatar-500.svg'); png(av,P(S,'github-avatar-500.png'),500)
def line(font,s,size,x,y,fill,tracking=0):
    dd,_=text_path(font,s,size,tracking); return f'<path transform="translate({x} {y})" d="{dd}" fill="{fill}"/>'
dots=''.join(f'<circle cx="{x}" cy="{y}" r="1.4" fill="{LINE}"/>' for x in range(14,1280,28) for y in range(14,640,28))
ban=f'<rect width="1280" height="640" fill="{CLOUD}"/>{dots}'
ban+=f'<path transform="translate({r(116-x0)} 290)" d="{d}" fill="{SLATE}"/>'
ban+=line(inter,'A self-hosted app for your community.',30,118,372,MUTED)
ban+=f'<circle cx="124" cy="470" r="6" fill="{LEAF}"/>'+line(inter,'github.com/host39/neighborhood',22,140,478,MUTED)
ban+=place(mark(),300,1040,320)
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
 "brand":{"leaf":LEAF,"mint":MINT,"deep":DEEP,"cloud":CLOUD,"slate":SLATE,"usage":"Logo and artwork only"}},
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
sw=[('Leaf',LEAF),('Mint',MINT),('Deep',DEEP),('Cloud',CLOUD),('Slate',SLATE),('Green on dark',GREEN_D),('Night',NIGHT)]
pb=f'<rect width="1120" height="300" fill="#FFFFFF"/>'
for i,(n,c) in enumerate(sw):
    x=24+i*156; pb+=f'<rect x="{x}" y="24" width="140" height="180" rx="18" fill="{c}" stroke="{LINE}" stroke-width="2"/>'
    pb+=line(inter,n,20,x+2,240,TEXT)+line(inter,c,18,x+2,270,MUTED)
pal=save(svg(pb,1120,300,'Neighborhood palette'),C,'palette.svg'); png(pal,P(C,'palette.png'),1120,300)
print('built', OUT)
