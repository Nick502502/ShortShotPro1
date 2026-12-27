"""Welk nieuw beeld hoort bij welk nummer. REGELS: (groep, nummers, maker, betekenis). Maat, plaats, wit of vlak worden uit het stockbeeld gemeten (maak.py)."""
import os,sys; sys.path[:0]=[os.path.dirname(os.path.abspath(__file__))]
from picto import *; from passen import *
import picto as P
G=[]
def r(groep,nrs,maker,wat): G.append((groep,[int(x,16) for x in nrs.split()],maker,wat))
def reeks(groep,start,woorden,wat,f=txt):
    for i,s in enumerate(woorden.split('|')):
        if s: r(groep,hex(start+i),f(s),f'{wat} {s}')
p=pic; F=lambda f,s=.72,b=28: pic(P.kaderf(f,s,b)); KT=lambda s,b=28,px=None: pic(P.kadert(s,b,px))
# waarschuwingen
r('melding','2 328',p(uitroep),'let op'); r('melding','568 812',p(schudden),'gevaar voor bewegen'); r('melding','569 815',p(afweg),'scherpstellen mislukt'); r('melding','816',p(thermometer),'te warm'); r('melding','7d0',F(vraag,.62),'geen beeld of onbekend')
r('melding','7d1',p(streepkader),'leeg kader (geen beeld)')
# standen
for n,s in zip('307 308 30b 30c 30e 30f 30a'.split(),'A C M P S SP EXR'.split()): r('stand',n,txt(s),f'opnamestand {s}')
for n,s in zip('50f 510 511 512'.split(),'AMPS'): r('stand',n,txt(s),f'opnamestand {s} (V4.2 vervangt hem in STANDARD)')
for n,s in zip('5d8 5db 5dd 5df'.split(),'AMPS'): r('stand',n,txt(s),f'opnamestand {s}, op vlak')
r('stand','309 2c4',p(camera),'opname'); r('stand','32c',txt('EXR'),'EXR'); r('stand','32d',onder(lambda:letters('EXR',20)[0],'AUTO'),'EXR AUTO'); r('stand','25e 25f',txt('Adv.'),'Adv.'); r('stand','7dd',txt('SP'),'SP')
# flits
r('flits','490 50b',p(bliksem),'flits aan'); r('flits','2b0 64d',p(bliksem),'flits aan, klein'); r('flits','48b 509 753 2b5',p(bliksemuit),'flits uit')
r('flits','26f',p(oog),'rode ogen'); r('flits','270 74e 492',onder(oog,'AUTO'),'rode ogen, automatisch'); r('flits','271',onder(oog,'AUTO'),'rode ogen automatisch, klein'); r('flits','272 74f 493 273',paar(oog,bliksem),'rode ogen, flits aan')
r('flits','277 750 494 2b7',onder(oog,'SLOW'),'rode ogen, lange sluitertijd'); r('flits','51c 755 7a2',onder(oog,'REAR'),'rode ogen, tweede gordijn'); r('flits','51b 79d',onder(bliksem,'REAR'),'flits, tweede gordijn')
r('flits','564 7f5',F(bliksem,.72,22),'flitser op afstand (commander)'); r('flits','565 7f8 2b8',paar(lambda:letters('S',24)[0],bliksem),'lange sluitertijd met flits'); r('flits','274 276',F(oog,.76),'rode ogen verwijderen')
# scherpstellen, macro, gezicht
r('scherpstellen','50c 579 57a 2b1',p(macro),'macro'); r('scherpstellen','2b2',onder(macro,'OFF'),'macro uit'); r('scherpstellen','5fd',p(loepmacro),'super macro'); r('scherpstellen','50e 5cc',KT('MF',28,13),'handmatig scherpstellen')
r('scherpstellen','333 337 2ae',p(gezichtkader),'gezicht herkend'); r('scherpstellen','334',naast(gezichtkader,'OFF'),'gezichtsherkenning uit'); r('scherpstellen','335',p(lach),'glimlach'); r('scherpstellen','369 36a',KT('A+M',28,11),'AF en met de hand'); r('scherpstellen','6f4',p(huisdier),'dier')
r('scherpstellen','462 56d 56f',p(lambda:pijl('<')),'pijl links'); r('scherpstellen','56e',p(lambda:pijl('<')),'pijl links, klein'); r('scherpstellen','475 7b4 7b6 7b7',p(lambda:pijl('>')),'pijl rechts'); r('scherpstellen','7b5',p(lambda:pijl('>')),'pijl rechts, klein')
r('scherpstellen','319 31b',p(lambda:pijl('v')),'pijl omlaag'); r('scherpstellen','31a',p(lambda:pijl('v')),'pijl omlaag, klein'); r('scherpstellen','825 827',p(lambda:pijl('^')),'pijl omhoog'); r('scherpstellen','826',p(lambda:pijl('^')),'pijl omhoog, klein')
r('scherpstellen','279',p(lambda:pijl('J')),'pijl linksonder'); r('scherpstellen','27a',p(lambda:pijl('L')),'pijl rechtsonder'); r('scherpstellen','27b',p(lambda:pijl('/')),'pijl linksboven'); r('scherpstellen','27c',p(lambda:pijl('\\')),'pijl rechtsboven')
r('scherpstellen','2fa 7d2',p(lambda:driehoek('v')),'driehoek omlaag'); r('scherpstellen','2fb 5ec 7d3 80f 589',p(lambda:driehoek('<')),'driehoek links'); r('scherpstellen','2fc 5ed 7d4 810 58a',p(lambda:driehoek('>')),'driehoek rechts'); r('scherpstellen','2fd 7d5',p(lambda:driehoek('^')),'driehoek omhoog')
r('scherpstellen','322',onder(lambda:letters('AE',18)[0],'L'),'belichting vast')
# meting, belichting
r('meting','4a1',p(diafragma),'diafragma'); r('meting','523',p(lambda:meet('m')),'meervelds'); r('meting','524',p(lambda:meet('s')),'spot'); r('meting','525',p(lambda:meet('g')),'gemiddeld'); r('meting','520 686',p(ev),'belichtingscorrectie')
r('meting','86e',p(diafragma),'diafragma'); r('meting','315',txt('OFF'),'uit')
EVG='57b:−1|57c:−1⅓|57d:−1⅔|57e:−⅓|57f:−2|580:−2⅓|581:−2⅔|582:−⅔|583:−3|71b:+1|71c:+1⅓|71d:+1⅔|71e:+⅓|71f:+2|720:+2⅓|721:+2⅔|722:+⅔|723:+3|725:±0|3e0:−1|3e1:−1⅓|3e2:−1⅔|3e3:−2|3e6:−⅓|3e7:−⅔|3e8:+1|3e9:+1⅓|3ea:+1⅔|3eb:+2|3ed:+⅓|3ee:+⅔'
for x in EVG.split('|'): n,s=x.split(':'); r('meting',n,('ev',s),f'belichtingscorrectie {s}')
EVK='575:−1|576:−⅓|577:−⅔|6dd:+1⅓|6de:+1⅔|6df:+1|6e0:+⅓|6e1:+2⅓|6e2:+2⅔|6e3:+2|6e4:+⅔|6e5:+3|6e6:±0'
for x in EVK.split('|'): n,s=x.split(':'); r('meting',n,('ev',s+' EV'),f'belichtingscorrectie {s} EV')
r('meting','71a 607',p(plus),'plus'); r('meting','606 5d0 2b3 726',p(min_),'min'); r('meting','84d',p(lambda:[rect(3,-13,18,1.5),rect(3,-7,18,1.5)]),'is')
# witbalans
r('witbalans','47d 506',p(lambda:tl(1)),'TL 1'); r('witbalans','47e 507',p(lambda:tl(2)),'TL 2'); r('witbalans','47f 508',p(lambda:tl(3)),'TL 3'); r('witbalans','391 4c5',p(lamp),'gloeilamp'); r('witbalans','393 4c6',p(zon),'daglicht'); r('witbalans','48f 50a',p(schaduw),'schaduw')
r('witbalans','56a 834',p(eigenwb2),'eigen meting'); r('witbalans','835',naast(eigenwb2,'2'),'eigen meting 2'); r('witbalans','56b 837',KT('K',26),'kleurtemperatuur'); r('witbalans','56c 839',p(water),'onderwater'); r('witbalans','836',KT('WB',28,12.5),'witbalans'); r('witbalans','838',p(wbfijn),'witbalans fijn')
# DR, ISO, beeldmaat, kwaliteit
for n,s in zip('4a2 4a3 4a4'.split(),'100 200 400'.split()): r('beeld',n,twee('DR',s,.26),f'dynamisch bereik {s}')
for n,s in zip('448 449 44a 44b'.split(),'1600 3200 400 800'.split()): r('iso',n,twee('ISO AUTO',s),f'ISO AUTO {s}')
for n,s in zip('44f 450 451 452 453 454 455 456'.split(),'100 12800 1600 200 3200 400 6400 800'.split()): r('iso',n,twee('ISO',s),f'ISO {s}')
r('iso','4c8 659',txt('ISO','R'),'ISO'); r('iso','65a',txt('AUTO','R'),'automatisch')
A='4c9:100|4cb:1000|4cd:10000|4ce:125|4cf:1250|4d1:12800|4d3:160|4d4:1600|4d6:200|4d8:2000|4da:250|4dc:2500|4de:25600|4e0:320|4e2:3200|4e4:400|4e6:4000|4e8:500|4ea:5000|4ec:640|4ee:6400|4f0:640|4f0:6400|4f2:800|4f4:8000|500:H 12800|504:L 100|65c:1000|65f:1250|660:12800|662:1600|663:200|664:2000|665:250|666:2500|667:320|668:3200|669:400|66a:4000|66b:500|66c:5000|66d:640|66e:6400|66f:800|671:H12800|672:H25600|673:L100|68d:200'
for x in A.split('|'): n,s=x.split(':'); r('iso',n,txt(s),f'ISO {s}')
r('iso','86c',twee('ISO','BASE',.42),'ISO onderste grens'); r('iso','86d',twee('ISO','LIMIT',.42),'ISO bovenste grens')
B='86f:1/100|870:1/125|871:1/15|872:1/160|873:1/200|874:1/250|875:1/30|876:1/320|877:1/4|878:1/40|879:1/400|87a:1/500|87b:1/60|87c:1/8|87d:1/80|3fe:3000|3ff:320|400:4|403:4000|405:50|529:1000|55d:2"'
for x in B.split('|'): n,s=x.split(':'); r('cijfers',n,txt(s),f'sluitertijd {s}')
HO,HK=25.4,21.0          # hoogte van een cijfer: lcd en elektronische zoeker / optische zoeker
for i in range(10): r('cijfers',hex(0x547+i),cijfer(str(i),HO),f'cijfer {i} (sluitertijd, diafragma)'); r('cijfers',hex(0x6b3+i),cijfer(str(i),HK),f'cijfer {i}, optische zoeker')
r('cijfers','551 552',cijfer('.',HO),'punt'); r('cijfers','6bd 6be',cijfer('.',HK),'punt, optische zoeker'); r('cijfers','553',cijfer('"',HO),'seconden'); r('cijfers','6bf',cijfer('"',HK),'seconden, optische zoeker'); r('cijfers','4be 64c',txt('F'),'F'); r('cijfers','4b9 64b',('streepjes','F'),'geen diafragma'); r('cijfers','3bf',('streepjes',''),'geen waarde')
r('cijfers','5bb',cijfer('0'),'cijfer 0'); r('cijfers','5bc',cijfer('1'),'cijfer 1'); r('cijfers','5be',cijfer('3'),'cijfer 3')
for n,s in zip('3dc 3dd 3de 3df 515 516 519 51a 594 595 596 700 1a6'.split(),'L M RAW S L M RAW S L M S 640'.split()): r('beeld',n,KT(s,20 if len(s)==1 else 28),f'beeldmaat {s}')
r('beeld','518 711 776',KT('HD',28,13),'film HD'); r('beeld','517 710 775',twee('Full','HD',.36),'film Full HD'); r('beeld','682',KT('OVF',28,12),'optische zoeker'); r('beeld','4c2',KT('Sepia',28,10),'sepia')
FS='4ba:Mono|4bb:M+G|4bc:M+R|4bd:M+Ye|4bf:Astia|4c0:Neg H|4c1:Neg S|4c3:Velvia'
for x in FS.split('|'): n,s=x.split(':'); r('film',n,txt(s),f'filmsimulatie {s}')
r('film','390',KT('Color',28,11),'kleur')
# zelfontspanner, drive
r('drive','566 803 818',naast(wekker,'10',1,.42),'zelfontspanner 10 s'); r('drive','567 804 819',naast(wekker,'2',1,.42),'zelfontspanner 2 s'); r('drive','285',paar(wekker,gezicht),'zelfontspanner gezicht'); r('drive','288',paar(wekker,wekker),'zelfontspanner groep')
r('drive','2c1 49a',p(lambda:stapel(None,2)),'reeks'); r('drive','51d 7a3',p(lambda:stapelg(berg)),'AE-bracketing'); r('drive','44c 4ff',p(lambda:stapelg('ISO')),'ISO-bracketing'); r('drive','51e 7ad',p(lambda:stapelg('DR')),'DR-bracketing'); r('drive','51f 7ae',p(lambda:stapelg(filmrol)),'film-bracketing')
r('drive','48c',onder(lambda:stapel(None,2),'OFF'),'geen reeks'); r('drive','513',p(dubbelbeeld),'dubbele belichting'); r('drive','514 6ef',p(panorama),'panorama'); r('film','35a',p(filmrol),'filmsimulatie (uitgebreide informatie bij weergave)'); r('drive','5ee 5ef',p(filmcamera),'film'); r('drive','35e',paar(lambda:letters('O',20)[0],lambda:pijl('v')),'reeks omlaag')
for i,n in enumerate('5f8 5f9 5fa 5fb'.split(),1): r('drive',n,p(lambda i=i:stapelt(str(i),i-1) if i>1 else kaderrond(0,-14,18,14,1.2) and [kaderrond(0,-14,18,14,1.2)]+tk('1',12,9,-3)),f'beeld {i} van de reeks')
r('drive','7de 7e1',p(lambda:stapel(berg,2)),'reeks bewaren'); r('drive','7b8',p(camerareset),'terugzetten')
# batterij
r('batterij','2ac',p(lambda:accu(0)),'batterij leeg'); r('batterij','497',p(lambda:accu(1)),'batterij een streep'); r('batterij','498',p(lambda:accu(2)),'batterij twee strepen'); r('batterij','499',p(lambda:accu(3)),'batterij vol')
# weergave
r('weergave','374',p(bak),'wissen'); r('weergave','375',F(bak,.76,22),'wissen, op vlak'); r('weergave','459',p(sleuteltje),'beveiligd'); r('weergave','45a 45b',F(sleuteltje,.76),'beveiligen'); r('weergave','480 481',p(slot),'vergrendeld'); r('weergave','482',p(slotopen),'ontgrendeld')
r('weergave','572',F(sleutel,.74,24),'bewerken'); r('weergave','573',onder(slot,'OFF'),'vergrendeling uit'); r('weergave','574',onder(slot,'ON'),'vergrendeling aan')
r('weergave','457',p(pauze),'pauze'); r('weergave','584',p(lambda:driehoek('<',2)),'terugspoelen'); r('weergave','394',p(lambda:driehoek('>',2)),'vooruitspoelen'); r('weergave','357',p(lambda:driehoek('>',3)),'snel vooruit'); r('weergave','358',p(lambda:driehoek('>',4)),'sneller vooruit'); r('weergave','7b1',p(lambda:driehoek('<')),'terug'); r('weergave','7b2',p(lambda:driehoek('<',3)),'snel terug'); r('weergave','7b3',p(lambda:driehoek('<',4)),'sneller terug')
r('weergave','7c1',p(speelkader),'afspelen'); r('weergave','7c2',p(lambda:driehoek('>')),'afspelen'); r('weergave','7c3',p(dia),'diavoorstelling'); r('melding','7e4 7e5',lambda b,h:([Q.rect(0,0,8,8)],8,8),'bezig: blokje van de voortgangskring'); r('weergave','7e6 7e7 588 252',p(opnamepunt),'opname loopt of punt'); r('weergave','58d 58f',p(kring),'kring'); r('weergave','7ba',p(lambda:[kaderrond(2,-15,20,10,5)]),'pil')
r('weergave','7e8',p(ster),'geen favoriet'); r('weergave','7e9',p(stervol),'favoriet'); r('weergave','6f5',p(boek),'fotoboek'); r('weergave','6f6',p(album),'album'); r('weergave','6f7 6f8',p(printer),'afdrukken (DPOF)'); r('weergave','6f2',p(verrekijker),'zoeken'); r('weergave','6f9',p(kwast),'penseel (functie niet gevonden)')
r('weergave','2eb',KT('COPY',28,10),'kopie'); r('weergave','306',KT('DCIM',28,10),'map'); r('weergave','2fe',p(eigenstand),'eigen instelling kiezen'); r('weergave','2c6 7c5',p(vink),'gekozen'); r('melding','2c7',p(sensor),'sensor schoonmaken'); r('weergave','2c9',p(omslaan),'blad omslaan (op het oog, niet gezien)'); r('weergave','5ea',F(rondpijl,.74,24),'draaien'); r('weergave','72e',p(cadeau),'cadeau (foto van andere camera)'); r('weergave','5f7',p(pagina),'volgend beeld'); r('weergave','7b0',p(verklein),'verkleinen'); r('weergave','35f',p(formaat),'formatteren')
r('weergave','821 822',p(lambda:hoeken()+[kaderrond(5,-15.4,14,10.8,.8)]),'beeldvak'); r('weergave','823 6f1',p(kaderleeg),'beeldkader')
# instellen
r('instellen','3a0',p(huis),'thuis'); r('instellen','373',p(vliegtuig),'plaatselijke tijd'); r('instellen','81b 81d',p(klok),'klok'); r('instellen','81c',p(reisklok),'tijdverschil'); r('instellen','81e',p(datum),'datum'); r('instellen','5eb 392',F(zon,.78,24),'helderheid'); r('instellen','82c',p(usb),'usb'); r('instellen','82e',p(tv),'tv of HDMI'); r('instellen','82f',p(microfoon),'microfoon'); r('instellen','7c7',p(sd),'kaart'); r('instellen','372',p(spreek),'taal'); r('instellen','7a1',p(lambda:rooster(3,3)),'raster'); r('instellen','829',p(draadloos),'draadloos'); r('instellen','82a',p(draadloos),'draadloos, klein'); r('instellen','82b',onder(draadloos,'OFF'),'draadloos uit')
r('instellen','286',onder(camera,'OFF'),'camera uit'); r('instellen','48e',onder(camera,'ON'),'camera aan'); r('instellen','431',p(cameraachter),'achterkant camera'); r('instellen','586 50d 587',onder(lambda:luidspreker(1),'OFF'),'stille stand'); r('instellen','585',onder(lambda:luidspreker(1),'ON'),'geluid aan'); r('instellen','620',p(lambda:luidspreker(2)),'geluid'); r('instellen','61e',p(knoptoon),'toetsgeluid'); r('instellen','61f',p(kruistoon),'geluid keuzeknop'); r('instellen','621',p(punttoon),'geluid'); r('instellen','622',p(noot),'sluitergeluid')
r('instellen','27e 27f 280 282',txt('AUTO'),'automatisch'); r('instellen','601 602 5e1',p(maan),'nacht'); r('instellen','36c 491 5e0',p(berg),'landschap'); r('instellen','458',p(gezicht),'portret'); r('instellen','5ff 600',KT('ND',28,13),'grijsfilter')
r('instellen','97 2b6 808 3a7',p(lambda:[lijn(12,-20,12,0,1.2),lijn(2,-10,22,-10,1.2)]),'kruis'); r('instellen','251',p(lambda:rooster(6,4)),'raster klein'); r('instellen','824',txt('??'),'plaatshouder')
# FONT_ICON (icoontekens in teksten): code -> (tekening, betekenis)
T={}
def t(c,f,wat): 
    for x in c.split(): T[int(x,16)]=(f,wat)
