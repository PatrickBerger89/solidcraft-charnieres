"""Vérifie les charnières des essais (solidcraft-cli plugin test --out DIR) contre un calcul à part :
le volume de chaque aile, l'encombrement, l'aile 2 (à clipser : remise sur l'axe, la place que la pose remplace) tournée autour de l'axe de 0 à 180° sans
toucher l'aile 1, et l'aile 2 retenue : poussée le long de l'axe (ou de travers, d'une pièce) d'un
peu plus que le jeu, elle heurte l'aile 1.

    python outils/verifier.py <cli> <dossier des essais>
"""
import json
import math
import subprocess
import sys
from pathlib import Path

CLI, DIR = sys.argv[1], Path(sys.argv[2])
TESTS = Path(__file__).resolve().parent.parent / "plugins" / "charnieres" / "tests"
DEFAULTS = {"kind": "print", "length": 40.0, "width": 20.0, "thickness": 2.5, "knuckle_d": 7.0, "knuckles": 5, "clearance": 0.4, "holes": 2, "screw_d": 3.5}
# Les règles du plugin, redites ici.
WALL, HOLE, CORNER, SCREW_PLAY, HEAD_PLAY, SNAP, APART = 1.2, 2.1, 2.0, 0.3, 0.4, 0.3, 8.0


def band(r, a):
    """L'aire du disque de rayon r dans une bande de demi-largeur a passant par son centre."""
    return 2 * (a * math.sqrt(r * r - a * a) + r * r * math.asin(a / r))


def case(name):
    c = json.loads((TESTS / f"{name}.json").read_text(encoding="utf-8"))
    p = {k[:-3] if k.endswith("_en") else k: v for k, v in c["params"].items() if k != "lang"}
    return {**DEFAULTS, **p}


def expected(p):
    L, W, t, rk, n, c = p["length"], p["width"], p["thickness"], p["knuckle_d"] / 2, p["knuckles"], p["clearance"]
    k = (L - (n - 1) * c) / n
    notch = rk + c
    h = rk - t
    segment = rk * rk * math.acos(h / rk) - h * math.sqrt(rk * rk - h * h)
    rp = rk - c - WALL
    r, R = (p["screw_d"] + SCREW_PLAY) / 2, (2 * p["screw_d"] + HEAD_PLAY) / 2
    hc = R - r
    sink = math.pi * r * r * t + math.pi * hc / 3 * (R * R + R * r + r * r) - math.pi * r * r * hc
    out = []
    for leaf in (0, 1):
        own = sum(1 for i in range(n) if i % 2 == leaf)
        area = W * L - notch * (L - own * k) - 2 * (1 - math.pi / 4) * CORNER ** 2
        v = t * area + own * k * (math.pi * rk * rk - segment / 2)
        # La base à 45° sous chaque anneau, du côté opposé à son aile (l'autre moitié est dans l'aile).
        a = rk / math.sqrt(2)
        v += own * k * ((rk + a) * (rk - a) - rk * rk * (math.pi / 4 - 0.5)) / 2
        if p["kind"] in ("print", "clip"):
            v += math.pi * rp * rp * (L - own * k) if leaf == 0 else -math.pi * (rp + c) ** 2 * own * k
            if p["kind"] == "clip" and leaf == 1:
                # L'ouverture : la moitié de la bande de l'anneau, du côté de l'aile 1.
                a = rp - SNAP
                v -= own * k * (band(rk, a) - band(rp + c, a)) / 2
        else:
            v -= math.pi * (HOLE / 2) ** 2 * own * k
        v -= p["holes"] * sink
        out.append(v)
    return out, rk, (2 * rk + APART if p["kind"] in ("clip", "pin") else 0.0)


fails = 0


def check(label, got, want, tol):
    global fails
    ok = abs(got - want) <= tol
    fails += not ok
    print(f"  {'ok ' if ok else 'ÉCHEC'} {label} : {got:.3f} (attendu {want:.3f} ± {tol:.3f})")


