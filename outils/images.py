"""Fait les images du plugin avec de vraies charnières construites par lui et rendues par
SolidCraft :

- les images de la liste « Type » (plugins/charnieres/pictures/type-une-piece.png,
  type-filament.png), posées sur une carte claire (512 × 384, carte #f4f6f9, bord #c3cdd9) : la
  charnière entrouverte en bleu, l'aile 2 un peu plus sombre, et le bout de filament en gris ;
  à clipser, l'aile 2 juste au-dessus de l'axe, ses anneaux ouverts tournés vers lui ;
  aucun texte, elles servent dans les deux langues ; toutes sans les traits des arêtes ;
- l'image de présentation (images/couverture.png) : des charnières de tailles et de couleurs
  différentes, à plat, entrouvertes ou repliées.

    python outils/images.py <solidcraft-cli> <paquet du plugin (dossier)> <dossier de travail>
"""
import json
import math
import shutil
import subprocess
import sys
from pathlib import Path

from PIL import Image, ImageDraw

CLI, PACKAGE, WORK = sys.argv[1], Path(sys.argv[2]), Path(sys.argv[3])
ROOT = Path(__file__).resolve().parent.parent
W, H = 512, 384
CARD, EDGE = (0xF4, 0xF6, 0xF9), (0xC3, 0xCD, 0xD9)
GREY, BLUE = "#ccd5df", "#5aa8e6"
DEFAULTS = {"length": 40.0, "width": 20.0, "knuckle_d": 7.0}

# Chaque image de la liste : les réglages et l'ouverture de l'aile 2 (degrés, 0 = à plat).
PICTURES = {"type-une-piece": ({}, 70), "type-filament": ({"kind": "pin"}, 70), "type-clip": ({"kind": "clip"}, 70)}

# Chaque charnière : ses réglages, sa place (x, y), son tour (un quart de tour entier, pour son
# ombre), l'ouverture de l'aile 2 et sa couleur.
SCENE = [
    ({"length": 120, "width": 30, "thickness": 3, "knuckle_d": 9, "knuckles": 7, "holes": 4, "screw_d": 4}, -80, 110, 0, 0, 0),
    ({"length": 80, "width": 25, "holes": 3, "kind": "pin"}, 70, 115, 0, 75, 1),
    ({"length": 45, "width": 25, "knuckle_d": 8, "thickness": 3, "holes": 2, "screw_d": 4}, 160, 115, 0, 95, 6),
    ({"length": 50, "width": 20, "knuckles": 5, "holes": 2}, -160, 35, 0, 60, 3),
    ({"length": 70, "width": 18, "thickness": 2, "knuckle_d": 6, "knuckles": 7, "holes": 3, "screw_d": 3}, -70, 35, 0, 20, 4),
    ({"length": 40, "width": 16, "kind": "pin", "holes": 2, "screw_d": 3}, 20, 35, 0, 178, 5),
    ({"length": 60, "width": 22, "knuckles": 5}, 115, 35, 0, 120, 2),
    ({"length": 30, "width": 12, "knuckles": 3, "holes": 0, "knuckle_d": 6, "thickness": 2}, -145, -35, 0, 45, 7),
    ({"length": 60, "width": 20, "kind": "pin", "knuckles": 6, "holes": 2}, -60, -35, 0, 0, 8),
    ({"length": 36, "width": 14, "knuckles": 3, "holes": 1, "screw_d": 3, "kind": "clip"}, 20, -35, 0, 70, 9),
    ({"length": 50, "width": 18, "kind": "pin", "knuckles": 5, "holes": 2, "screw_d": 3}, 105, -35, 0, 150, 10),
]

# Des couleurs de filaments PLA courants.
COLOURS = ["#3a6fc4", "#c8372d", "#5aa469", "#f2c14e", "#8e9aa8", "#f28c38", "#7b5ea7", "#2f9c95", "#e9e4d4", "#e07aa0", "#3b3b3b"]


def darker(colour, f=0.82):
    v = [int(colour[i:i + 2], 16) for i in (1, 3, 5)]
    return "#" + "".join(f"{round(c * f):02x}" for c in v)


def cli(*args):
    r = subprocess.run([CLI, *map(str, args)], capture_output=True, text=True, encoding="utf-8")
    if r.returncode:
        raise SystemExit(f"{args[:3]}: {r.stderr or r.stdout}")
    return r.stdout


def build(cases):
    """Construit les charnières avec le plugin (ses essais servent de recettes)."""
    plugin = WORK / "plugin"
    shutil.rmtree(plugin, ignore_errors=True)
    shutil.copytree(PACKAGE, plugin)
    tests = plugin / "tests"
    shutil.rmtree(tests, ignore_errors=True)
    tests.mkdir()
    for name, params in cases.items():
        (tests / f"{name}.json").write_text(json.dumps({"entry": "charniere", "description": name, "params": params, "expect": {}}), encoding="utf-8")
    out = WORK / "dessins"
    shutil.rmtree(out, ignore_errors=True)
    cli("plugin", "test", plugin, "--out", out)
    return out


