//! Stadium and Arena Atlas core: capacity, occupancy, age, pitch footprint.
#[derive(Clone, Copy, Debug)]
pub struct Input { pub capacity: f64, pub attendance: f64, pub opened: f64, pub pitch_length: f64, pub pitch_width: f64 }
#[derive(Clone, Copy, Debug)]
pub struct Report { pub occupancy_pct: f64, pub empty_seats: f64, pub age_years: f64, pub pitch_area: f64, pub capacity_k: f64 }
pub const CHART: [(&str, f64); 5] = [("Maracanã",78838.0),("Azteca",83264.0),("Lusail",88966.0),("Wembley",90000.0),("Camp Nou",99354.0)];
pub fn demo_input() -> Input { Input { capacity: 88966.0, attendance: 76543.0, opened: 2021.0, pitch_length: 105.0, pitch_width: 68.0 } }
fn r1(x: f64) -> f64 { (x * 10.0).round() / 10.0 }
pub fn compute(v: Input) -> Result<Report, String> {
    if v.capacity <= 0.0 { return Err("capacity must be > 0".into()); }
    if v.attendance < 0.0 || v.attendance > v.capacity { return Err("attendance must be 0..=capacity".into()); }
    if !(1800.0..=2026.0).contains(&v.opened) { return Err("opened must be 1800..=2026".into()); }
    if v.pitch_length <= 0.0 || v.pitch_width <= 0.0 { return Err("pitch dimensions must be > 0".into()); }
    Ok(Report { occupancy_pct: r1(100.0 * v.attendance / v.capacity), empty_seats: v.capacity - v.attendance,
        age_years: 2026.0 - v.opened, pitch_area: v.pitch_length * v.pitch_width, capacity_k: r1(v.capacity / 1000.0) })
}
pub fn num(body: &str, key: &str, fallback: f64) -> f64 {
    let pat = format!("\"{}\"", key);
    if let Some(i) = body.find(&pat) {
        let rest = &body[i + pat.len()..];
        if let Some(c) = rest.find(':') {
            let tail: String = rest[c + 1..].chars().skip_while(|ch| ch.is_whitespace())
                .take_while(|ch| ch.is_ascii_digit() || *ch == '.' || *ch == '-').collect();
            if let Ok(x) = tail.parse() { return x; }
        }
    }
    fallback
}
pub fn parse_input(body: &str) -> Input {
    let d = demo_input();
    Input { capacity: num(body, "capacity", d.capacity), attendance: num(body, "attendance", d.attendance),
        opened: num(body, "opened", d.opened), pitch_length: num(body, "pitch_length", d.pitch_length),
        pitch_width: num(body, "pitch_width", d.pitch_width) }
}
pub fn report_json(r: &Report) -> String {
    format!("{{\"occupancy_pct\":{},\"empty_seats\":{},\"age_years\":{},\"pitch_area\":{},\"capacity_k\":{}}}",
        r.occupancy_pct, r.empty_seats, r.age_years, r.pitch_area, r.capacity_k)
}
pub fn demo_json() -> String { report_json(&compute(demo_input()).unwrap()) }
