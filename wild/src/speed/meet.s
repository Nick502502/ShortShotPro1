@ MEETWAARDEN kopieren (r0 naar, r1 van, r2 bytes): vervangt de byte-voor-byte-kopie 0x43b20 van de kernel bij de vaste oproepers van de lichtmeting. Apparaatadressen: nog altijd byte per byte.
 orrs ip, r0, r1
 bmi #0x43b20
 push {r0, lr}
 bl #0x966f88
 pop {r0, pc}
