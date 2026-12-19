#!/bin/sh
# Stáhne data UEX API 2.0 potřebná pro katalog Stantonu a Nyxu (spouštět ve složce scripts/uex).
# Výstup gen.py (data.json) se pak ručně promítne do konstant v src/index.html (LRAW2, NODES2, NSYS, RAW2, POS2, MAPS, RYIELD, REFS, SPRICE).
set -e
B=https://api.uexcorp.uk/2.0
for r in orbits space_stations cities outposts refineries_yields commodities jump_points terminals; do curl -s -o $r.json "$B/$r"; done
for s in 64 68 55; do curl -s -o dist_$s.json "$B/orbits_distances?id_star_system=$s"; done
for c in 63 19; do curl -s -o price_$c.json "$B/commodities_prices?id_commodity=$c"; done
python3 gen.py