for c,s,wat in (('f03d','ISO','ISO'),('f064','DR','dynamisch bereik'),('f076','WB','witbalans'),('f082','Color','kleur'),('f0ba','COPY','kopie'),('f101','AE-L','AE-vergrendeling'),('f135','RAW','RAW'),('f19a','Fn','Fn-knop'),('f19d','AE/AF','AE/AF-vergrendeling'),('f1a6','640','beeldmaat 640'),('f1ba','C','eigen stand'),('f203','Lens','objectief'),('f207','NR','ruisonderdrukking'),('f217','Sharp','scherpte'),('f230','H tone','lichte tonen'),('f231','S tone','donkere tonen'),('f277','MF','hulp bij scherpstellen'),('f29f','File','bestandsnaam'),('f2d0','A+M','AF en met de hand'),('f0f0','Color','achtergrondkleur')): t(c,P.kadert(s),wat)
t('f1ac',pilt('RAW'),'RAW-knop'); t('f1fc',pilt('AF-L'),'AF-L-knop'); t('f00b',lambda:gezichtkader(),'gezicht uitsnijden'); t('f08e',gezichtkader,'gezichtsherkenning')
t('f02b f178',camera,'opname'); t('f02c f179 f1c9',filmcamera,'film'); t('f055',pixels,'beeldmaat'); t('f063',verdelen,'beeldkwaliteit'); t('f069',filmrol,'filmsimulatie'); t('f074',lambda:letters('F−',24)[0],'opnamestand'); t('f081',wbfijn,'witbalans fijn'); t('f086',lambda:stapelg(camera),'reeks')
t('f091 f187',lambda:meet('m'),'meervelds'); t('f094 f189',lambda:meet('g'),'gemiddeld'); t('f188',lambda:meet('s'),'spot'); t('f09d',boek,'fotoboek'); t('f0a1',verrekijker,'zoeken'); t('f0a6',bak,'wissen'); t('f0b8',lambda:bochtpijl(0),'draaien rechts'); t('f0b9',lambda:bochtpijl(1),'draaien links'); t('f0bb',sd,'kaart'); t('f0bf',lambda:letters('(DPOF)',15)[0],'DPOF'); t('f0c0',printer,'afdrukken'); t('f0c1',ir,'infrarood'); t('f0c2',klok,'datum en tijd'); t('f0c3',reisklok,'tijdverschil'); t('f0c6',spreek,'taal'); t('f0cd',camerareset,'terugzetten'); t('f0ce',formaat,'formatteren'); t('f0cf',beeldvink,'beeld tonen')
t('f0d2',lambda:[k for k in luidspreker(1)[:4]],'geluid uit'); t('f0d3',lambda:golven(1),'zacht'); t('f0d4',lambda:golven(2),'midden'); t('f0d5',lambda:golven(3),'luid')
for i,c in enumerate(('f0d9','f0da','f0db'),1): t(c,lambda i=i:noot()+letters(str(i),16,17.4,0)[0],f'geluid {i}')
t('f0e1',lambda:luidspreker(2),'volume'); 
for i,c in enumerate(('f0e7','f0e8'),1): t(c,lambda i=i:schudden()+letters(str(i),15,23,0)[0],f'beeldstabilisatie {i}')
t('f0fc',bliksem,'flits aan'); t('f0fe',lambda:letters('S',24,0,-1)[0]+dal(bliksem(),10,0),'lange sluitertijd met flits'); t('f0ff',bliksemuit,'flits uit'); t('f116',('onder',oog,'AUTO'),'rode ogen automatisch'); t('f117',lambda:oog()+dal(bliksem(),20,0),'rode ogen met flits'); t('f118',('onder',oog,'SLOW'),'rode ogen lange sluitertijd'); t('f218',('onder',oog,'REAR'),'rode ogen tweede gordijn'); t('f209',('onder',bliksem,'REAR'),'flits tweede gordijn'); t('f205',kaderf(bliksem,.76,24),'flits instellen')
t('f104',datum,'datum op foto'); t('f106',lambda:pijl('<'),'pijl links'); t('f107',lambda:pijl('>'),'pijl rechts'); t('f112',ster,'favoriet'); t('f119',lambda:stapelg(filmrol),'film-bracketing'); t('f123',info,'uitleg'); t('f127',kadert('IN'),'intern geheugen'); t('f129',cadeau,'foto van andere camera'); t('f12a',fotofout,'onbekend beeld'); t('f12d',kaderf(zon,.78,24),'schermhelderheid'); t('f12e',zon,'schermhelderheid zoeker'); t('f134',lambda:stapelg(berg),'reeks'); t('f136',lambda:kadert('C',22)()+sterretje(26,-3),'eigen stand terugzetten'); t('f13a',lambda:stapelg('DR'),'DR-bracketing'); t('f17d',panorama,'panorama'); t('f191',eigenstand,'eigen instelling kiezen')
t('f1ab',histogram,'histogram'); t('f1b6',lambda:stapelg('ISO'),'ISO-bracketing'); t('f1bb',kaderleeg,'beeldkader'); t('f1c0',lambda:camera()+sterretje(21.5,-17.6,2.6),'eigen beeldstand'); t('f1c1 f281',diafragma,'diafragma'); t('f1ce',wekker,'zelfontspanner'); t('f1fb',kaderf(wiel,.8,24),'instelwiel'); t('f1fe',sensor,'sensor schoonmaken'); t('f1ff',dubbelbeeld,'dubbele belichting'); t('f244',scherpstelvelden,'scherpstelveld'); t('f283',objring,'ring van het objectief'); t('f284',lambda:driehoek('v'),'keuzeknop')
# Functies die de X-Pro 1 niet heeft (code gedeeld met andere toestellen): wel getekend, niet nodig op de kaart
ANDER={int(x,16) for x in '25e 25f 271 273 285 286 288 2ae 2b7 30a 30f 32c 32d 333 334 335 337 35e 36c 372 392 431 458 48e 491 573 574 5e0 5e1 5fd 5ff 600 601 602 6f4 7b8 7dd 829 82a 82b 82f 86c 86d 86e'.split()}|set(range(0x86f,0x87e))
