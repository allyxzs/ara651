//! ARA 651 — Exportador Universal (CLI + servidor local 127.0.0.1:6510).

use ara651::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 651 Exportador Universal — seus dados saindo de qualquer serviço em formato aberto.

Uso: ara651 <comando> [opções]

Comandos:
  demo                          demonstração offline (simulação local rotulada)
  inventario ARQ [ARQ ...]      inventário do que saiu: formato, registros,
                                colunas, bytes e checksums SHA-256 (JSON)
  converter ARQ --para json|csv|md [--saida F]
                                normaliza a exportação para o formato aberto
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             interface web em 127.0.0.1:6510
  --version / --help

Lê JSON, CSV (vírgula, ponto e vírgula ou tab) e XML simples — só arquivos
locais que você indicar. Nenhuma rede, nenhum serviço acessado.
";

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    std::fs::read_to_string(caminho).map_err(|e| format!("não li {caminho}: {e}"))
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn posicionais(args: &[String]) -> Vec<String> {
    let mut saida = Vec::new();
    let mut pular = false;
    for a in args {
        if pular {
            pular = false;
        } else if a == "--para" || a == "--saida" || a == "--porta" {
            pular = true;
        } else if !a.starts_with("--") {
            saida.push(a.clone());
        }
    }
    saida
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    // Lê cabeçalho e depois exatamente o Content-Length do corpo.
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match fluxo.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => dados.extend_from_slice(&buf[..n]),
            Err(_) => break,
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|j| j == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cabecalho = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cabecalho.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo || dados.len() > 1_048_576 {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara651\",\"porta\":6510}",
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo(),
        ),
        ("POST", "/api/exportar") => match nucleo::analisar(&corpo) {
            Ok(json_saida) => responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &json_saida,
            ),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 651 Exportador Universal em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara651 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo());
            Ok(())
        }
        "inventario" => {
            let arquivos = posicionais(resto);
            if arquivos.is_empty() {
                return Err("informe ao menos um arquivo de exportação".into());
            }
            let mut fontes = Vec::new();
            for arquivo in &arquivos {
                fontes.push(nucleo::ler_fonte(arquivo, &ler_arquivo(arquivo)?)?);
            }
            println!("{}", nucleo::inventario(&fontes));
            Ok(())
        }
        "converter" => {
            let arquivos = posicionais(resto);
            let arquivo = arquivos.first().ok_or("informe o arquivo de exportação")?;
            let para = opcao(resto, "--para").unwrap_or_else(|| "json".to_string());
            let convertido = nucleo::converter(arquivo, &ler_arquivo(arquivo)?, &para)?;
            match opcao(resto, "--saida") {
                Some(saida) => {
                    std::fs::write(&saida, &convertido).map_err(|e| e.to_string())?;
                    println!(
                        "exportado para {saida} ({} bytes, sha256 {})",
                        convertido.len(),
                        nucleo::sha256_hex(convertido.as_bytes())
                    );
                }
                None => print!("{convertido}"),
            }
            Ok(())
        }
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = opcao(resto, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(nucleo::PORTA);
            servir(porta)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}
