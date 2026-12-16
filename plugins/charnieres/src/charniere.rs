//! L'entrée « Charnière / Hinge » : deux ailes à plat, ouvertes à 180°, reliées par des anneaux
//! le long d'un axe. Elle s'imprime telle quelle.
//!
//! L'axe suit X, à la hauteur du rayon des anneaux : le dessous des ailes et des anneaux est à
//! z = 0. L'aile 1 est du côté des y négatifs, l'aile 2 des y positifs. Les anneaux alternent :
//! ceux de rang pair (le premier compris) à l'aile 1, les autres à l'aile 2, séparés par le jeu.
//! Face à chaque anneau de l'autre aile, une aile est échancrée jusqu'au rayon des anneaux plus le
//! jeu : en tournant autour de l'axe, l'aile 2 passe au large des anneaux de l'aile 1, de l'aile à
//! plat (180°) jusqu'à l'aile repliée sur l'autre (0°).
//!
//! D'une pièce, un axe plein part de l'aile 1 et traverse les anneaux de l'aile 2, percés du
//! diamètre de l'axe plus deux fois le jeu. À axe en filament, tous les anneaux sont percés pour
//! un bout de filament de 1,75 mm. À clipser, l'aile 1 est celle d'une pièce ; les anneaux de
//! l'aile 2 sont ouverts du côté de l'aile 1, un peu moins large que l'axe, pour s'y clipser, et
//! l'aile 2 s'imprime à côté. Ouverts du côté opposé à leur aile, ils restent sur l'axe quand on
//! tire sur les ailes. Les trous de vis sont fraisés à 90° sur le dessus des ailes,
//! la face qui se retrouve contre l'autre aile quand la charnière est repliée.
//!
//! Sous chaque anneau, une base aux flancs à 45°, tangents à l'anneau, le pose sur le plateau :
//! il s'imprime sans supports. Elle reste dans l'ombre de l'anneau quand l'aile tourne.

use crate::formulaire::{round, round4, Spec};
use crate::forme::{extrude, Op};
use crate::langue::Lang;
use crate::{Failure, Host};
use omicore::model::{Place, Run};
use omicore::outline::{polygon, Outline, Piece};
use omicore::sketch::{Plane, Sketch};
use omicore::schema::{choice, int, num, opt, Field, Opt, Params};
use serde_json::{json, Map, Value};

/// L'épaisseur d'anneau gardée autour du trou de l'axe, en mm.
pub const KNUCKLE_WALL: f64 = 1.2;
/// Le plus petit axe imprimé, en mm de diamètre.
pub const MIN_PIN: f64 = 1.6;
/// Le trou pour un filament de 1,75 mm, et ce filament, en mm.
pub const HOLE: f64 = 2.1;
pub const FILAMENT: f64 = 1.75;
/// Le plus court anneau, en mm.
pub const MIN_KNUCKLE: f64 = 3.0;
/// Le rayon des coins extérieurs des ailes, en mm.
pub const CORNER: f64 = 2.0;
/// Le trou d'une vis : son diamètre plus ce jeu ; la fraisure : deux fois le diamètre plus ce
/// jeu, à 90°, en mm.
pub const SCREW_PLAY: f64 = 0.3;
pub const HEAD_PLAY: f64 = 0.4;
/// Ce qui reste au moins sous une fraisure, en mm.
pub const UNDER_HEAD: f64 = 0.4;
/// À clipser : de combien l'ouverture des anneaux est plus étroite que l'axe, de chaque côté, et
/// l'écart entre les deux ailes imprimées côte à côte, en mm.
pub const SNAP: f64 = 0.3;
pub const APART: f64 = 8.0;
/// La marge entre une fraisure et le bord ou l'échancrure de l'aile, en mm.
pub const MARGIN: f64 = 1.0;

