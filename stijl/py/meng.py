"""Controlegetal van STIJL.BIN, het lettertype en de taalbanken (SNEL_SOM): per woord h = (h ^ woord) * M, h ^= h >> 15. Elke stap is omkeerbaar, dus een enkel fout woord valt altijd op; al
het andere mist hij even zelden als een CRC-32 (1 op 2^32), voor drie opdrachten per woord in plaats van zestien. Zelfde rekenwerk in gedeeld/meng.s (camera)."""
import struct
def meng(b):
    b = bytes(b) + bytes(-len(b) % 4); h = 0x9e3779b9
    for w in struct.unpack(f'<{len(b) // 4}I', b): h = (h ^ w) * 0x85ebca77 & 0xffffffff; h ^= h >> 15
    return h
