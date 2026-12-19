
use ara1963::nucleo::{demo_input, plan, Input};

#[test]
fn demo_curry_for_four() {
    let r = plan(&demo_input()).unwrap();
    assert_eq!(r.onion_g, 400.0);
    assert_eq!(r.tomato_g, 320.0);
    assert_eq!(r.chili_g, 9.6);
    assert_eq!(r.cook_min, 35.0);
}

#[test]
fn yogurt_warns_about_curdling() {
    let r = plan(&Input { base: "yogurt".into(), servings: 2.0, heat: 2.0, tempering: "mustard_seed".into() }).unwrap();
    assert!(r.warnings.iter().any(|w| w == "yogurt_curdle"));
}

#[test]
fn high_heat_warns_and_scales_chili() {
    let r = plan(&Input { base: "dal".into(), servings: 1.0, heat: 5.0, tempering: "panch_phoron".into() }).unwrap();
    assert_eq!(r.chili_g, 4.0);
    assert!(r.warnings.iter().any(|w| w == "very_hot"));
    assert!(r.warnings.iter().any(|w| w == "dal_foam"));
}

#[test]
fn validation_rejects_bad_input() {
    assert!(plan(&Input { base: "pizza".into(), servings: 1.0, heat: 1.0, tempering: "cumin_seed".into() }).is_err());
    assert!(plan(&Input { base: "dal".into(), servings: 0.0, heat: 1.0, tempering: "cumin_seed".into() }).is_err());
    assert!(plan(&Input { base: "dal".into(), servings: 1.0, heat: 9.0, tempering: "cumin_seed".into() }).is_err());
    assert!(plan(&Input { base: "dal".into(), servings: 1.0, heat: 1.0, tempering: "ketchup".into() }).is_err());
}

#[test]
fn scaling_doubles_totals() {
    let a = plan(&Input { base: "coconut".into(), servings: 2.0, heat: 3.0, tempering: "curry_leaf".into() }).unwrap();
    let b = plan(&Input { base: "coconut".into(), servings: 4.0, heat: 3.0, tempering: "curry_leaf".into() }).unwrap();
    assert_eq!(b.liquid_ml, 2.0 * a.liquid_ml);
    assert_eq!(b.onion_g, 2.0 * a.onion_g);
}

use ara1963::grafico::grafico_svg;
use ara1963::web::{health_json, pagina_html};

#[test]
fn page_is_trilingual() {
    let page = pagina_html();
    for marker in ["\"en\":", "\"pt\":", "\"es\":", "localStorage", "data-lang=\"es\"", "ara1963-lang"] {
        assert!(page.contains(marker), "missing {}", marker);
    }
    // Same number of translated keys in each dictionary block.
    let count = |lang: &str| {
        let start = page.find(&format!("\"{}\":", lang)).unwrap();
        let rest = &page[start..];
        let end = rest.find("}, \"").or_else(|| rest.find("};")).unwrap_or(rest.len());
        rest[..end].matches("\": \"").count()
    };
    assert_eq!(count("en"), count("pt"));
    assert_eq!(count("en"), count("es"));
}

#[test]
fn readmes_link_each_other() {
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(text.contains(link), "{} missing {}", name, link);
        }
    }
}

#[test]
fn grafico_deterministic_and_matches_asset() {
    assert_eq!(grafico_svg(), grafico_svg());
    let asset = std::fs::read_to_string("assets/grafico.svg").unwrap();
    assert_eq!(asset, grafico_svg());
}

#[test]
fn health_json_shape() {
    assert_eq!(health_json(19630), "{\"ok\":true,\"agente\":\"ara1963\",\"porta\":19630}");
}
