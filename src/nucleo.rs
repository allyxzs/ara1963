// Indian curry spice notebook: bases, tempering and regional dishes.
// Per-serving home-style baselines; totals scale with servings.

pub struct Input {
    pub base: String,
    pub servings: f64,
    pub heat: f64,
    pub tempering: String,
}

pub struct Output {
    pub base: String,
    pub servings: f64,
    pub onion_g: f64,
    pub tomato_g: f64,
    pub ginger_g: f64,
    pub garlic_g: f64,
    pub turmeric_g: f64,
    pub cumin_g: f64,
    pub coriander_g: f64,
    pub garam_g: f64,
    pub chili_g: f64,
    pub tempering_g: f64,
    pub liquid_ml: f64,
    pub cook_min: f64,
    pub warnings: Vec<String>,
}

struct Spec { onion: f64, tomato: f64, ginger: f64, garlic: f64, turmeric: f64,
    cumin: f64, coriander: f64, garam: f64, liquid: f64, minutes: f64, note: &'static str }

fn spec(base: &str) -> Option<Spec> {
    Some(match base {
        "tomato_onion" => Spec { onion: 100.0, tomato: 80.0, ginger: 10.0, garlic: 10.0, turmeric: 1.0, cumin: 2.0, coriander: 4.0, garam: 2.0, liquid: 100.0, minutes: 35.0, note: "bloom_spices" },
        "coconut" => Spec { onion: 60.0, tomato: 40.0, ginger: 8.0, garlic: 8.0, turmeric: 1.0, cumin: 1.0, coriander: 3.0, garam: 1.0, liquid: 150.0, minutes: 30.0, note: "bloom_spices" },
        "yogurt" => Spec { onion: 80.0, tomato: 50.0, ginger: 10.0, garlic: 10.0, turmeric: 1.0, cumin: 2.0, coriander: 4.0, garam: 2.0, liquid: 120.0, minutes: 35.0, note: "yogurt_curdle" },
        "spinach" => Spec { onion: 70.0, tomato: 60.0, ginger: 10.0, garlic: 12.0, turmeric: 1.0, cumin: 2.0, coriander: 3.0, garam: 2.0, liquid: 80.0, minutes: 30.0, note: "spinach_color" },
        "dal" => Spec { onion: 40.0, tomato: 60.0, ginger: 8.0, garlic: 8.0, turmeric: 1.5, cumin: 1.0, coriander: 2.0, garam: 1.0, liquid: 250.0, minutes: 40.0, note: "dal_foam" },
        _ => return None,
    })
}

pub fn demo_input() -> Input {
    Input { base: "tomato_onion".into(), servings: 4.0, heat: 3.0, tempering: "cumin_seed".into() }
}

fn r1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }

pub fn plan(input: &Input) -> Result<Output, String> {
    let sp = spec(&input.base).ok_or_else(|| format!("unknown base: {}", input.base))?;
    if !["mustard_seed", "cumin_seed", "curry_leaf", "panch_phoron"].contains(&input.tempering.as_str()) {
        return Err(format!("unknown tempering: {}", input.tempering));
    }
    if input.servings <= 0.0 || input.servings > 100.0 {
        return Err("servings must be in (0, 100]".into());
    }
    if input.heat < 0.0 || input.heat > 5.0 {
        return Err("heat must be in [0, 5]".into());
    }
    let s = input.servings;
    let mut warnings = vec![sp.note.to_string(), "tempering_hot".to_string()];
    if input.heat >= 4.0 { warnings.push("very_hot".to_string()); }
    Ok(Output {
        base: input.base.clone(),
        servings: s,
        onion_g: r1(sp.onion * s),
        tomato_g: r1(sp.tomato * s),
        ginger_g: r1(sp.ginger * s),
        garlic_g: r1(sp.garlic * s),
        turmeric_g: r1(sp.turmeric * s),
        cumin_g: r1(sp.cumin * s),
        coriander_g: r1(sp.coriander * s),
        garam_g: r1(sp.garam * s),
        chili_g: r1(input.heat * 0.8 * s),
        tempering_g: r1(1.5 * s),
        liquid_ml: r1(sp.liquid * s),
        cook_min: sp.minutes,
        warnings,
    })
}

fn num(v: f64) -> String {
    if v == v.trunc() { format!("{}", v as i64) } else { format!("{}", r1(v)) }
}

pub fn output_json(o: &Output) -> String {
    let warnings: Vec<String> = o.warnings.iter().map(|w| format!("\"{}\"", w)).collect();
    format!(
        "{{\n  \"base\": \"{}\",\n  \"servings\": {},\n  \"onion_g\": {},\n  \"tomato_g\": {},\n  \"ginger_g\": {},\n  \"garlic_g\": {},\n  \"turmeric_g\": {},\n  \"cumin_g\": {},\n  \"coriander_g\": {},\n  \"garam_g\": {},\n  \"chili_g\": {},\n  \"tempering_g\": {},\n  \"liquid_ml\": {},\n  \"cook_min\": {},\n  \"warnings\": [{}]\n}}",
        o.base, num(o.servings), num(o.onion_g), num(o.tomato_g), num(o.ginger_g),
        num(o.garlic_g), num(o.turmeric_g), num(o.cumin_g), num(o.coriander_g),
        num(o.garam_g), num(o.chili_g), num(o.tempering_g), num(o.liquid_ml),
        num(o.cook_min), warnings.join(", ")
    )
}
