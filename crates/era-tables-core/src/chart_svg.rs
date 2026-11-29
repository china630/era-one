//! Deterministic SVG chart renderer (Paper-05 floor). Not Excel DrawingML.

use crate::model::ChartSpec;

const W: f64 = 400.0;
const H: f64 = 240.0;
const PAD_L: f64 = 52.0;
const PAD_R: f64 = 16.0;
const PAD_T: f64 = 28.0;
const PAD_B: f64 = 44.0;

const COLOR_BAR: &str = "#3a6ea5";
const COLOR_BAR_ALT: &str = "#9ec5e8";
const COLOR_LINE: &str = "#c45c5c";
const COLOR_AXIS: &str = "#c5cad3";
const COLOR_TEXT: &str = "#5c6770";
const PIE_COLORS: [&str; 6] = [
    "#3a6ea5", "#6ba368", "#c45c5c", "#e8a838", "#8b6bb8", "#4aabb8",
];

/// Render a chart as deterministic SVG from spec + resolved `(label, value)` pairs.
pub fn chart_to_svg(spec: &ChartSpec, values: &[(String, f64)]) -> String {
    if values.is_empty() {
        return empty_chart_svg(spec);
    }
    match spec.chart_type.to_lowercase().as_str() {
        "line" => line_svg(spec, values),
        "pie" => pie_svg(spec, values),
        "combo" => combo_svg(spec, values),
        _ => bar_svg(spec, values),
    }
}

fn plot_w() -> f64 {
    W - PAD_L - PAD_R
}

fn plot_h() -> f64 {
    H - PAD_T - PAD_B
}

