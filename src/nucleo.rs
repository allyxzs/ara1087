//! Núcleo do Atlas de Iluminação Pública: cobertura, densidade e pontos escuros por bairro.

#[derive(Debug, Clone, PartialEq)]
pub struct Bairro {
    pub nome: String,
    pub postes: u32,
    pub funcionando: u32,
    pub pontos_escuros: u32,
    pub km: f64,
}

impl Bairro {
    pub fn cobertura_pct(&self) -> f64 {
        if self.postes == 0 { 0.0 } else { self.funcionando as f64 / self.postes as f64 * 100.0 }
    }
    pub fn densidade_km(&self) -> f64 {
        if self.km <= 0.0 { 0.0 } else { self.postes as f64 / self.km }
    }
    pub fn status(&self) -> &'static str {
        let c = self.cobertura_pct();
        if c >= 95.0 { "good" } else if c >= 85.0 { "watch" } else { "critical" }
    }
}

pub fn demo_bairros() -> Vec<Bairro> {
    vec![
        Bairro { nome: "Centro".into(), postes: 1240, funcionando: 1205, pontos_escuros: 14, km: 38.5 },
        Bairro { nome: "Jardim Aurora".into(), postes: 860, funcionando: 792, pontos_escuros: 31, km: 29.0 },
        Bairro { nome: "Vila Esperança".into(), postes: 640, funcionando: 521, pontos_escuros: 58, km: 24.5 },
        Bairro { nome: "Parque Industrial".into(), postes: 980, funcionando: 955, pontos_escuros: 9, km: 41.0 },
        Bairro { nome: "Alto da Serra".into(), postes: 430, funcionando: 388, pontos_escuros: 22, km: 19.5 },
        Bairro { nome: "Ribeirão".into(), postes: 515, funcionando: 402, pontos_escuros: 47, km: 22.0 }
    ]
}

fn campo_str(obj: &str, campo: &str) -> Option<String> {
    let chave = format!("\"{}\"", campo);
    let i = obj.find(&chave)? + chave.len();
    let resto = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let resto = resto.strip_prefix('"')?;
    let fim = resto.find('"')?;
    Some(resto[..fim].to_string())
}

fn campo_num(obj: &str, campo: &str) -> Option<f64> {
    let chave = format!("\"{}\"", campo);
    let i = obj.find(&chave)? + chave.len();
    let resto = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let fim = resto.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(resto.len());
    resto[..fim].parse().ok()
}

/// Parser mínimo do formato de entrada: array JSON de objetos planos.
pub fn parse_bairros(texto: &str) -> Result<Vec<Bairro>, String> {
    let mut out = Vec::new();
    for parte in texto.split('{').skip(1) {
        let obj = parte.split('}').next().unwrap_or("");
        if !obj.contains("\"name\"") { continue; }
        let nome = campo_str(obj, "name").ok_or("missing name")?;
        let postes = campo_num(obj, "poles").ok_or("missing poles")? as u32;
        let funcionando = campo_num(obj, "working").ok_or("missing working")? as u32;
        let pontos = campo_num(obj, "dark_spots").unwrap_or(0.0) as u32;
        let km = campo_num(obj, "km").unwrap_or(0.0);
        if funcionando > postes {
            return Err(format!("working > poles in {}", nome));
        }
        out.push(Bairro { nome, postes, funcionando, pontos_escuros: pontos, km });
    }
    if out.is_empty() { return Err("no neighborhoods found".into()); }
    Ok(out)
}

fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }

pub fn relatorio_json(bairros: &[Bairro]) -> String {
    let total_postes: u32 = bairros.iter().map(|b| b.postes).sum();
    let total_func: u32 = bairros.iter().map(|b| b.funcionando).sum();
    let total_escuros: u32 = bairros.iter().map(|b| b.pontos_escuros).sum();
    let cobertura = if total_postes == 0 { 0.0 } else { total_func as f64 / total_postes as f64 * 100.0 };
    let mais_escuro = bairros.iter().max_by_key(|b| b.pontos_escuros)
        .map(|b| b.nome.clone()).unwrap_or_default();
    let itens: Vec<String> = bairros.iter().map(|b| format!(
        "{{\"name\":\"{}\",\"poles\":{},\"working\":{},\"dark_spots\":{},\"km\":{},\"coverage_pct\":{:.2},\"density_per_km\":{:.2},\"status\":\"{}\"}}",
        esc(&b.nome), b.postes, b.funcionando, b.pontos_escuros, b.km,
        b.cobertura_pct(), b.densidade_km(), b.status())).collect();
    format!(
        "{{\"agent\":\"ara1087\",\"reference_date\":\"2026-12-17\",\"neighborhoods\":[{}],\"summary\":{{\"neighborhoods\":{},\"poles\":{},\"working\":{},\"coverage_pct\":{:.2},\"dark_spots\":{},\"darkest\":\"{}\"}}}}",
        itens.join(","), bairros.len(), total_postes, total_func, cobertura, total_escuros, esc(&mais_escuro))
}