const KINDS_FR: [Opt; 3] = [
    opt("print", "D'une pièce").image("pictures/type-une-piece.png").tip("L'axe est imprimé avec la charnière : elle sort de l'imprimante prête à tourner."),
    opt("pin", "Axe en filament").image("pictures/type-filament.png").tip("Les deux ailes s'impriment à part, percées pour un bout de filament de 1,75 mm qui les assemble."),
    opt("clip", "À clipser").image("pictures/type-clip.png").tip("Les deux ailes s'impriment à part ; les anneaux ouverts de l'aile 2 se clipsent sur l'axe de l'aile 1."),
];

const KINDS_EN: [Opt; 3] = [
    opt("print", "Print in place").image("pictures/type-une-piece.png").tip("The pin is printed with the hinge: it comes off the printer ready to turn."),
    opt("pin", "Filament pin").image("pictures/type-filament.png").tip("The two leaves print apart, drilled for a piece of 1.75 mm filament that joins them."),
    opt("clip", "Snap-on").image("pictures/type-clip.png").tip("The two leaves print apart; leaf 2's open knuckles snap onto leaf 1's pin."),
];

pub fn fields(l: Lang) -> Vec<Field> {
    let k = |key: &'static str| l.k(key);
    let t = |fr: &'static str, en: &'static str| l.t(fr, en);
    vec![
        choice(k("kind"), t("Type", "Type"), "print", if l == Lang::Fr { &KINDS_FR } else { &KINDS_EN }).section(t("Charnière", "Hinge")),
        num(k("length"), t("Longueur (mm)", "Length (mm)"), 40.0, 10.0, 400.0).help(t("Le long de l'axe, en mm.", "Along the pin, in mm.")),
        num(k("width"), t("Largeur d'une aile (mm)", "Leaf width (mm)"), 20.0, 5.0, 200.0).help(t("De l'axe au bord de l'aile, en mm.", "From the pin to the leaf's edge, in mm.")),
        num(k("thickness"), t("Épaisseur des ailes (mm)", "Leaf thickness (mm)"), 2.5, 1.2, 10.0),
        num(k("knuckle_d"), t("Diamètre des anneaux (mm)", "Knuckle diameter (mm)"), 7.0, 4.0, 40.0),
        int(k("knuckles"), t("Nombre d'anneaux", "Number of knuckles"), 5, 3, 25).help(t("Les anneaux alternent entre les deux ailes.", "The knuckles alternate between the two leaves.")),
        num(k("clearance"), t("Jeu (mm)", "Clearance (mm)"), 0.4, 0.1, 1.5)
            .help(t("L'écart autour de l'axe et entre deux anneaux, en mm.", "The gap round the pin and between two knuckles, in mm.")),
        int(k("holes"), t("Trous par aile", "Holes per leaf"), 2, 0, 12)
            .help(t("Des trous fraisés pour des vis à tête plate, 0 pour aucun.", "Countersunk holes for flat-head screws, 0 for none."))
            .section(t("Fixation", "Mounting")),
        num(k("screw_d"), t("Diamètre des vis (mm)", "Screw diameter (mm)"), 3.5, 1.5, 8.0),
    ]
}

pub const SPEC: Spec<Plan> = Spec {
    name: "charniere",
    title: "Charnière / Hinge",
    ribbon: "Charnière / Hinge",
    icon: "icons/charniere.svg",
    fields,
    plan,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub lang: Lang,
    /// D'une pièce (axe imprimé), sinon à axe en filament.
    pub print: bool,
    /// À clipser (l'axe est alors imprimé aussi : `print`).
    pub clip: bool,
    pub length: f64,
    pub width: f64,
    pub thickness: f64,
    /// Le rayon des anneaux.
    pub rk: f64,
    pub knuckles: usize,
    pub clearance: f64,
    pub holes: usize,
    pub screw: f64,
}

