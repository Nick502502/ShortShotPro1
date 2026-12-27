"""maakt bv/xpan.gvff: "L XPan" in dezelfde letter en maat als de andere tegels van het Q-menu"""
import os, sys; H=os.path.dirname(os.path.abspath(__file__))+'/'; sys.path.insert(0,H+'../stijl/py')
from gvffkunst import *
g,w,h,s=mono(80,48,midden(tekst('L XPan',23,mx=76),80,32)); open(sys.argv[1] if len(sys.argv)>1 else H+'xpan.gvff','wb').write(g.gvff()); print(len(g.gvff()),w,h,s)