def bodies(design):
    ev = design.with_suffix(".eval.json")
    cli("eval", design, "--json-out", ev, "--quiet")
    return [b["name"] for b in json.loads(ev.read_text(encoding="utf-8"))["bodies"]]


def posed(design, params, angle, pin):
    """Le même dessin, l'aile 2 tournée de `angle` degrés autour de l'axe, et pour une charnière
    à axe en filament, le bout de filament glissé dans les anneaux (`pin`). À clipser, l'aile 2
    reste un peu au-dessus de l'axe, à l'opposé de son ouverture : prête à se clipser."""
    p = {**DEFAULTS, **params}
    leaf = sorted(bodies(design))[1]
    rk, a = p["knuckle_d"] / 2, math.radians(angle)
    c, s = math.cos(a), math.sin(a)
    lift = 2 * rk if params.get("kind") == "clip" else 0.0
    commands = [{"command": "occurrence.move", "params": {"occurrence": f"{leaf}:1", "space": "local",
                 "to_matrix": [1, 0, 0, 0, 0, c, -s, round(s * rk + c * lift, 6), 0, s, c, round(rk - c * rk + s * lift, 6)]}}]
    if pin and params.get("kind") == "pin":
        L = p["length"]
        commands.append({"command": "solid.cylinder", "params": {"diameter": 1.75, "height": L + 8, "axis": "X", "base": [-L / 2 - 4, 0, rk],
                                                                  "operation": "new", "body_name": f"Filament {design.stem}"}})
    script = WORK / f"{design.stem}-pose.json"
    script.write_text(json.dumps({"commands": commands}), encoding="utf-8")
    out = design.with_name(f"{design.stem}-pose.sc")
    cli("run", script, "--in", design, "--save", out, "--quiet")
    return out


def colour_of(name, colour):
    if name.startswith("Filament"):
        return GREY
    return darker(colour) if name.endswith(("aile 2", "leaf 2")) else colour


def snapshot(design, raw, args, colours):
    """Rend le dessin sans les traits des arêtes : le moteur de capture les dessine toujours. Un
    second rendu, tout blanc, les montre seuls (un trait plus sombre que ce qui l'entoure) ; ces
    points prennent la couleur voisine dans le rendu en couleurs."""
    from PIL import ImageChops, ImageFilter
    cli("snapshot", design, "--out", raw, *args, *colours)
    white = raw.with_name(raw.stem + "-blanc.png")
    names = [c.split(":color=")[0] for c in colours[1::2]]
    cli("snapshot", design, "--out", white, *args, *sum((["--body", f"{n}:color=#ffffff"] for n in names), []))
    img = Image.open(raw).convert("RGBA")
    lum = Image.open(white).convert("RGBA")
    grey = lum.convert("L")
    around = grey.filter(ImageFilter.MaxFilter(5))
    edges = ImageChops.subtract(around, grey).point(lambda v: 255 if v > 28 else 0)
    edges = ImageChops.multiply(edges, img.getchannel("A").point(lambda v: 255 if v > 250 else 0))
    edges = edges.filter(ImageFilter.MaxFilter(3))
    # La couleur voisine : le rendu en couleurs dont les traits sont effacés, puis étalé.
    rgb = img.convert("RGB")
    fill = rgb.filter(ImageFilter.MedianFilter(7))
    rgb.paste(fill, (0, 0), edges)
    out = rgb.convert("RGBA")
    out.putalpha(img.getchannel("A"))
    out.save(raw)