impl Plan {
    /// La longueur d'un anneau.
    pub fn knuckle(&self) -> f64 {
        (self.length - (self.knuckles - 1) as f64 * self.clearance) / self.knuckles as f64
    }
    /// L'anneau `i`, (début, fin) le long de X.
    pub fn range(&self, i: usize) -> (f64, f64) {
        let x0 = -self.length / 2.0 + i as f64 * (self.knuckle() + self.clearance);
        (x0, x0 + self.knuckle())
    }
    /// Le rayon de l'axe imprimé.
    pub fn pin(&self) -> f64 {
        self.rk - self.clearance - KNUCKLE_WALL
    }
    /// Le rayon du trou de l'axe dans les anneaux de l'aile 2 (et de l'aile 1 à axe en filament).
    pub fn bore(&self) -> f64 {
        if self.print {
            self.pin() + self.clearance
        } else {
            HOLE / 2.0
        }
    }
    /// À clipser : la largeur de l'ouverture des anneaux de l'aile 2. À clipser ou à axe en
    /// filament : de combien l'aile 2 est décalée vers les y positifs pour s'imprimer à part.
    pub fn opening(&self) -> f64 {
        2.0 * (self.pin() - SNAP)
    }
    pub fn apart(&self) -> f64 {
        if self.clip || !self.print {
            2.0 * self.rk + APART
        } else {
            0.0
        }
    }
    /// L'échancrure : la distance à l'axe du bord d'une aile face aux anneaux de l'autre.
    pub fn notch(&self) -> f64 {
        self.rk + self.clearance
    }
    /// Le diamètre du trou d'une vis et celui de sa fraisure.
    pub fn screw_hole(&self) -> f64 {
        self.screw + SCREW_PLAY
    }
    pub fn head(&self) -> f64 {
        2.0 * self.screw + HEAD_PLAY
    }
    /// La distance des trous de vis à l'axe, et leurs abscisses.
    pub fn hole_y(&self) -> f64 {
        (self.notch() + self.width) / 2.0
    }
    pub fn hole_xs(&self) -> Vec<f64> {
        let n = self.holes as f64;
        (0..self.holes).map(|j| -self.length / 2.0 + self.length * (2 * j + 1) as f64 / (2.0 * n)).collect()
    }
    /// L'écart entre les deux ailes repliées l'une sur l'autre.
    pub fn closed_gap(&self) -> f64 {
        2.0 * self.rk - 2.0 * self.thickness
    }

    /// Le contour d'une aile, à plat : l'aile 1 (`leaf` 0) vers les y négatifs, l'aile 2 vers les
    /// y positifs, échancrée face aux anneaux de l'autre, aux coins extérieurs arrondis.
    pub fn outline(&self, leaf: usize) -> Outline {
        let (hl, w, cr) = (self.length / 2.0, self.width, CORNER);
        let p = |x: f64, y: f64| [round4(x), round4(y)];
        // Les intervalles le long de X et la distance du bord intérieur à l'axe, de gauche à
        // droite : 0 face aux anneaux de l'aile, l'échancrure ailleurs.
        let mut steps: Vec<(f64, f64, f64)> = Vec::new();
        let push = |a: f64, b: f64, d: f64, steps: &mut Vec<(f64, f64, f64)>| {
            if b - a <= 1e-9 {
                return;
            }
            match steps.last_mut() {
                Some(last) if (last.2 - d).abs() < 1e-9 => last.1 = b,
                _ => steps.push((a, b, d)),
            }
        };
        for i in 0..self.knuckles {
            let (x0, x1) = self.range(i);
            push(x0, x1, if i % 2 == leaf { 0.0 } else { self.notch() }, &mut steps);
            if i + 1 < self.knuckles {
                push(x1, self.range(i + 1).0, self.notch(), &mut steps);
            }
        }
        // L'aile 1, parcourue dans le sens inverse des aiguilles d'une montre.
        let mut edge: Vec<[f64; 2]> = vec![p(hl, -w + cr)];
        for &(a, b, d) in steps.iter().rev() {
            edge.push(p(b, -d));
            edge.push(p(a, -d));
        }
        edge.push(p(-hl, -w + cr));
        edge.dedup();
        let mut out: Outline = vec![
            Piece::Arc { c: p(-hl + cr, -w + cr), a: p(-hl, -w + cr), b: p(-hl + cr, -w) },
            Piece::Line(vec![p(-hl + cr, -w), p(hl - cr, -w)]),
            Piece::Arc { c: p(hl - cr, -w + cr), a: p(hl - cr, -w), b: p(hl, -w + cr) },
            Piece::Line(edge),
        ];
        if leaf == 1 {
            // L'aile 2 : le reflet de ce contour, parcouru dans l'autre sens.
            let m = |q: [f64; 2]| [q[0], -q[1]];
            out = out
                .into_iter()
                .rev()
                .map(|piece| match piece {
                    Piece::Arc { c, a, b } => Piece::Arc { c: m(c), a: m(b), b: m(a) },
                    Piece::Line(pts) => Piece::Line(pts.into_iter().rev().map(m).collect()),
                    other => other,
                })
                .collect();
        }
        out
    }
}

