import json, re, math
import numpy as np
L = lambda f: json.load(open(f + '.json'))['data']
O = {o['id']: o for o in L('orbits')}
ST = L('space_stations'); CI = L('cities'); OU = L('outposts'); TE = L('terminals')
SYSID = {'Stanton': 68, 'Pyro': 64, 'Nyx': 55}
PYM = {'S': 375, 'P1': 240, 'MX': 241, 'BL': 242, 'P4': 243, 'P5': 244, 'T': 245, 'CM': 392, 'PC': 387, 'SL': 393, 'GL': 388,
       'RF': 389, 'RN': 390, 'EG': 355, 'MG': 374, 'DD': 391, 'SG': 398, 'NG': 395}
PY_ST = {31: 'check', 32: 'orbit', 33: 'starl', 34: 'patch', 38: 'rods', 39: 'rats', 41: 'endg', 42: 'dud', 43: 'megu', 45: 'ruin', 46: 'gas', 50: 'sgw', 55: 'ngw'}
PY_OUT = {"Seer's Canyon": 'seer', 'Ashland': 'ash', 'Last Landings': 'lastl', 'Rustville': 'rust', 'Fallow Field': 'fallow', 'The Golden Riviera': 'gold'}

def dists(sid):
    d = {}
    for r in L('dist_%d' % sid):
        a, b = r['id_orbit_origin'], r['id_orbit_destination']
        if O.get(a, {}).get('id_star_system') == sid and O.get(b, {}).get('id_star_system') == sid and a != b:
            try: v = float(r['distance'])
            except: continue
            d[tuple(sorted((a, b)))] = v
    return d

def short(n):
    n = re.sub(r'Lagrange Point (\d)', r'L\1', n)
    n = n.replace('microTech', 'MicroTech').replace(' (Stanton system)', '').replace(' (Nyx system)', '').replace(' (Star)', '')
    return n

def slug(s):
    return re.sub(r'[^a-z0-9]+', '', s.lower())[:10]

out = {}
# ---- Pyro: NG distances that the app lacks
dp = dists(64); inv = {v: k for k, v in PYM.items()}
ng = []
for (a, b), v in dp.items():
    if 395 in (a, b):
        o = b if a == 395 else a
        if o in inv: ng.append('NG-%s:%d' % (inv[o], v))
out['PYRO_NG'] = ','.join(ng)

nodes, nsys, raw, pos, maps, locs = {}, {}, [], {}, {}, []
maxbox = {}
for t in TE:
    if t['type'] in ('commodity',) and t['is_available_live'] and t.get('max_container_size'):
        for k in ('id_space_station', 'id_city', 'id_outpost'):
            if t[k]:
                key = (k, t[k]); maxbox[key] = max(maxbox.get(key, 0), t['max_container_size'])
dock = {}
for t in TE:
    if t['is_available_live'] and t['has_loading_dock']:
        for k in ('id_space_station', 'id_city'):
            if t[k]: dock[(k, t[k])] = 1

