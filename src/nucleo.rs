//! Team numbers and goal attainment (ARA 1267 Team Dashboard).
#[derive(Debug, Clone, PartialEq)]
pub struct Team {
    pub name: String,
    pub members: u32,
    pub goal: f64,
    pub done: f64,
}
#[derive(Debug, Clone)]
pub struct Scored {
    pub team: Team,
    pub attainment_pct: f64,
    pub status: &'static str, // exceeded | on_track | attention | behind
}
#[derive(Debug, Clone)]
pub struct Summary {
    pub teams: usize,
    pub people: u32,
    pub total_goal: f64,
    pub total_done: f64,
    pub overall_pct: f64,
    pub on_track: usize,
    pub best: String,
    pub items: Vec<Scored>,
}
fn r1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }

pub fn analyze(teams: &[Team]) -> Result<Summary, String> {
    if teams.is_empty() {
        return Err("no teams".into());
    }
    let mut items = Vec::new();
    let (mut people, mut tg, mut td, mut on_track) = (0u32, 0.0, 0.0, 0usize);
    for t in teams {
        if t.name.is_empty() || t.members == 0 || t.goal <= 0.0 || t.done < 0.0 {
            return Err(format!("invalid team {}", t.name));
        }
        let pct = t.done / t.goal * 100.0;
        let status = if pct >= 100.0 { "exceeded" } else if pct >= 80.0 { "on_track" }
            else if pct >= 50.0 { "attention" } else { "behind" };
        if pct >= 80.0 { on_track += 1; }
        people += t.members; tg += t.goal; td += t.done;
        items.push(Scored { team: t.clone(), attainment_pct: r1(pct), status });
    }
    let best = items.iter().max_by(|x, y| x.attainment_pct.partial_cmp(&y.attainment_pct).unwrap())
        .map(|s| s.team.name.clone()).unwrap_or_default();
    Ok(Summary { teams: teams.len(), people, total_goal: tg, total_done: td,
        overall_pct: r1(td / tg * 100.0), on_track, best, items })
}

pub fn demo_teams() -> Vec<Team> {
    vec![
        Team { name: "Alpha".into(), members: 12, goal: 120.0, done: 114.0 },
        Team { name: "Bravo".into(), members: 9, goal: 90.0, done: 63.0 },
        Team { name: "Charlie".into(), members: 15, goal: 150.0, done: 162.0 },
        Team { name: "Delta".into(), members: 7, goal: 70.0, done: 28.0 },
    ]
}
pub fn demo() -> Summary { analyze(&demo_teams()).expect("demo is valid") }

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.items.iter().map(|i| format!(
        "{{\"label\":\"{}\",\"members\":{},\"goal\":{},\"done\":{},\"pct\":{:.1},\"status\":\"{}\"}}",
        crate::json::escape(&i.team.name), i.team.members, i.team.goal, i.team.done,
        i.attainment_pct, i.status)).collect();
    format!("{{\"teams\":{},\"people\":{},\"overall_pct\":{:.1},\"on_track\":{},\"best\":\"{}\",\"items\":[{}]}}",
        s.teams, s.people, s.overall_pct, s.on_track, crate::json::escape(&s.best), items.join(","))
}
pub fn demo_json() -> String {
    let s = demo();
    format!("{{\"kpis\":[\"{}\",\"{:.1}%\",\"{} / {}\"],\"summary\":{},\"items\":{} }}",
        s.people, s.overall_pct, s.on_track, s.teams, summary_json(&s),
        // items duplicated at top level for the page
        {
            let items: Vec<String> = s.items.iter().map(|i| format!(
                "{{\"label\":\"{}\",\"members\":{},\"goal\":{},\"done\":{},\"pct\":{:.1} }}",
                crate::json::escape(&i.team.name), i.team.members, i.team.goal, i.team.done, i.attainment_pct)).collect();
            format!("[{}]", items.join(","))
        })
}
