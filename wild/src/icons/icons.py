"""lijst2.py: onze tekening voor de pictogrammen die 4.6 nog van Fujifilm had. Zelfde helpers als iconen/lijst.py; zelf getekend, letters uit Lato (OFL).
groep, nummers, maker, betekenis"""
import json, math
from picto import *; from passen import *
import picto as P, kunst as Q
G=[]
def r(groep,nrs,maker,wat): G.append((groep,[int(x,16) for x in nrs.split()],maker,wat))
def lijst(groep,s,wat,f=txt):
    for x in s.split('|'):
        for y in x.split(): n,t=y.split(':',1); r(groep,n,f(t.replace('_',' ')),wat+' '+t)
def links(t,f=None):
    g=(f or txt)(t)
    def m(b,h): V,w,q=g(b,h); return V,max(b,w),q
    return m
def rechts(t):
    g=txt(t)
    def m(b,h): V,w,q=g(b,h); return schuif(V,max(0,b-w),0),max(b,w),q
    return m
p=pic; F=lambda f,s=.72,b=28: pic(P.kaderf(f,s,b)); KT=lambda s,b=28,px=None: pic(P.kadert(s,b,px))
# --- extra tekeningen, vak 24 x 20, y van -20 tot 0 ---
def palm(): return [boog(2,-4,15,300,358),lijn(17,-4,17,-1),*[boog(9.5+dx,-12+dy,6,a,b) for dx,dy,a,b in ((0,1,205,300),(5,0,250,340),(0,5,240,300))],lijn(1,-.8,23,-.8)]
def strand(): return [ring(6,-15,3.4),boog(6,1.5,6.4,215,325),boog(15.5,1.5,6.4,215,325),lijn(15,-6,15,-19),*keten((15,-19),(22,-8),(15,-8))]
def onder_(): return [boog(12,-6,7,180,360),lijn(1,-5.4,23,-5.4),lijn(5,-2,19,-2),lijn(12,-19.5,12,-15.6),lijn(3.6,-16,6,-13.2),lijn(20.4,-16,18,-13.2)]
def boom(): return [ring(12,-13,6.6),lijn(12,-13,12,-.6),lijn(12,-7.6,15,-10.6),lijn(8,-.8,16,-.8)]
def glas(): return [*keten((3,-19),(21,-19),(12,-9),dicht=True),lijn(12,-9,12,-1),lijn(7,-.9,17,-.9)]
def lopen(): return [ring(16,-17.4,2.2),lijn(14.4,-14.6,10,-8.4),*keten((10,-8.4),(14.6,-5.4),(12.4,-.6)),*keten((10,-8.4),(7,-4.4),(1.6,-4)),*keten((14,-14),(18.6,-10.4),(22,-11.6)),*keten((13.6,-14.2),(8.6,-14.8),(6,-11.4))]
def vis(): return [boog(11,-2,12,222,318),boog(11,-18,12,42,138),*keten((19.6,-10),(23.6,-15),(23.6,-5),dicht=True),schijf(6,-11,1.1)]
def kat(): return [*keten((3.6,-19),(8.4,-15),(15.6,-15),(20.4,-19),(20.4,-7),(15,-1.4),(9,-1.4),(3.6,-7),dicht=True),schijf(8.6,-9.6,1.1),schijf(15.4,-9.6,1.1),lijn(12,-6,12,-4)]
def hond(): return [kaderrond(6,-18,12,17,5),*keten((6.4,-16),(1.8,-13),(2.6,-6.4),(5.8,-8)),*keten((17.6,-16),(22.2,-13),(21.4,-6.4),(18.2,-8)),schijf(9.4,-11,1.1),schijf(14.6,-11,1.1),schijf(12,-5.6,1.6)]
def hart(): return [boog(7.4,-13.6,4.8,140,350),boog(16.6,-13.6,4.8,190,400),lijn(3.6,-10.4,12,-.8),lijn(20.4,-10.4,12,-.8)]
def groepje(): return [ring(7,-14,3.4),ring(17,-14,3.4),boog(7,1,8,215,325),boog(17,1,8,215,325)]
def sat(n=None): return lambda: [kaderrond(8,-13,7,7,.8),lijn(8,-9.6,1,-9.6),lijn(15,-9.6,22,-9.6),kaderrond(0,-14,5,9,.6),kaderrond(18,-14,5,9,.6),lijn(11.6,-6,11.6,-3),boog(11.6,-3.6,4,20,160)]
def streepn(n): return [Q.rect((x*5)*P.K,-(5+5*x)*P.K,2.4*P.K,(5+5*x)*P.K) for x in range(n)]
def streepjesn(n): return lambda: streepn(n)
def liniaal(): return [kaderrond(0,-15,28,11,1),*[lijn(4+4*i,-4.6,4+4*i,-8 if i%2 else -10) for i in range(6)]]
def flitskop(): return [*keten((4,-1),(4,-11),(9,-17),(15,-17),(15,-10),(9.4,-9),(9.4,-1),dicht=True),lijn(18,-17,23,-19),lijn(18,-13.4,23.4,-13.4),lijn(18,-10,23,-8)]
def terugpijl(l=1): v=[boog(12,-9,8,200,470),lijn(4.4,-6.4,1,-10.8),lijn(4.4,-6.4,8.4,-9.6)]; return v if l else spiegel(v)
def loep(): return [ring(10,-12,7.4),lijn(15.4,-6.6,22.4,-.6,1.8)]
def vrouw(): return [ring(12,-10,6.4),boog(12,-10,9.4,165,375),lijn(3,-8,3,-1),lijn(21,-8,21,-1)]
def tegenlicht(): return [ring(8,-9.6,4),boog(8,4,8.6,215,325),*sterretje(19,-15,3.6)]
def ooghart(): return oog()
def slagen(f,n=2): return lambda: [kaderrond(0,-15,20,15,1.4)]+[z for i in range(1,n+1) for z in (lijn(3*i,-15-2.4*i,20+3*i,-15-2.4*i),lijn(20+3*i,-15-2.4*i,20+3*i,-2.4*i))]+(klein(f,.56,3.2,-1.8)() if f else [])
def taart(g): return lambda: [ring(10,-10,9),lijn(10,-10,10,-19)]+([lijn(10,-10,10+9*math.cos(math.radians(g-90)),-10+9*math.sin(math.radians(g-90)))] if g<360 else [])
def zonvogel(): return [z for z in klein(zon,.7,-2,-6)()]+[boog(15,-1.6,3,200,320),boog(20.4,-1.6,3,220,340)]
def zonboom(): return klein(zon,.56,-2,-8.6)()+klein(boom,.7,8.6,0)()
def deelvlak(): return [kaderrond(0,-20,28,20,2),lijn(4,-3,24,-17),*keten((4,-14),(9,-14)),*keten((19,-6),(24,-6))]
def kompas(g):
    def f():
        a=math.radians(g); u=(math.sin(a),-math.cos(a)); v=(u[1],-u[0]); q=lambda s,t:(12+u[0]*s+v[0]*t,-10+u[1]*s+v[1]*t); return [ring(12,-10,9.4),*keten(q(6.4,0),q(-3.4,3.6),q(-1.4,0),q(-3.4,-3.6),dicht=True)]
    return f
