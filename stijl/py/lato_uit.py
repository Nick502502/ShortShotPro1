"""Lato (OFL-1.1, Debian fonts-lato) -> contouren per teken via FreeType/cairo; alleen tekens die er echt in zitten. systeem-python3.
Schrijft out/outline_<gewicht>.json {code:[breedte,segs]} (1 em, y omlaag, kwadratisch bewaard als 'C') en out/outline_codes.json."""
import os,cairo,json,subprocess,re,sys
D=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+'/out/'
def codes(f):
    s=subprocess.run(['fc-query','--format=%{charset}',f],capture_output=True,text=True,check=True).stdout; r=set()
    for x in s.split(): a,_,b=x.partition('-'); r|=set(range(int(a,16),int(b or a,16)+1))
    return r
for fam,bst,uit in (('Lato Light','Lato-Light','light'),('Lato','Lato-Regular','regular')):
    C=codes(f'/usr/share/fonts/truetype/lato/{bst}.ttf')
    cr=cairo.Context(cairo.ImageSurface(cairo.FORMAT_A8,8,8)); fo=cairo.FontOptions(); fo.set_hint_style(cairo.HINT_STYLE_NONE); fo.set_hint_metrics(cairo.HINT_METRICS_OFF); cr.set_font_options(fo); cr.select_font_face(fam); cr.set_font_size(1000); out={}
    for c in sorted(x for x in C if x<0x2300):
        cr.new_path(); cr.move_to(0,0); cr.text_path(chr(c)); s=[[{0:'M',1:'L',2:'C',3:'Z'}[t]]+[v/1000 for v in p] for t,p in cr.copy_path()]
        while s and s[-1][0]=='M': s.pop()
        out[c]=[cr.text_extents(chr(c)).x_advance/1000,s]
    json.dump(out,open(D+f'outline_{uit}.json','w')); print(uit,len(out))
    if uit=='light': json.dump(sorted(out),open(D+'outline_codes.json','w'))
