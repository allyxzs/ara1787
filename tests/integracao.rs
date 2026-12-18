use ara1787::grafico::grafico_svg;
use ara1787::nucleo::{compute, demo_input, parse_input};
use ara1787::web::{handle, PAGE};
#[test]
fn demo_values() {
    let r = compute(demo_input()).unwrap();
    assert_eq!(r.occupancy_pct, 86.0);
    assert_eq!(r.empty_seats, 12423.0);
    assert_eq!(r.age_years, 5.0);
    assert_eq!(r.pitch_area, 7140.0);
    assert_eq!(r.capacity_k, 89.0);
}
#[test]
fn validation_and_parse() {
    let mut v = demo_input(); v.attendance = v.capacity + 1.0;
    assert!(compute(v).is_err());
    let p = parse_input("{\"capacity\": 50000, \"attendance\": 25000}");
    assert_eq!(compute(p).unwrap().occupancy_pct, 50.0);
}
#[test]
fn grafico_matches_asset() {
    let asset = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg")).unwrap();
    assert_eq!(asset, grafico_svg());
}
#[test]
fn trilingual_page() {
    for token in ["\"en\":", "\"pt\":", "\"es\":", "localStorage", "ara1787-lang", "data-lang=\"pt\""] {
        assert!(PAGE.contains(token), "missing {}", token);
    }
    // same number of i18n keys per language block (count of title keys == 3)
    assert_eq!(PAGE.matches("\"title\":").count(), 3);
}
#[test]
fn api_routes() {
    let (code, _, body) = handle("GET", "/api/health", "");
    assert_eq!(code, 200); assert!(body.contains("\"porta\":17870"));
    assert_eq!(handle("GET", "/api/demo", "").0, 200);
    assert_eq!(handle("POST", "/api/atlas", "{}").0, 200);
    assert_eq!(handle("GET", "/nope", "").0, 404);
}
#[test]
fn readmes_link_each_other() {
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), name)).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] { assert!(text.contains(other)); }
    }
}