def poses(design, moves, tag):
    """Le chevauchement des deux ailes à chaque pose de l'aile 2, en mm³."""
    commands = []
    for m in moves:
        commands += [m, {"command": "inspect.interference", "params": {}}]
    path = DIR / f"_{tag}.json"
    path.write_text(json.dumps({"commands": commands}), encoding="utf-8")
    out = DIR / f"_{tag}.out.json"
    r = subprocess.run([CLI, "run", str(path), "--in", str(design), "--results", "--quiet", "--json-out", str(out)], capture_output=True, text=True, encoding="utf-8")
    if r.returncode:
        raise SystemExit(f"{design}: {r.stderr}")
    res = json.loads(out.read_text(encoding="utf-8"))
    steps = res if isinstance(res, list) else res["results"]
    found = []
    for s in steps:
        s = s.get("result", s) if isinstance(s, dict) else s
        if isinstance(s, dict) and "interferences" in s:
            found.append(sum(i["volume_mm3"] for i in s["interferences"]))
    return found


def turned(occ, deg, rk, dx=0.0, dy=0.0):
    a = math.radians(deg)
    c, s = math.cos(a), math.sin(a)
    m = [1, 0, 0, dx, 0, c, -s, s * rk + dy, 0, s, c, rk - c * rk]
    return {"command": "occurrence.move", "params": {"occurrence": occ, "space": "local", "to_matrix": [round(v, 9) for v in m]}}


for design in sorted(DIR.glob("*.sc")):
    p = case(design.stem)
    print(design.stem)
    want, rk, apart = expected(p)
    ev = DIR / f"{design.stem}.eval.json"
    r = subprocess.run([CLI, "eval", str(design), "--json-out", str(ev), "--quiet"], capture_output=True, text=True, encoding="utf-8")
    if r.returncode:
        raise SystemExit(f"{design.stem}: {r.stderr}")
    bodies = sorted(json.loads(ev.read_text(encoding="utf-8"))["bodies"], key=lambda b: b["name"])
    check("nombre de corps", len(bodies), 2, 0)
    for leaf, b in enumerate(bodies):
        check(f"volume de l'aile {leaf + 1} (mm³)", b["volume_mm3"], want[leaf], want[leaf] * 5e-4)
    lo = [min(b["bbox"]["min"][i] for b in bodies) for i in range(3)]
    hi = [max(b["bbox"]["max"][i] for b in bodies) for i in range(3)]
    check("longueur", hi[0] - lo[0], p["length"], 0.01)
    check("largeur ouverte (et l écart des ailes imprimées à part)", hi[1] - lo[1], 2 * p["width"] + apart, 0.01)
    check("hauteur (les anneaux)", hi[2] - lo[2], p["knuckle_d"], 0.01)
    check("dessous à z = 0", lo[2], 0.0, 0.001)
    occ = f"{bodies[1]['name']}:1"
    angles = list(range(0, 181, 15))
    got = poses(design, [turned(occ, a, rk) for a in angles], "tourne")
    check(f"aile 2 tournée de 0 à 180° ({len(got)} poses) : plus grand chevauchement", max(got), 0.0, 1e-6)
    c = p["clearance"] + 0.1
    pushes = [turned(occ, 0, rk, dx=c), turned(occ, 0, rk, dx=-c)]
    if p["kind"] in ("print", "clip"):
        pushes += [turned(occ, 90, rk, dy=c), turned(occ, 90, rk, dy=-c)]
    if p["kind"] == "clip":
        # Vers l'ouverture : l'axe, plus large qu'elle, la retient.
        pushes += [turned(occ, 0, rk, dy=-c)]
    got = poses(design, pushes, "pousse")
    check(f"aile 2 poussée de {c:.1f} mm ({len(got)} sens) : elle heurte l'aile 1", float(min(got) > 0.001), 1.0, 0)

print("Tout est bon." if not fails else f"{fails} échec(s).")
sys.exit(1 if fails else 0)
