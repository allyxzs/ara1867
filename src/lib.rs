//! ARA 1867 Aviation Basics Notebook — core, no external crates.
#[derive(Clone, Debug)]
pub struct Item { pub name: &'static str, pub place: &'static str, pub kind: &'static str,
    pub value: f64, pub aux: f64, pub year: i32 }
#[derive(Clone, Debug)]
pub struct Owned { pub name: String, pub place: String, pub kind: String,
    pub value: f64, pub aux: f64, pub year: i32 }
pub const KIND_KEYS: [&str; 4] = ["narrowbody", "widebody", "regional", "turboprop"];
pub const DATASET: &[Item] = &[
    Item { name: "Airbus A350-900", place: "Europe", kind: "widebody", value: 15000.0, aux: 903.0, year: 2013 },
    Item { name: "Airbus A380", place: "Europe", kind: "widebody", value: 14800.0, aux: 903.0, year: 2005 },
    Item { name: "Boeing 747-8", place: "United States", kind: "widebody", value: 14310.0, aux: 903.0, year: 2010 },
    Item { name: "Boeing 787-9", place: "United States", kind: "widebody", value: 14140.0, aux: 903.0, year: 2013 },
    Item { name: "Boeing 777-300ER", place: "United States", kind: "widebody", value: 13650.0, aux: 892.0, year: 2003 },
    Item { name: "Boeing 737 MAX 8", place: "United States", kind: "narrowbody", value: 6570.0, aux: 839.0, year: 2016 },
    Item { name: "Airbus A320neo", place: "Europe", kind: "narrowbody", value: 6300.0, aux: 833.0, year: 2014 },
    Item { name: "Embraer E195-E2", place: "Brazil", kind: "regional", value: 4815.0, aux: 870.0, year: 2017 },
    Item { name: "ATR 72-600", place: "Europe", kind: "turboprop", value: 1528.0, aux: 510.0, year: 2009 },
    Item { name: "Cessna 172", place: "United States", kind: "turboprop", value: 1289.0, aux: 226.0, year: 1955 },
];
pub fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }
/// Estimated hours for a hop: cruise time plus 0.5 h taxi/climb allowance.
pub fn estimate_hours(distance_km: f64, cruise_kmh: f64) -> f64 {
    if cruise_kmh <= 0.0 { return 0.0 }
    round2(distance_km / cruise_kmh + 0.5)
}
pub fn insight(items: &[Owned]) -> f64 {
    let fastest = items.iter().map(|i| i.aux).fold(0.0_f64, f64::max);
    estimate_hours(3000.0, fastest)
}
pub fn dataset_owned() -> Vec<Owned> {
    DATASET.iter().map(|i| Owned { name: i.name.into(), place: i.place.into(),
        kind: i.kind.into(), value: i.value, aux: i.aux, year: i.year }).collect()
}
pub struct Report { pub items: Vec<Owned>, pub total: f64, pub mean: f64, pub insight: f64 }
pub fn analyze(items: &[Owned], threshold: f64, kind: &str) -> Report {
    let mut out: Vec<Owned> = items.iter()
        .filter(|i| i.value >= threshold && (kind.is_empty() || kind == "all" || i.kind == kind))
        .cloned().collect();
    out.sort_by(|x, y| y.value.partial_cmp(&x.value).unwrap());
    let total: f64 = out.iter().map(|i| i.value).sum();
    Report { mean: if out.is_empty() { 0.0 } else { round2(total / out.len() as f64) },
        total: round2(total), insight: insight(items), items: out }
}
pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
pub fn json_esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
pub fn report_json(rep: &Report) -> String {
    let mut s = format!("{{\"agent\":\"ara1867\",\"name\":\"Aviation Basics Notebook\",\"port\":18670,\"items\":[");
    for (idx, i) in rep.items.iter().enumerate() {
        if idx > 0 { s.push(','); }
        let share = if rep.total > 0.0 { round2(100.0 * i.value / rep.total) } else { 0.0 };
        s += &format!("{{\"name\":\"{}\",\"place\":\"{}\",\"kind\":\"{}\",\"value\":{},\"aux\":{},\"year\":{},\"share_pct\":{}}}",
            json_esc(&i.name), json_esc(&i.place), json_esc(&i.kind), i.value, i.aux, i.year, share);
    }
    let kinds: Vec<String> = KIND_KEYS.iter().map(|k| format!("\"{}\":{}", k,
        rep.items.iter().filter(|i| &i.kind == k).count())).collect();
    s += &format!("],\"summary\":{{\"count\":{},\"total\":{},\"mean\":{},\"top_name\":\"{}\",\"top_value\":{},\"insight\":{},\"kinds\":{{{}}}}}",
        rep.items.len(), rep.total, rep.mean,
        rep.items.first().map(|i| json_esc(&i.name)).unwrap_or_default(),
        rep.items.first().map(|i| i.value).unwrap_or(0.0), rep.insight, kinds.join(","));
    s
}
pub fn demo_json() -> String { report_json(&analyze(&dataset_owned(), 0.0, "all")) }
pub fn chart_svg() -> String {
    let rep = analyze(&dataset_owned(), 0.0, "all");
    let items = &rep.items[..rep.items.len().min(8)];
    let mx = items.iter().map(|i| i.value).fold(0.0_f64, f64::max);
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 980 520\"><rect width=\"980\" height=\"520\" rx=\"24\" fill=\"#0b1220\"/>");
    s += &format!("<text x=\"24\" y=\"42\" fill=\"#ffffff\" font-size=\"24\" font-weight=\"700\">{} — {}</text>",
        esc("Aviation Basics Notebook"), esc("Range (km)"));
    for (idx, i) in items.iter().enumerate() {
        let y = 70 + idx * 52; let w = 520.0 * i.value / mx;
        let name: String = i.name.chars().take(34).collect();
        s += &format!("<text x=\"24\" y=\"{}\" fill=\"#dbe7f5\" font-size=\"15\">{}</text><rect x=\"300\" y=\"{}\" width=\"{:.1}\" height=\"24\" rx=\"8\" fill=\"#7dd3fc\"/><text x=\"{:.1}\" y=\"{}\" fill=\"#38bdf8\" font-size=\"15\">{}</text>",
            y + 18, esc(&name), y, w, 308.0 + w, y + 18, i.value);
    }
    s + "</svg>\n"
}
/// Minimal extraction helpers for the example/POST JSON (std only).
pub fn json_number(src: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let at = src.find(&pat)? + pat.len();
    let rest = src[at..].trim_start_matches(|c| c == ':' || c == ' ' || c == '\t' || c == '\n' || c == '\r');
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+'))
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}
pub fn json_string(src: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let at = src.find(&pat)? + pat.len();
    let rest = src[at..].trim_start_matches(|c| c == ':' || c == ' ' || c == '\t' || c == '\n' || c == '\r');
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new(); let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        if c == '\\' { if let Some(n) = chars.next() { out.push(n); } }
        else if c == '"' { return Some(out); } else { out.push(c); }
    }
    None
}
pub fn parse_items(src: &str) -> Vec<Owned> {
    let mut out = Vec::new();
    for chunk in src.split("\"name\"").skip(1) {
        let seg = format!("{{\"name\"{}", &chunk[..chunk.find('}').unwrap_or(chunk.len())]);
        if let (Some(name), Some(value)) = (json_string(&seg, "name"), json_number(&seg, "value")) {
            out.push(Owned { name, value,
                place: json_string(&seg, "place").unwrap_or_default(),
                kind: json_string(&seg, "kind").unwrap_or_default(),
                aux: json_number(&seg, "aux").unwrap_or(0.0),
                year: json_number(&seg, "year").unwrap_or(0.0) as i32 });
        }
    }
    out
}