pub fn plan(p: &Params, l: Lang) -> Result<Plan, Failure> {
    let plan = Plan {
        lang: l,
        print: p.choice("kind") != "pin",
        clip: p.choice("kind") == "clip",
        length: p.num("length"),
        width: p.num("width"),
        thickness: p.num("thickness"),
        rk: p.num("knuckle_d") / 2.0,
        knuckles: p.int("knuckles") as usize,
        clearance: p.num("clearance"),
        holes: p.int("holes") as usize,
        screw: p.num("screw_d"),
    };
    let n = |x: f64| l.n(x);
    let no = |key: &'static str, fr: String, en: String| Err(Failure::Input(key, if l == Lang::Fr { fr } else { en }));
    let c = plan.clearance;
    let least = if plan.print { MIN_PIN + 2.0 * c + 2.0 * KNUCKLE_WALL } else { HOLE + 2.0 * KNUCKLE_WALL };
    if 2.0 * plan.rk < least - 1e-9 {
        return if plan.print {
            no("knuckle_d", format!("au moins {} mm pour l'axe imprimé", n(least)), format!("at least {} mm for the printed pin", n(least)))
        } else {
            no("knuckle_d", format!("au moins {} mm pour le filament", n(least)), format!("at least {} mm for the filament", n(least)))
        };
    }
    let most = plan.rk - c / 2.0;
    if plan.thickness > most + 1e-9 {
        return no(
            "thickness",
            format!("{} mm au plus pour des anneaux de {} mm", n(most), n(2.0 * plan.rk)),
            format!("{} mm at most for {} mm knuckles", n(most), n(2.0 * plan.rk)),
        );
    }
    let most = ((plan.length + c) / (MIN_KNUCKLE + c) + 1e-9).floor();
    if plan.knuckles as f64 > most {
        return no(
            "knuckles",
            format!("{} au plus pour une charnière de {} mm", most, n(plan.length)),
            format!("{} at most for a {} mm hinge", most, n(plan.length)),
        );
    }
    let least = plan.notch() + if plan.holes > 0 { plan.head() + 2.0 * MARGIN } else { CORNER + MARGIN };
    if plan.width < least - 1e-9 {
        return if plan.holes > 0 {
            no("width", format!("au moins {} mm pour les trous de vis", n(least)), format!("at least {} mm for the screw holes", n(least)))
        } else {
            no("width", format!("au moins {} mm pour ces anneaux", n(least)), format!("at least {} mm for these knuckles", n(least)))
        };
    }
    if plan.holes > 0 {
        // La fraisure à 90° descend de (tête − trou) / 2 : elle laisse UNDER_HEAD sous elle.
        let most = 2.0 * (plan.thickness - UNDER_HEAD) - (HEAD_PLAY - SCREW_PLAY);
        if plan.screw > most + 1e-9 {
            return no(
                "screw_d",
                format!("{} mm au plus pour des ailes de {} mm", n(most), n(plan.thickness)),
                format!("{} mm at most for {} mm leaves", n(most), n(plan.thickness)),
            );
        }
        let most = ((plan.length / (plan.head() + MARGIN)) + 1e-9).floor();
        if plan.holes as f64 > most {
            return no("holes", format!("{} au plus sur {} mm", most, n(plan.length)), format!("{} at most along {} mm", most, n(plan.length)));
        }
    }
    Ok(plan)
}

