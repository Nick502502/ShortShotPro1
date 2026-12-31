//! Alle afstelgetallen van de scherptehulp, op een plaats. Gekozen op nagerekende reeksen. Bijstellen na metingen op een camera raakt niets anders.
pub const GLAD: i32 = 6;          // traagheid van het gemiddelde (metingen)
pub const VERGEET: i32 = 1024;    // zo traag zakt een oude top weg (metingen)
pub const HOGER: i32 = 32;        // 1/32 hoger dan ooit = een nieuwe top
pub const MIN: i32 = 10;          // pas iets zeggen na 1/10 verschil tussen laagste en hoogste
pub const MIN_RUIS: i32 = 10;     // en minstens 10/2 keer de gemeten ruis
pub const WEG: i32 = 16; pub const WEG_R: i32 = 8; pub const WEG_RUIS: i32 = 5;         // zoveel moet het zakken voor de top "voorbij" is: 1/16, 1/8 van het verschil, 5/2 keer de ruis
pub const AAN: i32 = 32; pub const AAN_R: i32 = 14; pub const AAN_RUIS: i32 = 4;        // zo dicht bij de top = groen
pub const UIT: i32 = 12; pub const UIT_R: i32 = 7; pub const NA: u32 = 3;                // zo ver eronder, 3 keer na elkaar = niet meer groen
pub const RUIS_MAX: i32 = 17;     // ruis telt hoogstens als 1/17 van het contrast
pub const VOL: u32 = 15000;       // hierboven loopt de waarde van de camera vol (15.300-15.411)
pub const BEELD: u32 = 205;       // 20 % (van 1024) van het grove helderheidsbeeld anders = een ander beeld: de top vervalt
pub const LICHT: u32 = 256;       // 25 % lichter of donkerder: de top vervalt
pub const LICHT_STIL: u32 = 102;  // 10 %: geen groen zolang dat duurt
pub const ANDERS: u32 = 4;        // zoveel keer na elkaar (telkens na 4 metingen)
