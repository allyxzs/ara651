use ara651::{grafico, nucleo, web};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

#[test]
fn sha256_vetor_conhecido() {
    assert_eq!(
        nucleo::sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        nucleo::sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn json_aninhado_achata() {
    let fonte = nucleo::ler_fonte(
        "x.json",
        r#"[{"nome":"Ana","endereco":{"cidade":"Curitiba"},"tags":["a","b"]}]"#,
    )
    .unwrap();
    assert_eq!(fonte.registros.len(), 1);
    assert!(fonte.colunas.contains(&"endereco.cidade".to_string()));
    let csv = nucleo::exportar_csv(&fonte);
    assert!(csv.contains("Curitiba"));
    assert!(csv.contains("\"a, b\""));
}

#[test]
fn json_embrulhado_em_chave() {
    let fonte = nucleo::ler_fonte("x.json", r#"{"data":[{"a":1},{"a":2}]}"#).unwrap();
    assert_eq!(fonte.registros.len(), 2);
}

#[test]
fn csv_ponto_e_virgula_e_aspas() {
    let fonte = nucleo::ler_fonte("x.csv", "nome;item\nAna;\"Livro, capa dura\"\n").unwrap();
    assert_eq!(fonte.registros.len(), 1);
    assert_eq!(fonte.registros[0][1].1, "Livro, capa dura");
}

#[test]
fn csv_aspas_sem_fechamento_falha() {
    assert!(nucleo::ler_fonte("x.csv", "a;b\n\"x;y\n").is_err());
}

#[test]
fn xml_atributos_entidades_e_repetidos() {
    let fonte = nucleo::ler_fonte(
        "x.xml",
        "<notas><nota id=\"n1\"><titulo>A &amp; B</titulo><tag>x</tag><tag>y</tag></nota></notas>",
    )
    .unwrap();
    assert_eq!(fonte.registros.len(), 1);
    let md = nucleo::exportar_markdown(&fonte);
    assert!(md.contains("A & B"));
    assert!(md.contains("@id"));
    assert!(md.contains("tag.0"));
    assert!(md.contains("tag.1"));
}

#[test]
fn xml_fechamento_errado_falha() {
    assert!(nucleo::ler_fonte("x.xml", "<a><b></a></b>").is_err());
}

#[test]
fn detectar_formato_por_conteudo() {
    assert_eq!(nucleo::detectar_formato("sem-extensao", "  [1]"), "json");
    assert_eq!(nucleo::detectar_formato("sem-extensao", "<a/>"), "xml");
    assert_eq!(nucleo::detectar_formato("sem-extensao", "a;b"), "csv");
}

#[test]
fn converter_para_os_tres_formatos() {
    let csv = "nome;cidade\nAna;Curitiba\n";
    assert!(nucleo::converter("x.csv", csv, "json").unwrap().contains("Curitiba"));
    assert!(nucleo::converter("x.csv", csv, "csv").unwrap().starts_with("nome,cidade"));
    assert!(nucleo::converter("x.csv", csv, "md").unwrap().starts_with("| nome | cidade |"));
    assert!(nucleo::converter("x.csv", csv, "pdf").is_err());
}

#[test]
fn inventario_da_demo() {
    let fontes = nucleo::fontes_demo();
    assert_eq!(fontes.len(), 3);
    let total: usize = fontes.iter().map(|f| f.registros.len()).sum();
    assert_eq!(total, 12); // 4 contatos + 5 pedidos + 3 notas
    let inv = nucleo::inventario(&fontes);
    assert!(inv.contains("\"total_registros\": 12"));
    assert!(inv.contains("sha256_origem"));
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(nucleo::demo(), nucleo::demo());
    assert_eq!(grafico::grafico_svg(), grafico::grafico_svg());
    assert!(grafico::grafico_svg().contains("ARA 651"));
    assert!(nucleo::demo().contains("simulação local"));
}

#[test]
fn analisar_post() {
    let saida = nucleo::analisar(
        r#"{"nome":"x.csv","conteudo":"nome;cidade\nAna;Curitiba\n","para":"md"}"#,
    )
    .unwrap();
    assert!(saida.contains("Curitiba"));
    assert!(nucleo::analisar(r#"{"conteudo":"  "}"#).is_err());
}

#[test]
fn pagina_e_doca() {
    assert!(web::PAGINA.contains("contêiner"));
    assert!(web::PAGINA.contains("Manifesto de carga"));
    assert!(web::PAGINA.contains("127.0.0.1:6510"));
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn pedido(porta: u16, requisicao: &str) -> String {
    for _ in 0..50 {
        if let Ok(mut fluxo) = TcpStream::connect(("127.0.0.1", porta)) {
            fluxo.write_all(requisicao.as_bytes()).unwrap();
            let mut resposta = String::new();
            fluxo.read_to_string(&mut resposta).unwrap();
            return resposta;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("servidor não subiu na porta {porta}");
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let porta = 16510;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara651"))
        .args(["serve", "--porta", &porta.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("subir servidor");
    let _servidor = Servidor(filho);

    let health = pedido(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("{\"ok\":true,\"agente\":\"ara651\",\"porta\":6510}"));

    let demo = pedido(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("total_registros"));

    let pagina = pedido(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Exportador Universal"));

    let corpo = r#"{"nome":"x.csv","conteudo":"nome;cidade\nAna;Curitiba\n","para":"json"}"#;
    let post = pedido(
        porta,
        &format!(
            "POST /api/exportar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            corpo.len(),
            corpo
        ),
    );
    assert!(post.contains("Curitiba"));
}
