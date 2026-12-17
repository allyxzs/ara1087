use std::collections::BTreeSet;

use ara1087::grafico::grafico_svg;
use ara1087::nucleo::{demo_bairros, parse_bairros, relatorio_json, Bairro};
use ara1087::web::{handle, PAGINA};

#[test]
fn cobertura_e_status() {
    let b = Bairro { nome: "X".into(), postes: 200, funcionando: 190, pontos_escuros: 3, km: 10.0 };
    assert!((b.cobertura_pct() - 95.0).abs() < 1e-9);
    assert_eq!(b.status(), "good");
    assert!((b.densidade_km() - 20.0).abs() < 1e-9);
    let c = Bairro { nome: "Y".into(), postes: 100, funcionando: 70, pontos_escuros: 9, km: 5.0 };
    assert_eq!(c.status(), "critical");
}

#[test]
fn demo_e_parse_exemplo() {
    let demo = demo_bairros();
    assert_eq!(demo.len(), 6);
    let json = relatorio_json(&demo);
    assert!(json.contains("\"darkest\":\"Vila Esperança\""));
    let caminho = concat!(env!("CARGO_MANIFEST_DIR"), "/exemplo/bairros.json");
    let texto = std::fs::read_to_string(caminho).unwrap();
    assert_eq!(parse_bairros(&texto).unwrap().len(), 6);
    assert!(parse_bairros("[]").is_err());
    assert!(parse_bairros("[{\"name\":\"A\",\"poles\":10,\"working\":11}]").is_err());
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(&demo_bairros()), grafico_svg(&demo_bairros()));
    assert!(grafico_svg(&demo_bairros()).contains("#38e1ff"));
}

#[test]
fn health_e_pagina() {
    let r = handle("GET /api/health HTTP/1.1\r\n\r\n");
    assert!(r.contains("\"ok\":true") && r.contains("10870"));
    assert!(handle("GET / HTTP/1.1\r\n\r\n").contains("data-lang=\"es\""));
    assert!(handle("POST /api/atlas HTTP/1.1\r\n\r\n[{\"name\":\"A\",\"poles\":10,\"working\":9,\"dark_spots\":1,\"km\":2}]")
        .contains("coverage_pct"));
}

fn chaves(bloco: &str) -> BTreeSet<String> {
    bloco.lines().filter_map(|l| {
        let l = l.trim();
        if l.starts_with('"') {
            l[1..].find('"').map(|i| l[1..1 + i].to_string())
        } else { None }
    }).collect()
}

#[test]
fn trilinguem_chaves_iguais_e_readmes() {
    let en = PAGINA.split("\"en\": {").nth(1).unwrap().split("\n \"pt\":").next().unwrap();
    let pt = PAGINA.split("\"pt\": {").nth(1).unwrap().split("\n \"es\":").next().unwrap();
    let es = PAGINA.split("\"es\": {").nth(1).unwrap().split("\n};").next().unwrap();
    assert_eq!(chaves(en), chaves(pt));
    assert_eq!(chaves(en), chaves(es));
    assert!(chaves(en).len() >= 20);
    assert!(PAGINA.contains("localStorage") && PAGINA.contains("ara1087-lang"));
    let raiz = env!("CARGO_MANIFEST_DIR");
    let readme = std::fs::read_to_string(format!("{}/README.md", raiz)).unwrap();
    assert!(readme.contains("README.pt-BR.md") && readme.contains("README.es.md"));
    assert!(std::path::Path::new(&format!("{}/README.pt-BR.md", raiz)).exists());
    assert!(std::path::Path::new(&format!("{}/README.es.md", raiz)).exists());
}