/// Rien à corriger de soi-même dans la fenêtre.
pub fn adjust(_: &mut Map<String, Value>) -> Vec<&'static str> {
    Vec::new()
}

/// Sous le nombre d'anneaux : leur longueur, et l'axe ou le filament.
pub fn axis_text(plan: &Plan, l: Lang) -> String {
    let n = |x: f64| l.n(x);
    let k = n(plan.knuckle());
    match (l, plan.print) {
        (Lang::Fr, true) if plan.clip => format!("Anneaux de {k} mm de long, axe de {} mm, ouverture de {} mm", n(2.0 * plan.pin()), n(plan.opening())),
        (Lang::En, true) if plan.clip => format!("Knuckles {k} mm long, {} mm pin, {} mm opening", n(2.0 * plan.pin()), n(plan.opening())),
        (Lang::Fr, true) => format!("Anneaux de {k} mm de long, axe de {} mm", n(2.0 * plan.pin())),
        (Lang::En, true) => format!("Knuckles {k} mm long, {} mm pin", n(2.0 * plan.pin())),
        (Lang::Fr, false) => format!("Anneaux de {k} mm de long, filament de {} mm", n(plan.length)),
        (Lang::En, false) => format!("Knuckles {k} mm long, {} mm of filament", n(plan.length)),
    }
}

pub fn note(plan: &Plan, l: Lang) -> Vec<(&'static str, Value)> {
    vec![("knuckles", json!({"hint": axis_text(plan, l)}))]
}

pub fn names(plan: &Plan) -> [String; 2] {
    let n = |x: f64| Lang::En.n(x);
    let size = format!("{} x {}", n(plan.length), n(2.0 * plan.width));
    match plan.lang {
        Lang::Fr => [format!("Charnière {size} aile 1"), format!("Charnière {size} aile 2")],
        Lang::En => [format!("Hinge {size} leaf 1"), format!("Hinge {size} leaf 2")],
    }
}

/// Un cylindre le long de X, de `x0` à `x1`, de rayon `r`, sur l'axe : ajouté au corps de la
/// pièce ou retiré.
fn along(run: &mut Run, part: &str, what: &str, x0: f64, x1: f64, r: f64, rk: f64, operation: &str) -> Result<(), Failure> {
    let base = run.world([round4(x0), 0.0, round4(rk)]);
    let body = run.body();
    run.feature(
        "solid.cylinder",
        json!({"radius": round4(r), "height": round4(x1 - x0), "base": base, "axis": run.world_direction([1.0, 0.0, 0.0]),
               "operation": operation, "targets": [body], "name": format!("{part} {what}")}),
    )?;
    Ok(())
}

/// La base d'un anneau, de `x0` à `x1` : un trapèze sous lui, du plateau jusqu'aux points où ses
/// flancs à 45° touchent l'anneau.
fn base(run: &mut Run, part: &str, what: &str, x0: f64, x1: f64, rk: f64) -> Result<(), Failure> {
    let a = rk * std::f64::consts::FRAC_1_SQRT_2;
    let top = rk - a;
    let outline = vec![polygon(&[[-rk, 0.0], [rk, 0.0], [round4(a), round4(top)], [round4(-a), round4(top)]])];
    let plane = Plane::Custom { origin: [round4(x0), 0.0, 0.0], x: [0.0, 1.0, 0.0], y: [0.0, 0.0, 1.0] };
    let sketch = run.sketch(&Sketch::of(format!("{part} {what} 0"), plane, &outline))?;
    let body = run.body();
    run.feature(
        "solid.extrude",
        json!({"sketch": sketch, "distance": round4(x1 - x0), "operation": "join", "targets": [body], "name": format!("{part} {what}")}),
    )?;
    Ok(())
}