for sname in ('Stanton', 'Nyx'):
    sid = SYSID[sname]; d = dists(sid)
    pref = 's' if sname == 'Stanton' else 'n'
    st = [s for s in ST if s['id_star_system'] == sid and s['is_available_live'] and s['id_orbit'] and (s['has_trade_terminal'] or s['has_cargo_center'] or s['has_freight_elevator'])]
    ci = [c for c in CI if c['id_star_system'] == sid and c['is_available_live'] or c['id'] == 2 and sid == 55]
    used = set(s['id_orbit'] for s in st) | set(c['id_orbit'] for c in ci)
    star = [o['id'] for o in O.values() if o['id_star_system'] == sid and o['is_star']][0]
    planets = sorted(set(o['id'] for o in O.values() if o['id_star_system'] == sid and o['is_planet'] and o['is_available_live']) | (used & {325}))
    keep = sorted(used | set(planets) | {star})
    keep = [k for k in keep if any(k in p for p in d)]
    key = lambda o: 'o%d' % o
    for o in keep:
        nodes[key(o)] = short(O[o]['name']) if o != star else 'hvězda ' + sname
        nsys[key(o)] = sname
    pairs = {(a, b): v for (a, b), v in d.items() if a in keep and b in keep}
    raw += ['%s-%s:%d' % (key(a), key(b), v) for (a, b), v in pairs.items()]
    # Floyd–Warshall + SMACOF pro mapu
    n = len(keep); ix = {o: i for i, o in enumerate(keep)}
    D = np.full((n, n), np.inf); np.fill_diagonal(D, 0)
    W = np.zeros((n, n))
    for (a, b), v in pairs.items():
        D[ix[a], ix[b]] = D[ix[b], ix[a]] = v; W[ix[a], ix[b]] = W[ix[b], ix[a]] = 1
    for k in range(n): D = np.minimum(D, D[:, [k]] + D[[k], :])
    print(sname, 'nodes', n, 'pairs', len(pairs), 'unreachable', int(np.isinf(D).sum()))
    W = np.where(W > 0, 1.0, 0.25); np.fill_diagonal(W, 0); W = W / np.maximum(D, 1) ** 2
    rng = np.random.default_rng(1); best = None
    for trial in range(20):
        X = rng.normal(size=(n, 2)) * 30
        V = -W.copy(); np.fill_diagonal(V, W.sum(1)); Vp = np.linalg.pinv(V)
        for it in range(600):
            dist = np.sqrt(((X[:, None] - X[None]) ** 2).sum(-1)); dist[dist == 0] = 1e-9
            B = -W * D / dist; np.fill_diagonal(B, 0); np.fill_diagonal(B, -B.sum(1))
            X = Vp @ B @ X
        dist = np.sqrt(((X[:, None] - X[None]) ** 2).sum(-1))
        stress = (W * (dist - D) ** 2).sum()
        if best is None or stress < best[0]: best = (stress, X.copy())
    X = best[1] - best[1][ix[star]]
    err = np.abs(np.sqrt(((X[:, None] - X[None]) ** 2).sum(-1)) - D)
    print('  mean err Gm', round(float(err[np.triu_indices(n, 1)].mean()), 2), 'max', round(float(err.max()), 1))
    for o in keep: pos[key(o)] = [round(float(X[ix[o], 0]), 1), round(float(X[ix[o], 1]), 1)]
    maps[sname] = {'star': key(star), 'planets': [key(p) for p in planets if p in keep]}
    # lokace
    for s in st:
        if s['id_orbit'] not in keep: continue
        o = O[s['id_orbit']]
        dd = short(o['name']) if o['is_lagrange'] or o['is_jump_point'] else short(o['name']) + ' · orbita'
        if o['is_jump_point']: dd = 'jump point'
        x = maxbox.get(('id_space_station', s['id']), 0)
        e = 1 if (s['has_loading_dock'] or dock.get(('id_space_station', s['id']))) else 0
        name = s['name']
        locs.append([pref + slug(s['nickname'] or name), name, sname + ' – stanice', dd, key(s['id_orbit']), x, 0, e, sname, 'st', s['id']])
    for c in ci:
        if c['id_orbit'] not in keep: continue
        x = maxbox.get(('id_city', c['id']), 0)
        e = 1 if (c['has_loading_dock'] or dock.get(('id_city', c['id']))) else 0
        locs.append([pref + slug(c['name']), c['name'], sname + ' – města', (c['moon_name'] or c['planet_name'] or short(O[c['id_orbit']]['name'])) + ' · povrch', key(c['id_orbit']), x, 1, e, sname, 'ci', c['id']])

ids = [l[0] for l in locs]; assert len(ids) == len(set(ids)), ids
out['NODES2'] = nodes; out['NSYS'] = nsys; out['RAW2'] = ','.join(raw); out['POS2'] = pos; out['MAPS'] = maps
out['LRAW2'] = [l[:9] for l in locs]
# mapování UEX → id v aplikaci
M = {}
for l in locs: M[(l[9], l[10])] = l[0]
for k, v in PY_ST.items(): M[('st', k)] = v
def locid(r):
    if r.get('id_space_station'): return M.get(('st', r['id_space_station']))
    if r.get('id_city'): return M.get(('ci', r['id_city']))
    if r.get('id_outpost'):
        nm = r.get('outpost_name') or ''
        return PY_OUT.get(nm)
    return None
# rafinérie
ry = {}
for y in L('refineries_yields'):
    lid = locid(y)
    if not lid: print('  refinery unmapped', y['star_system_name'], y['space_station_name'], y['city_name']); continue
    ore = re.sub(r' \((Ore|Raw)\)$', '', y['commodity_name'])
    ry.setdefault(lid, {})[ore] = y['value']
out['RYIELD'] = ry
refs = set(ry)
for s in ST:
    if s['has_refinery'] and s['is_available_live'] and M.get(('st', s['id'])): refs.add(M[('st', s['id'])])
out['REFS'] = sorted(refs)
# výkupní ceny RMC / CMAT
T = {t['id']: t for t in TE}
sp = {}
for cid, nm in ((63, 'RMC'), (19, 'CMAT')):
    rows = []
    for p in L('price_%d' % cid):
        if not p['price_sell']: continue
        t = T.get(p['id_terminal'], {})
        r = {'id_space_station': t.get('id_space_station'), 'id_city': t.get('id_city'), 'id_outpost': t.get('id_outpost'), 'outpost_name': t.get('outpost_name')}
        lid = locid(r)
        if lid and lid not in [x[0] for x in rows]: rows.append([lid, int(p['price_sell']), p['game_version']])
    rows.sort(key=lambda x: -x[1]); sp[nm] = rows
out['SPRICE'] = sp
open('data.json', 'w').write(json.dumps(out, ensure_ascii=False))
print('locs', len(locs)); print(json.dumps(out['LRAW2'], ensure_ascii=False)[:3000]); print(out['REFS']); print(sp)