def afvier(): return scherpstelvelden()
def afhoek(): return [kaderrond(0,-20,28,20,2),lijn(4,-13,12,-13),lijn(8,-17,8,-9)]
def afmidden(): return [kaderrond(0,-20,28,20,2),kaderrond(8,-15.6,12,11.2,.6),lijn(14,-13,14,-7),lijn(11,-10,17,-10)]
def dubbelkader(): return [kaderrond(0,-20,28,20,2),kaderrond(6,-15,16,10,.6)]
def afpatroon(): return [*[lijn(x,-19,x+3,-19) for x in (3,9)],*[lijn(3,y,3,y+3) for y in (-19,-13)],kaderrond(8,-14,12,10,.6),kaderrond(12,-10.6,11,10,.6)]
def filmrolt(s): return lambda: [kaderrond(0,-16,9,15,1.2),rect(2.6,-18.6,4,1.4),lijn(9,-14,11,-14),lijn(9,-3,11,-3)]+letters(s,15,12.6,-3)[0]
def blokjes(): return [schijf(3+5*i,-17+4.6*j,1) for i in range(5) for j in range(4) if (i+j)%2==0]
def rasterkader(): return [lijn(7,-20,7,0),lijn(19,-20,19,0),lijn(0,-14,26,-14),lijn(0,-6,26,-6)]
def film3d(): return filmcamera()
def panorp(): return pijl('>')
def setje(): return klein(sleutel,.62,4.6,-8)()+letters('SET',9,3.4,0)[0]
def nachtflits(): return klein(maan,.8,8,-3)()+klein(bliksem,.6,-3,0)()
def boogcam(): return klein(camera,.7,3.6,-3)()+[boog(12,-10,11.4,150,210),boog(12,-10,11.4,-30,30)]
def camster(): return camera()+sterretje(21.5,-17.6,2.6)
def camop(): return klein(camera,.78,-1,0)()+[lijn(21.5,-3,21.5,-17),lijn(17.8,-13.2,21.5,-17),lijn(25.2,-13.2,21.5,-17)]
def camburst(): return stapelg(camera)
def wereldterug(): return [ring(9,-9,7.6),boog(3.6,-9,7,-46,46,1.1),boog(14.4,-9,7,134,226,1.1),lijn(1.6,-9,16.4,-9,1.1),boog(17.5,-13,5,200,400),lijn(12.8,-13,11,-16.6),lijn(12.8,-13,16.4,-14.4)]
def ntsc(): return letters('NTSC',9.5,0,-11.6)[0]+[lijn(0,-10,25,-10,1.1)]+letters('PAL',9.5,3,-.6)[0]
def afstand(): return [ring(4,-10,3),schijf(4,-10,1),lijn(9,-10,23,-10),lijn(19,-14,23,-10),lijn(19,-6,23,-10)]
D='tmp/'
VR=json.load(open('measured/vraag.json'))
r('plaatshouder',' '.join(hex(n)[2:] for n in sorted(set(VR)|{0x25d,0x26e,0x813,0x814})),txt('?'),'leeg nummer: Fujifilm tekent hier ??')
# --- cijfers ---
lijst('cijfers','253:0 254:1 258:2 5bd:2 5bf:4 5c0:5 5c1:6 5c2:7 5c3:8 5c4:9 5ba:/ 2ba:3 2bb:2 2bc:1','cijfer',cijfer)
r('cijfers','257',('ev','⅓'),'1/3'); r('cijfers','259',('ev','⅔'),'2/3'); r('cijfers','3e4',('ev','−2⅓'),'-2 1/3'); r('cijfers','3e5',('ev','−2⅔'),'-2 2/3'); r('cijfers','3ec',('ev','+2⅓'),'+2 1/3')
lijst('diafragma','3ac:10 3ad:11 3ae:13 3af:14 3b0:16 3b1:2.0 3b2:2.2 3b3:2.5 3b4:2.8 3b5:3.2 3b6:3.6 3b7:4.0 3b8:4.5 3b9:5.0 3ba:5.6 3bb:6.4 3bc:7.1 3bd:8.0 3be:9.0','diafragma groot',links)
lijst('diafragma','4a6:F10 4a8:F13 4ac:F2.2 4ae:F2.8 4b0:F3.6 4b2:F4.5 4b4:F5.6 4b6:F7.1 4b8:F9.0','diafragma',links)
lijst('diafragma','638:F10 639:F11 63a:F13 63b:F14 63c:F16 63d:F2.0 63e:F2.2 63f:F2.5 640:F2.8 641:F3.2 642:F3.6 643:F4.0 644:F4.5 645:F5.0 646:F5.6 647:F6.4 648:F7.1 649:F8.0 64a:F9.0','diafragma zoeker',links)
lijst('iso','3c3:1000 3c4:10000 3c5:125 3c6:1250 3c7:12800 3c8:160 3c9:1600 3ca:200 3cb:2000 3cc:250 3cd:2500 3ce:320 3cf:3200 3d0:400 3d1:4000 3d2:500 3d3:5000 3d4:640 3d5:6400 3d6:800 3d7:8000 3d8:H12800 3d9:L100 502:H25600','ISO',links); r('iso','3c2',rechts('100'),'ISO 100'); r('iso','65b',rechts('100'),'ISO 100 zoeker')
lijst('iso','65d:10000 65e:125 661:160 670:8000','ISO zoeker',links); r('iso','3c1 44d',txt('ISO'),'ISO'); r('iso','44e',KT('ISO',28,12),'ISO in kader')
lijst('tijd','3ef:10 3f0:100 3f1:1000 3f2:125 3f3:13 3f4:15 3f5:160 3f6:2.5 3f7:20 3f8:200 3f9:2000 3fa:25 3fb:250 3fc:3 3fd:30 401:40 402:400 404:5 406:500 407:6 408:60 409:640 40a:8 40b:80 40c:800 41a:1.3 41b:1.3" 41c:1.5" 41d:1.6 41e:10" 41f:13" 420:15" 421:2 422:2.5" 423:20" 424:25" 425:2" 426:30" 427:3" 428:4" 429:5" 42a:6.5" 42b:8"','sluitertijd groot',links)
lijst('tijd','526:1.5" 527:10 528:100 52a:125 52b:13 52c:15 52d:160 52e:2.5 52f:2.5" 530:20 531:200 532:2000 533:25 534:250 535:2500 536:3 537:30 538:3000 539:320 53a:4 53b:40 53c:400 53d:4000 53e:5 53f:50 540:500 541:6 542:60 543:640 544:8 545:80 546:800 554:1.3 555:1.3" 556:1.6 557:10" 558:13" 559:15" 55a:2 55b:20" 55c:25" 55e:30" 55f:3" 560:4" 561:5" 562:6.5" 563:8"','sluitertijd',links)
lijst('tijd','692:10 693:100 69a:1600 69c:20 69d:200 69e:2000 6a4:3000 6a8:400 6b2:800 6c0:1.3 6c1:1.3" 6c2:1.5" 6c3:1.6 6c4:10" 6c5:13" 6c6:15" 6c7:2 6c8:2.5" 6c9:20" 6ca:25" 6cb:2" 6cc:30" 6cd:3" 6ce:4" 6cf:5" 6d0:6.5"','sluitertijd zoeker',links)
lijst('zelfontspanner','79e:1S 79f:−1S 7a0:SHUTTER','zelfontspanner')
for n,s in zip('2ca 2cb 2cc 2cd 2ce 2cf 2d0 2d1 2d2 2d3 2d4 2d5 2d6 2d7 2d8 2d9 2da 2db 2dc 2dd 2de 2df 2e0 2e1'.split(),'0·15 0·7 1·14 1·6 10·5 11·4 12·3 13·2 14·1 15·0 2·13 2·5 3·12 3·4 4·11 4·3 5·10 5·2 6·1 6·9 7·0 7·8 8·7 9·6'.split()): r('fotoboek',n,KT(s,32,12),'indeling van een bladzijde '+s)
# --- batterij ---
for n,k in (('296',1),('297',2),('298',3),('62b',1),('62c',2),('62d',3),('62e',0)): r('batterij',n,p(lambda k=k:accu(k)),f'batterij {k} streepjes')
# --- scherpstelling ---
r('scherpstelling','262',KT('AF',28,14),'autofocus'); r('scherpstelling','264',F(scherpstelvelden,.8),'scherpstelveld verplaatsen'); r('scherpstelling','265',p(afhoek),'scherpstelveld opzij'); r('scherpstelling','266',p(afmidden),'scherpstelveld midden'); r('scherpstelling','267',p(dubbelkader),'veld'); r('scherpstelling','269',KT('A+M',30,12),'automatisch en met de hand'); r('scherpstelling','26b',KT('AF',28,14),'hulplicht AF'); r('scherpstelling','26c',p(afpatroon),'volgveld')
r('scherpstelling','2c2',KT('AF-C',28),'continu'); r('scherpstelling','7c0',KT('AF-S',28),'enkel'); r('scherpstelling','5cd 67e',KT('MF',28,14),'met de hand'); r('scherpstelling','605',p(blokjes),'patroon'); r('scherpstelling','338',p(gezichtkader),'gezicht'); r('scherpstelling','336',F(gezichtkader,.74),'gezicht')
r('scherpstelling','68f',txt('[ ]'),'veld'); r('scherpstelling','691',txt('[•]'),'spot'); r('scherpstelling','7db',F(lambda:meet('m'),.7),'meervelds')
# --- flits ---
r('flits','36d 36e',p(flitskop),'losse flitser'); r('flits','4c4',p(flitskop),'losse flitser'); r('flits','64e',p(bliksemuit),'flits uit'); r('flits','64f',naast(bliksem,'S'),'lange sluitertijd met flits'); r('flits','626',p(lambda:oog()+dal(klein(bliksem,.8,0,-1)(),22,0)),'rode ogen met flits'); r('flits','625',onder(oog,'AUTO'),'rode ogen automatisch'); r('flits','627',onder(oog,'SLOW'),'rode ogen lange sluitertijd'); r('flits','628 447',txt('AUTO'),'automatisch'); r('flits','608',p(lambda:oog()+dal(bliksem(),22,0)),'flits en sterke gevoeligheid'); r('flits','5fe',p(oog),'nachtzicht'); r('flits','7f7',p(lambda:klein(bliksem,.95,-4,0)()+tk('±',17,20,-4)),'flitscorrectie')
# --- opname ---
lijst('stand','623:A 680:P 68b:S 593:A 624:Adv.','stand'); r('stand','681',p(panorama),'panorama'); r('stand','30d',onder(panorama,'PANO'),'panorama'); r('stand','603',p(nachtflits),'nacht'); r('stand','72f',KT('P/S',28,12),'P of S'); r('stand','724',txt('±'),'plus of min')
r('drive','283 284',p(lambda:klein(wekker,.8,0,-3)()+klein(hart,.5,14,0)()),'zelfontspanner koppel'); r('drive','289',p(lambda:klein(wekker,.8,0,-3)()+klein(groepje,.55,13.5,0)()),'zelfontspanner groep'); r('drive','7c8',onder(wekker,'OFF'),'zelfontspanner uit'); r('drive','3a3 5f4',p(schudden),'reeks'); r('drive','7a4 7a5 7a7',p(lambda:stapelg(camera)),'reeks'); r('drive','7a8',KT('CH',28,14),'snelle reeks'); r('drive','7ac',KT('CM',28,14),'gewone reeks'); r('drive','62f',p(lambda:stapelg(filmrol)),'film-bracketing'); r('drive','684',p(lambda:stapelg(berg)),'reeks'); r('drive','833',p(lambda:stapelg('WB')),'witbalans-bracketing'); r('drive','522 685',p(ev),'belichtingscorrectie'); r('drive','2c0',p(dubbelbeeld),'meervoudige belichting'); r('drive','5f5',p(dubbelbeeld),'meervoudige belichting'); r('drive','3a2',KT('HS',28,14),'hoge snelheid')
r('opname','2c5 5c7',p(camera),'opname'); r('opname','5f0',p(filmcamera),'film'); r('opname','5f1',p(filmcamera),'film'); r('opname','2b4',p(loepmacro),'dichtbij'); r('opname','35b',p(macro),'macro'); r('opname','317',p(liniaal),'afstand'); r('opname','318',p(diafragma),'diafragma'); r('opname','327',KT('EVF',28,12),'elektronische zoeker'); r('opname','360',p(rasterkader),'raster'); r('opname','39f',F(lambda:klein(histogram,1,0,0)(),.8),'histogram'); r('opname','7f9',p(boogcam),'horizon'); r('opname','39d 81f',KT('Tone',28,11),'toon'); r('opname','719',p(kaderleeg),'kader'); r('opname','27d',KT('!',28,16),'let op'); r('opname','43d',KT('IRSS',28,10),'stabilisatie'); r('opname','70f',KT('640',28,13),'640'); r('opname','72d',p(camster),'eigen beeldstand'); r('opname','6f3',p(camop),'camera omhoog'); r('opname','830',p(microfoon),'microfoon'); r('opname','67f',KT('ND',28,14),'grijsfilter')
for n,s in zip('2ff 300 301 302 395 396 397 398 399 39a 39b 39c'.split(),'DR DR DR DR SN SN SN SN HR HR HR HR'.split()): r('opname',n,KT(s,24,14),{'DR':'dynamisch bereik','SN':'gevoeligheid en ruis','HR':'hoge resolutie'}[s])
lijst('opname','635:DR_100 636:DR_200 637:DR_400','dynamisch bereik',lambda s:txt(s.split()[1]) if 0 else twee(*s.split()) if 0 else txt(s))
for n,s in zip('590 591 592'.split(),'16:9 3:2 4:3'.split()): r('beeld',n,txt(s),'verhouding '+s)
for n,s in zip('674 675 676 677 678 679 67a 67b 67c 67d 688 689 68a 68c 68d'.split(),'L|L F|RAW+LF|L N|RAW+LN|M|M F|RAW+MF|M N|RAW+MN|S|S F|RAW+SF|S N|RAW+SN'.split('|')): r('beeld',n,txt(s),'beeldmaat '+s)
r('beeld','713',KT('RAW',28,12),'RAW'); r('beeld','683',txt('RAW'),'RAW'); r('beeld','68e',txt('SD'),'kaart')
for n,s in zip('650 651 652 653 654 655 656 657'.split(),'S B BG BR BY Se St V'.split()): r('film',n,p(filmrolt(s)),'filmsimulatie '+s)
r('witbalans','6d2',p(lambda:eigenwb2()),'eigen witbalans'); r('witbalans','6d3',p(lamp),'gloeilamp'); r('witbalans','6d4',p(zon),'zon'); r('witbalans','6d5',p(lambda:tl(1)),'tl 1'); r('witbalans','6d6',p(lambda:tl(2)),'tl 2'); r('witbalans','6d8',KT('K',24,15),'kleurtemperatuur')
# --- panorama en hoeken ---
for n,g in (('6eb',120),('6ec',180),('6ed',360),('6ee',360)): r('panorama',n,onder(taart(g),str(g)),f'panorama {g} graden')
# --- weergave ---
r('weergave','299',F(vink,.7),'gekozen'); r('weergave','35c',p(lambda:terugpijl(1)),'linksom'); r('weergave','35d',p(lambda:terugpijl(0)),'rechtsom'); r('weergave','3a4',p(pagina),'overzetten'); r('weergave','3a5 4c7',KT('IN',28,14),'intern geheugen'); r('weergave','5c6',p(speelkader),'weergave'); r('weergave','83c 844',p(loep),'vergroten'); r('weergave','7ea',p(ster),'ster')
for n,k in (('7ec',3),('7ed',4),('7ee',5)): r('weergave',n,p(lambda k=k:[z for i in range(k) for z in dal(ster(),25*i,0)]),f'{k} sterren')
r('weergave','817',KT('TEXT',30,10),'tekst'); r('weergave','828',p(wereldterug),'terugzetten'); r('menu','5c8',p(setje),'instellingen'); r('menu','82d',p(ntsc),'tv-norm')
# --- onderwerpstanden, gps: heeft de X-Pro 1 niet, nummers bestaan wel ---
r('andere camera','29a 29b 29c',p(strand),'strand'); r('andere camera','29d 29e',p(vrouw),'portret'); r('andere camera','72b 72c',p(gezicht),'portret'); r('andere camera','388 389',p(boom),'landschap'); r('andere camera','6f0',p(glas),'feest'); r('andere camera','729 72a',p(tegenlicht),'tegenlicht'); r('andere camera','7cc 7cf',p(zonvogel),'buiten'); r('andere camera','7ce',p(zonboom),'buiten'); r('andere camera','7d6 7d8',p(sneeuw),'sneeuw'); r('andere camera','7df',p(kat),'kat'); r('andere camera','7e0',p(hond),'hond'); r('andere camera','7e3',p(lopen),'sport'); r('andere camera','7fb 7fc 83b',p(onder_),'zonsondergang'); r('andere camera','831',p(vis),'onder water')
r('andere camera','376 377',KT('GPS',30,12),'gps'); r('andere camera','383',p(sat()),'gps'); r('andere camera','384',p(lambda:sat()()+[lijn(4,-19,20,-1)]),'gps uit')
for n,k in (('378',1),('379',2),('37a',3)): r('andere camera',n,p(lambda k=k:klein(sat(),.72,-1,-5)()+dal(streepn(k),17,0)),f'gps {k}')
for n,k in (('385','1'),('386','2')): r('andere camera',n,naast(sat(),k),'gps '+k)
r('andere camera','387',p(lambda:klein(sat(),.8,-1,-4)()+klein(bliksem,.5,14,0)()),'gps')
for n,g in zip('37b 37c 37d 37e 37f 380 381 382'.split(),(90,0,45,315,180,135,225,270)): r('andere camera',n,p(kompas(g)),f'kompas {g}')
