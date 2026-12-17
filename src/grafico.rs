//! grafico.svg determinístico: cobertura funcionando por bairro.
use crate::nucleo::Bairro;

pub fn grafico_svg(bairros: &[Bairro]) -> String {
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 460\" font-family=\"sans-serif\">\n");
    s.push_str("<rect width=\"900\" height=\"460\" fill=\"#070b16\"/>\n");
    s.push_str("<text x=\"40\" y=\"48\" font-size=\"24\" font-weight=\"bold\" fill=\"#eef2ff\">ARA 1087 · Public Lighting Atlas</text>\n");
    s.push_str("<text x=\"40\" y=\"76\" font-size=\"14\" fill=\"#9aa7c7\">Working coverage (%) by neighborhood — demo data</text>\n");
    for (i, b) in bairros.iter().enumerate() {
        let y = 110 + i * 54;
        let cov = b.cobertura_pct();
        let cor = if cov >= 95.0 { "#38e1ff" } else if cov >= 85.0 { "#ffb35c" } else { "#ff6b6b" };
        s.push_str(&format!("<text x=\"40\" y=\"{}\" font-size=\"15\" fill=\"#eef2ff\">{}</text>\n", y + 16, b.nome));
        s.push_str(&format!("<rect x=\"250\" y=\"{}\" width=\"520\" height=\"22\" rx=\"11\" fill=\"#ffffff\" opacity=\"0.08\"/>\n", y));
        s.push_str(&format!("<rect x=\"250\" y=\"{}\" width=\"{:.1}\" height=\"22\" rx=\"11\" fill=\"{}\"/>\n", y, 520.0 * cov / 100.0, cor));
        s.push_str(&format!("<text x=\"786\" y=\"{}\" font-size=\"15\" font-weight=\"bold\" fill=\"{}\">{:.1}%</text>\n", y + 16, cor, cov));
    }
    s.push_str("</svg>\n");
    s
}
