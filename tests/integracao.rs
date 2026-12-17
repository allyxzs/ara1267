use ara1267::grafico::grafico_svg;
use ara1267::json::parse_teams;
use ara1267::nucleo::{analyze, demo, Team};
use ara1267::web::PAGINA;

#[test]
fn demo_numbers() {
    let s = demo();
    assert_eq!(s.people, 43);
    assert_eq!(s.overall_pct, 85.3);
    assert_eq!(s.on_track, 2);
    assert_eq!(s.best, "Charlie");
    assert_eq!(s.items[3].status, "behind");
}
#[test]
fn invalid_team_fails() {
    assert!(analyze(&[]).is_err());
    assert!(analyze(&[Team { name: "X".into(), members: 0, goal: 10.0, done: 1.0 }]).is_err());
    assert!(analyze(&[Team { name: "X".into(), members: 1, goal: 0.0, done: 1.0 }]).is_err());
}
#[test]
fn parse_example_json() {
    let teams = parse_teams(r#"{"teams":[{"name":"A","members":3,"goal":10,"done":9}]}"#).unwrap();
    assert_eq!(teams.len(), 1);
    assert_eq!(analyze(&teams).unwrap().overall_pct, 90.0);
}
#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Charlie"));
}
#[test]
fn trilingual_page_and_readmes() {
    for k in ["k_title", "k_sub", "k_hero", "k_kpi1", "k_kpi2", "k_kpi3", "k_action", "k_ok", "k_err", "k_note", "k_members", "k_goal", "k_done"] {
        assert_eq!(PAGINA.matches(&format!("{}: ", k)).count(), 3, "key {}", k);
    }
    for frag in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1267-lang"] {
        assert!(PAGINA.contains(frag), "{}", frag);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let raw = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(raw.contains(link), "{} missing {}", f, link);
        }
    }
}
