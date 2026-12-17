//! Minimal JSON helpers (std only): string escape + team extraction.
use crate::nucleo::Team;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn str_field(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = &obj[i..];
    let start = rest.find('"')? + 1;
    let end = rest[start..].find('"')? + start;
    Some(rest[start..end].to_string())
}
fn num_field(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start_matches(|c| c == ':' || c == ' ' || c == '\t');
    let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-').collect();
    num.parse().ok()
}

/// Parse {"teams":[{"name":..,"members":..,"goal":..,"done":..}, ...]}
pub fn parse_teams(body: &str) -> Result<Vec<Team>, String> {
    let mut teams = Vec::new();
    for chunk in body.split('{').skip(1) {
        if let Some(name) = str_field(chunk, "name") {
            let members = num_field(chunk, "members").ok_or("missing members")? as u32;
            let goal = num_field(chunk, "goal").ok_or("missing goal")?;
            let done = num_field(chunk, "done").ok_or("missing done")?;
            teams.push(Team { name, members, goal, done });
        }
    }
    if teams.is_empty() { Err("no teams found".into()) } else { Ok(teams) }
}