pub fn build(host: &mut dyn Host, values: &Value) -> Result<Value, Failure> {
    let plan = SPEC.check(values)?;
    let l = plan.lang;
    let names = names(&plan);
    let mut run = Run::start_in_design(host, &names, "XY")?;
    let (hl, t, rk) = (plan.length / 2.0, plan.thickness, plan.rk);
    for (leaf, name) in names.iter().enumerate() {
        let (index, part) = run.part(name)?;
        extrude(&mut run, &part, l.t("aile", "leaf"), 0.0, &plan.outline(leaf), t, Op::New)?;
        for i in (0..plan.knuckles).filter(|i| i % 2 == leaf) {
            let (x0, x1) = plan.range(i);
            along(&mut run, &part, &format!("{} {}", l.t("anneau", "knuckle"), i + 1), x0, x1, rk, rk, "join")?;
            base(&mut run, &part, &format!("{} {}", l.t("base de l'anneau", "knuckle base"), i + 1), x0, x1, rk)?;
        }
        if plan.print && leaf == 0 {
            along(&mut run, &part, l.t("axe", "pin"), -hl, hl, plan.pin(), rk, "join")?;
        } else {
            along(&mut run, &part, l.t("trou de l'axe", "pin hole"), -hl - 1.0, hl + 1.0, plan.bore(), rk, "cut")?;
        }
        if plan.clip && leaf == 1 {
            // L'ouverture des anneaux, du côté de l'aile 1, de l'axe jusqu'au dehors.
            let w = plan.opening();
            let corner = run.world([round4(-hl - 1.0), round4(-rk - 1.0), round4(rk - w / 2.0)]);
            let body = run.body();
            run.feature(
                "solid.box",
                json!({"length": round4(plan.length + 2.0), "width": round4(rk + 1.0), "height": round4(w), "corner": corner,
                       "operation": "cut", "targets": [body], "name": format!("{part} {}", l.t("ouverture des anneaux", "knuckle opening"))}),
            )?;
        }
        if leaf == 1 && plan.apart() > 0.0 {
            run.place(index, Place::shift([0.0, plan.apart(), 0.0]));
        }
        let side = if leaf == 0 { -1.0 } else { 1.0 };
        for (j, x) in plan.hole_xs().into_iter().enumerate() {
            let at = run.world([round4(x), round4(side * plan.hole_y()), round4(t)]);
            let body = run.body();
            run.feature(
                "solid.hole",
                json!({"position": at, "direction": run.world_direction([0.0, 0.0, -1.0]), "diameter": round4(plan.screw_hole()), "type": "countersink",
                       "cs_diameter": round4(plan.head()), "cs_angle": 90, "targets": [body], "name": format!("{part} {} {}", l.t("trou de vis", "screw hole"), j + 1)}),
            )?;
        }
    }

    let fr = l == Lang::Fr;
    let mut out = json!({
        "leaves": names,
        "knuckles": plan.knuckles,
        "knuckle_length_mm": round(plan.knuckle()),
        "opens_deg": [0, 180],
        "closed_gap_mm": round(plan.closed_gap()),
        "axis": axis_text(&plan, l),
    });
    if plan.print {
        out["pin_diameter_mm"] = json!(round(2.0 * plan.pin()));
        out["pin_hole_mm"] = json!(round(2.0 * plan.bore()));
        if plan.clip {
            out["opening_mm"] = json!(round(plan.opening()));
            out["leaf_2_apart_mm"] = json!(round(plan.apart()));
        }
    } else {
        out["pin"] = json!(if fr {
            format!("un bout de filament de {} mm, long de {} mm", l.n(FILAMENT), l.n(plan.length))
        } else {
            format!("a piece of {} mm filament, {} mm long", l.n(FILAMENT), l.n(plan.length))
        });
        out["pin_hole_mm"] = json!(HOLE);
        out["leaf_2_apart_mm"] = json!(round(plan.apart()));
    }
    if plan.holes > 0 {
        out["screw_holes"] = json!({"per_leaf": plan.holes, "hole_mm": round(plan.screw_hole()), "countersink_mm": round(plan.head())});
    }
    run.finish(&mut out)?;
    Ok(out)
}
