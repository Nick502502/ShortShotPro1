"""Tekent een vectorbeeld (GVFF, van Fujifilm of van ons) met cairo. Soort 1 = de firmware kleurt zwart (voorgrond), wit (achtergrond) en rood (rand) zelf in."""
import os, sys, struct, math; W=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))+'/'; sys.path[:0]=[W+'stijl/py',W+'stijl/ref']
import cairo; from PIL import Image; from gvff import parse
STOCK=open(W+'stijl/ref/stock-ffuser.bin','rb').read(); TAB=0x20e190; N=0x883
def rij(n,b=STOCK): return struct.unpack_from('<HHII',b,TAB+12*n)
def ruw(n,b=STOCK): p=rij(n,b)[3]; return b[p:p+200000]
def pad(c,q):
    co=q['co']; i=0; x=y=sx=sy=0; pc=None
    for s in q['segs']:
        r=s&1; s&=0x1e
        if s==0: c.close_path(); x,y=sx,sy; continue
        n={2:2,4:2,6:1,8:1,10:4,12:6,14:2,16:4}[s]; v=list(co[i:i+n]); i+=n
        if s==6: v=[v[0]+(x if r else 0)]
        elif s==8: v=[v[0]+(y if r else 0)]
        elif r: v=[a+(x if k%2==0 else y) for k,a in enumerate(v)]
        if s==2: c.move_to(*v); x,y=v; sx,sy=v
        elif s==4: c.line_to(*v); x,y=v
        elif s==6: x=v[0]; c.line_to(x,y)
        elif s==8: y=v[0]; c.line_to(x,y)
        elif s in(10,14):
            q0=v[:2] if s==10 else [2*x-pc[0],2*y-pc[1]] if pc else [x,y]; e=v[-2:]; c.curve_to(x+2/3*(q0[0]-x),y+2/3*(q0[1]-y),e[0]+2/3*(q0[0]-e[0]),e[1]+2/3*(q0[1]-e[1]),*e); pc=q0; x,y=e; continue
        elif s in(12,16):
            a=v[:2] if s==12 else [2*x-pc[0],2*y-pc[1]] if pc else [x,y]; z=v[-4:]; c.curve_to(*a,*z); pc=z[:2]; x,y=z[2:]; continue
        pc=None
def teken(d,w,h,kleur=None,s=1):
    """-> RGBA-beeld; kleur = (voor, achter, rand) als 0..1-kleuren met alfa voor soort 1"""
    g=parse(d) if isinstance(d,(bytes,bytearray)) else parse(d.gvff()); S=cairo.ImageSurface(cairo.FORMAT_ARGB32,round(w*s),round(h*s)); c=cairo.Context(S); L,B,R,O=g['box']; c.scale(s,s); c.translate(-L,h+min(B,O)); c.scale(1,-1)
    def verf(k):
        p=g['paints'][k]; a=p['rgba']
        if p['type']=='color':
            if kleur and not (.05<a[3]<.95 and max(a[:3])<.1):          # halfdoorzichtig donker vlak blijft donker (gemeten door V4.2: standard_licht)
                r,gr,b,al=a; k_=kleur[0] if r<.5 and gr<.5 and b<.5 else kleur[1] if r>.5 and gr>.5 and b>.5 else kleur[2]; a=(*k_[:3],k_[3]*al)
            c.set_source_rgba(*a); return
        G=cairo.LinearGradient(*a) if p['type']=='linear' else cairo.RadialGradient(a[2],a[3],0,a[0],a[1],max(p['r'],.01))
        for t in g['ramps'][p['ramp']]: G.add_color_stop_rgba(*t)
        c.set_source(G)
    for q in g['paths']:
        c.new_path(); pad(c,q); c.set_fill_rule(cairo.FILL_RULE_EVEN_ODD if q['rule']==0x1900 else cairo.FILL_RULE_WINDING)
        if q['mode']&2: verf(q['fill']); c.fill_preserve() if q['mode']&1 else c.fill()
        if q['mode']&1:
            verf(q['stroke']); c.set_line_width(max(q['lw'],.01)); c.set_line_join([cairo.LINE_JOIN_MITER,cairo.LINE_JOIN_ROUND,cairo.LINE_JOIN_BEVEL][q['join']-0x1800]); c.set_line_cap([cairo.LINE_CAP_BUTT,cairo.LINE_CAP_ROUND,cairo.LINE_CAP_SQUARE][q['cap']-0x1700]); c.stroke()
        c.new_path()
    S.flush(); I=Image.frombuffer('RGBa',(S.get_width(),S.get_height()),bytes(S.get_data()),'raw','BGRa',S.get_stride(),1); return I.convert('RGBA')
