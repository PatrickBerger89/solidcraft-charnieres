//! Les commandes envoyées, vérifiées avec le faux hôte d'omicore, les refus dans chaque langue,
//! la réponse au dialogue et les contours des ailes.

use super::*;
use charniere::Plan;
use omicore::edit;
use omicore::fake::Plugin;
use omicore::outline::Piece;
use serde_json::{json, Value};
use std::collections::HashMap;

pub(crate) struct Charnieres;

impl Plugin for Charnieres {
    const COMMANDS: &'static [&'static str] = &OWN;
}

type Fake = omicore::fake::Fake<Charnieres>;

#[derive(Default)]
struct Memory(HashMap<String, Value>);

impl Prefs for Memory {
    fn get(&mut self, key: &str) -> Option<Value> {
        self.0.get(key).cloned()
    }
    fn set(&mut self, key: &str, value: Value) {
        self.0.insert(key.to_owned(), value);
    }
}

fn built(params: Value) -> (Fake, Value) {
    let mut h = Fake::default();
    let out = execute(&mut h, &mut Memory::default(), "charniere", &params).unwrap_or_else(|e| panic!("{params}: {e:?}"));
    (h, out)
}

/// Le réglage qu'un refus nomme et sa raison, après avoir vérifié que rien n'a touché au dessin.
fn refused(params: Value) -> (&'static str, String) {
    let mut h = Fake::default();
    match execute(&mut h, &mut Memory::default(), "charniere", &params) {
        Err(Failure::Input(field, why)) => {
            let changed: Vec<&str> = h.names().into_iter().filter(|c| !edit::READS.contains(c) && !c.starts_with("storage.get")).collect();
            assert!(changed.is_empty(), "{params} : refus après {changed:?}");
            (field, why)
        }
        other => panic!("{params}: {other:?}"),
    }
}

fn named(h: &Fake, command: &str) -> Vec<String> {
    h.calls.iter().filter(|(c, _)| c == command).map(|(_, a)| a["name"].as_str().unwrap_or("").to_owned()).collect()
}

#[test]
fn manifeste() {
    let mut sorted = OWN.to_vec();
    sorted.sort_unstable();
    assert_eq!(sorted, OWN.to_vec());
    let json: Value = serde_json::from_str(&plugin_json()).unwrap();
    assert_eq!(json["updates"], serde_json::json!({"github": "PatrickBerger89/solidcraft-charnieres"}));
    assert!(json["runtime"].get("ribbon_groups").is_none(), "un bouton simple, sans menu");
    assert!(json["runtime"]["entries"][0]["input_schema"]["x-solidcraft-icon"].as_str().unwrap().starts_with("icons/"));
    assert!(json["capabilities"].as_array().unwrap().contains(&json!("user-storage@0.1")));
    let names: Vec<&str> = json["runtime"]["entries"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["charniere"]);
    assert!(!plugin_json().contains("icons/edit.svg"), "pas de bouton Modifier");
}

#[test]
fn charniere_par_defaut() {
    let (h, out) = built(json!({}));
    assert_eq!(h.bodies().len(), 2, "{:?}", h.bodies());
    assert_eq!(out["leaves"], json!(["Charnière 40 x 40 aile 1", "Charnière 40 x 40 aile 2"]));
    assert_eq!(out["knuckles"], 5);
    assert_eq!(out["knuckle_length_mm"], 7.68);
    assert_eq!(out["pin_diameter_mm"], 3.8);
    assert_eq!(out["pin_hole_mm"], 4.6);
    assert_eq!(out["closed_gap_mm"], 2.0);
    assert_eq!(out["axis"], "Anneaux de 7,68 mm de long, axe de 3,8 mm");
    assert_eq!(out["screw_holes"], json!({"per_leaf": 2, "hole_mm": 3.8, "countersink_mm": 7.4}));
    // Trois anneaux et l'axe à l'aile 1, deux anneaux et leur trou à l'aile 2.
    let cyl = named(&h, "solid.cylinder");
    assert_eq!(cyl.len(), 7, "{cyl:?}");
    assert!(cyl[3].ends_with("axe") && cyl[6].ends_with("trou de l'axe"), "{cyl:?}");
    assert_eq!(named(&h, "solid.hole").len(), 4);
    // Les deux ailes et une base sous chacun des cinq anneaux.
    let ex = named(&h, "solid.extrude");
    assert_eq!(ex.len(), 7, "{ex:?}");
    assert_eq!(ex.iter().filter(|n| n.contains("base de l'anneau")).count(), 5, "{ex:?}");
    let pin = h.calls.iter().find(|(c, a)| c == "solid.cylinder" && a["name"].as_str().unwrap().ends_with("axe")).unwrap();
    assert_eq!(pin.1["radius"], 1.9);
    assert_eq!(pin.1["height"], 40.0);
    assert_eq!(pin.1["operation"], "join");
}