fn fmt1(v: f64) -> String {
    format!("{:.1}", v)
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn legend_names(spec: &ChartSpec) -> Vec<String> {
    if !spec.series.is_empty() {
        return spec
            .series
            .iter()
            .map(|s| {
                if s.name.is_empty() {
                    s.range.clone()
                } else {
                    s.name.clone()
                }
            })
            .collect();
    }
    if !spec.title.is_empty() {
        return vec![spec.title.clone()];
    }
    vec!["Values".into()]
}

fn legend_block(spec: &ChartSpec, colors: &[&str]) -> String {
    if !spec.legend {
        return String::new();
    }
    let names = legend_names(spec);
    let mut out = String::from(r#"<g class="era-chart-legend">"#);
    let mut x = PAD_L;
    let y = 12.0;
    for (i, name) in names.iter().enumerate() {
        let color = colors.get(i).copied().unwrap_or(COLOR_BAR);
        out.push_str(&format!(
            r#"<rect x="{x:.1}" y="{y:.1}" width="10" height="10" fill="{color}"/>"#,
            x = x,
            y = y - 8.0
        ));
        out.push_str(&format!(
            r#"<text x="{x:.1}" y="{y:.1}" font-size="10" fill="{COLOR_TEXT}">{label}</text>"#,
            x = x + 14.0,
            y = y,
            label = xml_escape(name)
        ));
        x += 14.0 + (name.len() as f64 * 5.5).max(36.0);
    }
    out.push_str("</g>");
    out
}

fn title_block(spec: &ChartSpec) -> String {
    if spec.title.is_empty() {
        return String::new();
    }
    format!(
        r#"<text x="{cx:.1}" y="18" text-anchor="middle" font-size="12" font-weight="bold" fill="{COLOR_TEXT}">{title}</text>"#,
        cx = W / 2.0,
        title = xml_escape(&spec.title)
    )
}

fn axis_labels(spec: &ChartSpec) -> String {
    let mut out = String::new();
    if !spec.x_label.is_empty() {
        out.push_str(&format!(
            r#"<text x="{cx:.1}" y="{y:.1}" text-anchor="middle" font-size="10" fill="{COLOR_TEXT}">{label}</text>"#,
            cx = PAD_L + plot_w() / 2.0,
            y = H - 6.0,
            label = xml_escape(&spec.x_label)
        ));
    }
    if !spec.y_label.is_empty() {
        out.push_str(&format!(
            r#"<text x="10" y="{cy:.1}" font-size="10" fill="{COLOR_TEXT}" transform="rotate(-90 10 {cy:.1})">{label}</text>"#,
            cy = PAD_T + plot_h() / 2.0,
            label = xml_escape(&spec.y_label)
        ));
    }
    out
}

fn axis_frame(min_v: f64, max_v: f64) -> String {
    let x0 = PAD_L;
    let y0 = PAD_T;
    let x1 = W - PAD_R;
    let y1 = PAD_T + plot_h();
    format!(
        r#"<line x1="{x0:.1}" y1="{y1:.1}" x2="{x1:.1}" y2="{y1:.1}" stroke="{COLOR_AXIS}" stroke-width="1"/>"#,
    ) + &format!(
        r#"<line x1="{x0:.1}" y1="{y0:.1}" x2="{x0:.1}" y2="{y1:.1}" stroke="{COLOR_AXIS}" stroke-width="1"/>"#,
    ) + &format!(
        r#"<text x="4" y="{y:.1}" font-size="10" fill="{COLOR_TEXT}">{max}</text>"#,
        y = y0 + 10.0,
        max = fmt1(max_v)
    ) + &format!(
        r#"<text x="4" y="{y:.1}" font-size="10" fill="{COLOR_TEXT}">{min}</text>"#,
        y = y1,
        min = fmt1(min_v)
    )
}

fn value_span(values: &[(String, f64)]) -> (f64, f64, f64) {
    let max = values.iter().map(|(_, v)| *v).fold(0.0_f64, f64::max).max(1.0);
    let min = values.iter().map(|(_, v)| *v).fold(0.0_f64, f64::min).min(0.0);
    let span = (max - min).max(1e-9);
    (min, max, span)
}

fn bar_svg(spec: &ChartSpec, values: &[(String, f64)]) -> String {
    let (min, max, span) = value_span(values);
    let n = values.len();
    let bar_w = ((plot_w() / n as f64) - 2.0).max(4.0);
    let mut body = axis_frame(min, max);
    for (i, (_label, v)) in values.iter().enumerate() {
        let bh = ((v - min) / span * plot_h()).round();
        let x = PAD_L + i as f64 * (bar_w + 2.0) + 1.0;
        let y = PAD_T + plot_h() - bh;
        body.push_str(&format!(
            r#"<rect x="{x:.1}" y="{y:.1}" width="{bar_w:.1}" height="{h:.1}" fill="{COLOR_BAR}"/>"#,
            h = bh.max(1.0)
        ));
    }
    wrap_svg(spec, &body, &[COLOR_BAR])
}

fn line_svg(spec: &ChartSpec, values: &[(String, f64)]) -> String {
    let (min, max, span) = value_span(values);
    let n = values.len();
    let mut pts = String::new();
    for (i, (_, v)) in values.iter().enumerate() {
        let x = if n <= 1 {
            PAD_L + plot_w() / 2.0
        } else {
            PAD_L + (i as f64 * plot_w()) / (n as f64 - 1.0)
        };
        let y = PAD_T + plot_h() - ((v - min) / span * plot_h());
        if !pts.is_empty() {
            pts.push(' ');
        }
        pts.push_str(&format!("{:.1},{:.1}", x, y));
    }
    let mut body = axis_frame(min, max);
    body.push_str(&format!(
        r#"<polyline fill="none" stroke="{COLOR_LINE}" stroke-width="2" points="{pts}"/>"#
    ));
    for (i, (_, v)) in values.iter().enumerate() {
        let x = if n <= 1 {
            PAD_L + plot_w() / 2.0
        } else {
            PAD_L + (i as f64 * plot_w()) / (n as f64 - 1.0)
        };
        let y = PAD_T + plot_h() - ((v - min) / span * plot_h());
        body.push_str(&format!(
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="2.5" fill="{COLOR_LINE}"/>"#
        ));
    }
    wrap_svg(spec, &body, &[COLOR_LINE])
}

fn combo_svg(spec: &ChartSpec, values: &[(String, f64)]) -> String {
    let (min, max, span) = value_span(values);
    let n = values.len();
    let bar_w = ((plot_w() / n as f64) - 2.0).max(4.0);
    let mut body = axis_frame(min, max);
    for (i, (_, v)) in values.iter().enumerate() {
        let bh = ((v - min) / span * plot_h()).round();
        let x = PAD_L + i as f64 * (bar_w + 2.0) + 1.0;
        let y = PAD_T + plot_h() - bh;
        body.push_str(&format!(
            r#"<rect x="{x:.1}" y="{y:.1}" width="{bar_w:.1}" height="{h:.1}" fill="{COLOR_BAR_ALT}" opacity="0.85"/>"#,
            h = bh.max(1.0)
        ));
    }
    let mut pts = String::new();
    for (i, (_, v)) in values.iter().enumerate() {
        let x = if n <= 1 {
            PAD_L + plot_w() / 2.0
        } else {
            PAD_L + (i as f64 * plot_w()) / (n as f64 - 1.0)
        };
        let y = PAD_T + plot_h() - ((v - min) / span * plot_h());
        if !pts.is_empty() {
            pts.push(' ');
        }
        pts.push_str(&format!("{:.1},{:.1}", x, y));
    }
    body.push_str(&format!(
        r#"<polyline fill="none" stroke="{COLOR_LINE}" stroke-width="2" points="{pts}"/>"#
    ));
    wrap_svg(spec, &body, &[COLOR_BAR_ALT, COLOR_LINE])
}

fn pie_svg(spec: &ChartSpec, values: &[(String, f64)]) -> String {
    let total: f64 = values.iter().map(|(_, v)| v.abs()).sum();
    let total = if total <= 0.0 { 1.0 } else { total };
    let cx = PAD_L + plot_w() / 2.0;
    let cy = PAD_T + plot_h() / 2.0;
    let r = plot_h().min(plot_w()) / 2.0 - 8.0;
    let mut angle = -90.0_f64;
    let mut body = String::new();
    let mut colors: Vec<&str> = Vec::new();
    for (i, (_label, v)) in values.iter().enumerate() {
        let frac = v.abs() / total;
        let sweep = frac * 360.0;
        let color = PIE_COLORS[i % PIE_COLORS.len()];
        colors.push(color);
        if sweep >= 359.9 {
            body.push_str(&format!(
                r#"<circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{color}"/>"#
            ));
            break;
        }
        let a0 = angle.to_radians();
        let a1 = (angle + sweep).to_radians();
        let x0 = cx + r * a0.cos();
        let y0 = cy + r * a0.sin();
        let x1 = cx + r * a1.cos();
        let y1 = cy + r * a1.sin();
        let large = if sweep > 180.0 { 1 } else { 0 };
        body.push_str(&format!(
            r#"<path d="M {cx:.1} {cy:.1} L {x0:.1} {y0:.1} A {r:.1} {r:.1} 0 {large} 1 {x1:.1} {y1:.1} Z" fill="{color}"/>"#
        ));
        angle += sweep;
    }
    wrap_svg(spec, &body, &colors)
}

fn empty_chart_svg(spec: &ChartSpec) -> String {
    let hint = format!(
        r#"<text x="{cx:.1}" y="{cy:.1}" text-anchor="middle" font-size="11" fill="{COLOR_TEXT}">No data</text>"#,
        cx = W / 2.0,
        cy = H / 2.0
    );
    wrap_svg(spec, &hint, &[COLOR_BAR])
}

fn wrap_svg(spec: &ChartSpec, body: &str, legend_colors: &[&str]) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{W:.0}" height="{H:.0}" viewBox="0 0 {W:.0} {H:.0}" class="era-chart-svg">{title}{legend}{body}{axis_labels}</svg>"#,
        title = title_block(spec),
        legend = legend_block(spec, legend_colors),
        axis_labels = axis_labels(spec),
        body = body
    )
}