def card(raw, out, scale):
    """Pose le rendu sur la carte, à l'échelle donnée."""
    img = Image.open(raw).convert("RGBA")
    img = img.crop(img.getbbox())
    img = img.resize((round(img.width * scale), round(img.height * scale)), Image.LANCZOS)
    s = 3  # carte dessinée en grand puis réduite, pour des bords nets
    big = Image.new("RGBA", (W * s, H * s), (0, 0, 0, 0))
    d = ImageDraw.Draw(big)
    d.rounded_rectangle((3 * s, 3 * s, (W - 3) * s, (H - 3) * s), radius=26 * s, fill=CARD + (255,), outline=EDGE + (255,), width=3 * s)
    base = big.resize((W, H), Image.LANCZOS)
    base.alpha_composite(img, ((W - img.width) // 2, (H - img.height) // 2))
    base.save(out)


def pictures():
    designs = build({k: v[0] for k, v in PICTURES.items()})
    raws = {}
    for name, (params, angle) in PICTURES.items():
        design = posed(designs / f"{name}.sc", params, angle, True)
        colours = []
        for b in bodies(design):
            colours += ["--body", f"{b}:color={colour_of(b, BLUE)}"]
        raw = WORK / f"{name}-brut.png"
        camera = {"target": [0, 0, 8], "yaw": -0.55, "pitch": 0.55, "distance": 170}
        snapshot(design, raw, ["--width", 1200, "--height", 1200, "--camera", json.dumps(camera), "--no-grid", "--no-axes", "--transparent", "--quality", "fine"], colours)
        raws[name] = raw
    boxes = [Image.open(r).getbbox() for r in raws.values()]
    scale = min(min((W - 60) / (b[2] - b[0]), (H - 50) / (b[3] - b[1])) for b in boxes)
    for name, raw in raws.items():
        out = ROOT / "plugins" / "charnieres" / "pictures" / f"{name}.png"
        card(raw, out, scale)
        print(out)


def place(x, y, deg):
    t = math.radians(deg)
    c, s = math.cos(t), math.sin(t)
    return [c, -s, 0, x, s, c, 0, y, 0, 0, 1, 0]


def cover():
    cases = {f"charniere-{n + 1}": params for n, (params, *_) in enumerate(SCENE)}
    designs = build(cases)
    colours, inserts, feet, seen = [], [], [], set()
    for n, (params, x, y, deg, angle, colour) in enumerate(SCENE):
        name = f"charniere-{n + 1}"
        design = posed(designs / f"{name}.sc", params, angle, True)
        inserts.append({"command": "component.insert_design", "params": {"path": str(design), "name": name, "to_matrix": place(x, y, deg)}})
        for b in bodies(design):
            assert b not in seen, f"deux corps s'appellent {b} : changez une cote"
            seen.add(b)
            colours += ["--body", f"{b}:color={colour_of(b, COLOURS[colour])}"]
        # L'empreinte de chaque charnière sur la table, pour son ombre.
        p = {**DEFAULTS, **params}
        L, Wd, rk = p["length"], p["width"], p["knuckle_d"] / 2
        y0, y1 = -Wd, max(Wd * math.cos(math.radians(angle)), rk)
        sx, sy = (L, y1 - y0) if deg % 180 == 0 else (y1 - y0, L)
        cy = (y0 + y1) / 2
        dx, dy = (0, cy) if deg == 0 else (-cy, 0) if deg == 90 else (0, -cy) if deg == 180 else (cy, 0)
        feet.append({"command": "solid.box", "params": {"length": round(sx, 2), "width": round(sy, 2), "height": 0.05,
                     "center": [round(x + dx, 2), round(y + dy, 2), 0.025], "operation": "new", "body_name": f"Ombre {n + 1}"}})
    camera = {"target": [0, 40, 10], "yaw": -0.42, "pitch": 0.62, "distance": 470}
    size = ["--width", 3200, "--height", 2000, "--camera", json.dumps(camera), "--no-grid", "--no-axes", "--transparent"]
    scene = WORK / "scene.json"
    scene.write_text(json.dumps({"commands": inserts}), encoding="utf-8")
    saved = WORK / "scene.sc"
    cli("run", scene, "--save", saved, "--quiet")
    raw = WORK / "scene.png"
    snapshot(saved, raw, [*size, "--quality", "ultra"], colours)
    shadows = WORK / "ombres.json"
    shadows.write_text(json.dumps({"commands": feet}), encoding="utf-8")
    shade = WORK / "ombres.png"
    cli("snapshot", shadows, "--out", shade, *size, *sum((["--body", f"{f['params']['body_name']}:color=#000000"] for f in feet), []))
    # Les ombres : les empreintes, floues, sous les charnières.
    from PIL import ImageFilter
    img = Image.open(raw).convert("RGBA")
    mask = Image.open(shade).convert("RGBA").getchannel("A").filter(ImageFilter.GaussianBlur(22))
    shadow = Image.new("RGBA", img.size, (40, 50, 65, 0))
    shadow.putalpha(mask.point(lambda v: round(v * 0.42)))
    layer = Image.new("RGBA", img.size, (0, 0, 0, 0))
    layer.alpha_composite(shadow)
    layer.alpha_composite(img)
    # Serrée sur les charnières, avec une marge, sur un fond clair dégradé, en 1600 × 1000.
    layer = layer.crop(layer.getbbox())
    cw, chh = 1600, 1000
    k = min((cw * 0.9) / layer.width, (chh * 0.86) / layer.height)
    layer = layer.resize((round(layer.width * k), round(layer.height * k)), Image.LANCZOS)
    bg = Image.new("RGBA", (cw, chh))
    d = ImageDraw.Draw(bg)
    top, bottom = (0xF4, 0xF6, 0xF9), (0xD6, 0xDD, 0xE6)
    for y in range(chh):
        f = y / (chh - 1)
        d.line([(0, y), (cw, y)], fill=tuple(round(a + (b - a) * f) for a, b in zip(top, bottom)) + (255,))
    bg.alpha_composite(layer, ((cw - layer.width) // 2, (chh - layer.height) // 2))
    out = ROOT / "images" / "couverture.png"
    bg.convert("RGB").save(out)
    print(out)


if __name__ == "__main__":
    WORK.mkdir(parents=True, exist_ok=True)
    if "--couverture" not in sys.argv:
        pictures()
    cover()