#[test]
fn axe_en_filament() {
    let (h, out) = built(json!({"lang": "en", "kind_en": "pin", "knuckles_en": 4, "holes_en": 0}));
    assert_eq!(out["leaves"], json!(["Hinge 40 x 40 leaf 1", "Hinge 40 x 40 leaf 2"]));
    assert_eq!(out["pin"], "a piece of 1.75 mm filament, 40 mm long");
    assert_eq!(out["pin_hole_mm"], 2.1);
    assert_eq!(out["leaf_2_apart_mm"], 15.0);
    assert!(out.get("screw_holes").is_none());
    // Quatre anneaux, deux par aile, et un trou dans chaque aile.
    let cyl = named(&h, "solid.cylinder");
    assert_eq!(cyl.len(), 6, "{cyl:?}");
    let holes: Vec<_> = h.calls.iter().filter(|(c, a)| c == "solid.cylinder" && a["operation"] == "cut").collect();
    assert_eq!(holes.len(), 2);
    assert!(holes.iter().all(|(_, a)| a["radius"] == 1.05));
    assert!(named(&h, "solid.hole").is_empty());
}

#[test]
fn a_clipser() {
    let (h, out) = built(json!({"kind": "clip"}));
    assert_eq!(h.bodies().len(), 2, "{:?}", h.bodies());
    assert_eq!(out["pin_diameter_mm"], 3.8);
    assert_eq!(out["opening_mm"], 3.2);
    assert_eq!(out["leaf_2_apart_mm"], 15.0);
    assert_eq!(out["axis"], "Anneaux de 7,68 mm de long, axe de 3,8 mm, ouverture de 3,2 mm");
    // Comme d'une pièce, et l'ouverture des anneaux de l'aile 2, du côté de l'aile 1.
    assert_eq!(named(&h, "solid.cylinder").len(), 7);
    let cut = h.calls.iter().find(|(c, _)| c == "solid.box").expect("ouverture");
    assert_eq!(cut.1["operation"], "cut");
    assert_eq!(cut.1["height"], 3.2);
    assert_eq!(cut.1["width"], 4.5);
    assert_eq!(cut.1["corner"], json!([-21.0, -4.5, 1.9]));
    assert!(cut.1["name"].as_str().unwrap().ends_with("ouverture des anneaux"));
    let (_, out) = built(json!({"lang": "en", "kind_en": "clip"}));
    assert_eq!(out["axis"], "Knuckles 7.68 mm long, 3.8 mm pin, 3.2 mm opening");
}