#[cfg(test)]
mod chart_svg_tests {
    use super::*;
    use crate::model::{ChartSeries, ChartSpec};

    fn sample_spec(chart_type: &str) -> ChartSpec {
        ChartSpec {
            chart_type: chart_type.into(),
            range: "A1:A3".into(),
            title: "Budget".into(),
            series: vec![],
            legend: true,
            x_label: "Month".into(),
            y_label: "Amount".into(),
        }
    }

    fn sample_values() -> Vec<(String, f64)> {
        vec![
            ("Jan".into(), 10.0),
            ("Feb".into(), 25.0),
            ("Mar".into(), 15.0),
        ]
    }

    fn update_golden() -> bool {
        std::env::var("ERA_UPDATE_GOLDEN")
            .ok()
            .as_deref()
            .map(|v| v == "1")
            .unwrap_or(false)
            || std::env::var("UPDATE_GOLDEN")
                .ok()
                .as_deref()
                .map(|v| v == "1")
                .unwrap_or(false)
    }

    #[test]
    fn chart_bar_golden_svg() {
        let spec = sample_spec("bar");
        let got = chart_to_svg(&spec, &sample_values());
        assert!(got.starts_with("<svg"));
        assert!(got.contains("era-chart-legend"));
        assert!(got.contains("Budget"));
        assert!(got.contains("Month"));
        assert!(got.contains("Amount"));

        let golden_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("testdata/chart_bar.golden.svg");
        if update_golden() {
            std::fs::create_dir_all(golden_path.parent().unwrap()).ok();
            std::fs::write(&golden_path, &got).unwrap();
        }
        assert!(golden_path.exists(), "missing golden; ERA_UPDATE_GOLDEN=1");
        let want = std::fs::read_to_string(&golden_path)
            .unwrap()
            .replace("\r\n", "\n");
        assert_eq!(got, want, "golden mismatch; ERA_UPDATE_GOLDEN=1 to refresh");
    }

    #[test]
    fn chart_types_deterministic() {
        let values = sample_values();
        for ty in ["bar", "line", "pie", "combo"] {
            let spec = sample_spec(ty);
            let a = chart_to_svg(&spec, &values);
            let b = chart_to_svg(&spec, &values);
            assert_eq!(a, b, "{ty} must be deterministic");
            assert!(a.contains("<svg"));
        }
    }

    #[test]
    fn chart_legend_off_and_series_names() {
        let spec = ChartSpec {
            chart_type: "bar".into(),
            range: "A1:A3".into(),
            title: String::new(),
            series: vec![ChartSeries {
                name: "Revenue".into(),
                range: "B1:B3".into(),
            }],
            legend: false,
            x_label: String::new(),
            y_label: String::new(),
        };
        let svg = chart_to_svg(&spec, &sample_values());
        assert!(!svg.contains("era-chart-legend"));
    }
}
