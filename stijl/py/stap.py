"""stap.py UIT.json : maten en beeldnummers uit de tekeningen (gvffkunst.py) die de code van de menustijl nodig heeft; pipeline.py maakt er constanten van."""
import json,os,sys; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import gvffkunst as g, groepen
G=groepen.aan()
json.dump(dict(v43=bool(G&{1,3}),g2=2 in G,g4=4 in G,cijfer=g.cijferstap(),teller=g.TELLERSTAP,beeld=g.TELLER,std=g.STD,drive=g.DRIVE,woord=g.WOORDEN,band=g.BAND,veld=g.VELD,stdstap=g.stdstap(),
    k3=dict(**g.K3,**g.k3maten()),k3beeld=g.NR),open(sys.argv[1],'w'))
