use crate::nucleo::demo;

/// Deterministic SVG: goal attainment per team.
pub fn grafico_svg() -> String {
    let s = demo();
    let mut out = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"880\" height=\"400\" viewBox=\"0 0 880 400\">\n");
    out.push_str("<rect width=\"880\" height=\"400\" fill=\"#171204\"/>\n");
    out.push_str("<text x=\"40\" y=\"48\" font-family=\"sans-serif\" font-size=\"26\" fill=\"#f1f5f9\">ARA 1267 — goal attainment by team</text>\n");
    for (i, it) in s.items.iter().enumerate() {
        let y = 88 + i * 72;
        let w = (500.0 * it.attainment_pct.min(100.0) / 100.0) as i64;
        out.push_str(&format!("<text x=\"40\" y=\"{}\" font-family=\"sans-serif\" font-size=\"18\" fill=\"#cbd5e1\">{}</text>\n", y + 22, it.team.name));
        out.push_str(&format!("<rect x=\"220\" y=\"{}\" width=\"{}\" height=\"30\" rx=\"15\" fill=\"#facc15\"/>\n", y, w));
        out.push_str(&format!("<text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"18\" fill=\"#f1f5f9\">{:.1}%</text>\n", 232 + w, y + 22, it.attainment_pct));
    }
    out.push_str("</svg>\n");
    out
}