#[test]
fn refus() {
    for (params, key, why) in [
        (json!({"knuckle_d": 4.5}), "knuckle_d", "au moins 4,8 mm pour l'axe imprimé"),
        (json!({"kind": "pin", "knuckle_d": 4.2}), "knuckle_d", "au moins 4,5 mm pour le filament"),
        (json!({"kind": "clip", "knuckle_d": 4.5}), "knuckle_d", "au moins 4,8 mm pour l'axe imprimé"),
        (json!({"thickness": 3.4}), "thickness", "3,3 mm au plus pour des anneaux de 7 mm"),
        (json!({"knuckles": 12}), "knuckles", "11 au plus pour une charnière de 40 mm"),
        (json!({"width": 13}), "width", "au moins 13,3 mm pour les trous de vis"),
        (json!({"width": 6.5, "holes": 0}), "width", "au moins 6,9 mm pour ces anneaux"),
        (json!({"screw_d": 4.2}), "screw_d", "4,1 mm au plus pour des ailes de 2,5 mm"),
        (json!({"holes": 5}), "holes", "4 au plus sur 40 mm"),
        (json!({"lang": "en", "thickness_en": 3.4}), "thickness_en", "3.3 mm at most for 7 mm knuckles"),
        (json!({"clearance": 2}), "clearance", "doit valoir au moins 0,1 et au plus 1,5"),
    ] {
        let (k, w) = refused(params.clone());
        assert_eq!((k, w.as_str()), (key, why), "{params}");
    }
    // Sans trous, une aile étroite passe.
    built(json!({"width": 7, "holes": 0}));
}

#[test]
fn dialogue() {
    let mut h = Fake::default();
    let mut m = Memory::default();
    let out = update_fields(&mut h, &mut m, "charniere", &json!({"lang": "fr", "knuckles": 3, "kind": "pin"})).unwrap();
    assert_eq!(out["knuckles"]["hint"], "Anneaux de 13,07 mm de long, filament de 40 mm", "{out}");
    assert_eq!(out["knuckles_en"]["value"], 3, "{out}");
    let out = update_fields(&mut h, &mut m, "charniere", &json!({"lang": "fr", "thickness": 3.4})).unwrap();
    assert_eq!(out["thickness"]["hint"], "3,3 mm au plus pour des anneaux de 7 mm", "{out}");
    // La dernière langue employée est retenue.
    execute(&mut h, &mut m, "charniere", &json!({"lang": "en"})).unwrap();
    let out = update_fields(&mut h, &mut m, "charniere", &json!({})).unwrap();
    assert_eq!(out["lang"]["default"], "en");
}

fn default_plan() -> Plan {
    Plan { lang: langue::Lang::Fr, print: true, clip: false, length: 40.0, width: 20.0, thickness: 2.5, rk: 3.5, knuckles: 5, clearance: 0.4, holes: 2, screw: 3.5 }
}

#[test]
fn contours_des_ailes() {
    let plan = default_plan();
    // L'aile 1 : ses anneaux 1, 3, 5 vont jusqu'à l'axe, échancrée ailleurs à 3,9 mm.
    let a = plan.outline(0);
    let Piece::Line(edge) = &a[3] else { panic!() };
    assert_eq!(edge.first(), Some(&[20.0, -18.0]));
    assert_eq!(edge.last(), Some(&[-20.0, -18.0]));
    let (x0, x1) = plan.range(1);
    assert!(edge.contains(&[round4(x1 + 0.4), -3.9]) && edge.contains(&[round4(x0 - 0.4), -3.9]), "{edge:?}");
    assert!(edge.contains(&[20.0, 0.0]) && edge.contains(&[-20.0, 0.0]), "{edge:?}");
    // L'aile 2 : le reflet, échancrée face aux anneaux 1 et 5 jusqu'aux bouts.
    let b = plan.outline(1);
    let Piece::Line(edge) = &b[0] else { panic!() };
    assert_eq!(edge.first(), Some(&[-20.0, 18.0]));
    assert!(edge.contains(&[-20.0, 3.9]) && edge.contains(&[20.0, 3.9]), "{edge:?}");
    assert!(edge.contains(&[round4(x0), 0.0]) && edge.contains(&[round4(x1), 0.0]), "{edge:?}");
    // Les trous de vis à mi-largeur de la partie pleine, aux quarts de la longueur.
    assert_eq!(plan.hole_xs(), vec![-10.0, 10.0]);
    assert!((plan.hole_y() - 11.95).abs() < 1e-9);
}

use formulaire::round4;
