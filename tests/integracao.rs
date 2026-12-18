use ara1867::{analyze, chart_svg, dataset_owned, demo_json, estimate_hours, parse_items};
#[test]
fn demo_sorted_complete() {
    let rep = analyze(&dataset_owned(), 0.0, "all");
    assert_eq!(rep.items.len(), 10);
    assert!(rep.items.windows(2).all(|w| w[0].value >= w[1].value));
}
#[test]
fn filter_threshold_and_kind() {
    let rep = analyze(&dataset_owned(), 6000.0, "all");
    assert!(rep.items.iter().all(|i| i.value >= 6000.0));
    let k = analyze(&dataset_owned(), 0.0, "narrowbody");
    assert!(!k.items.is_empty() && k.items.iter().all(|i| i.kind == "narrowbody"));
}
#[test]
fn insight_and_estimate() {
    let rep = analyze(&dataset_owned(), 0.0, "all");
    assert!((rep.insight - 3.82).abs() < 0.011);
    assert!((estimate_hours(903.0, 903.0) - 1.5).abs() < 0.001);
    assert_eq!(estimate_hours(100.0, 0.0), 0.0);
}
#[test]
fn empty_filter_and_json() {
    assert_eq!(analyze(&dataset_owned(), 1e9, "all").items.len(), 0);
    let j = demo_json();
    assert!(j.contains("\"agent\":\"ara1867\"") && j.contains("\"summary\""));
}
#[test]
fn chart_matches_file() {
    assert_eq!(chart_svg(), chart_svg());
    let on_disk = std::fs::read_to_string("assets/grafico.svg").unwrap();
    assert_eq!(on_disk, chart_svg());
}
#[test]
fn parse_example_items() {
    let src = std::fs::read_to_string("exemplo/dados.json").unwrap();
    assert_eq!(parse_items(&src).len(), 3);
}
#[test]
fn i18n_page_and_readmes() {
    let page = std::fs::read_to_string("src/web.rs").unwrap();
    for s in ["\\\"en\\\":", "\\\"pt\\\":", "\\\"es\\\":", "localStorage"] {
        assert!(page.contains(s), "missing {}", s);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(t.contains(link), "{} missing {}", f, link);
        }
    }
}
