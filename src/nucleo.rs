//! ARA 651 — Exportador Universal: núcleo local (só biblioteca padrão).
//!
//! Lê exportações locais variadas (JSON, CSV, XML simples), normaliza
//! para uma tabela de registros e reexporta em formatos abertos
//! (JSON, CSV, Markdown), com inventário e checksums SHA-256 (a stdlib
//! do Rust não traz hash criptográfico, então o SHA-256 é implementado
//! aqui e conferido contra o vetor conhecido de "abc" nos testes).

use crate::json::{self, Valor};

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 6510;
pub const DATA_REFERENCIA: &str = "2026-12-15";

pub type Registro = Vec<(String, String)>;

#[derive(Debug, Clone)]
pub struct Fonte {
    pub nome: String,
    pub formato: String,
    pub registros: Vec<Registro>,
    pub colunas: Vec<String>,
    pub bytes: usize,
    pub sha256: String,
}

// ------------------------------------------------------------------ SHA-256

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1,
    0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
    0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
    0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
    0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
    0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256_hex(dados: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
        0x1f83d9ab, 0x5be0cd19,
    ];
    let bits = (dados.len() as u64) * 8;
    let mut msg = dados.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for bloco in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                bloco[i * 4],
                bloco[i * 4 + 1],
                bloco[i * 4 + 2],
                bloco[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (i, v) in [a, b, c, d, e, f, g, hh].iter().enumerate() {
            h[i] = h[i].wrapping_add(*v);
        }
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

// ------------------------------------------------------------------ parsers

pub fn detectar_formato(nome: &str, conteudo: &str) -> &'static str {
    let minusculo = nome.to_lowercase();
    if minusculo.ends_with(".json") || minusculo.ends_with(".jsonl") {
        return "json";
    }
    if minusculo.ends_with(".csv") || minusculo.ends_with(".tsv") {
        return "csv";
    }
    if minusculo.ends_with(".xml") {
        return "xml";
    }
    let inicio = conteudo.trim_start();
    if inicio.starts_with('{') || inicio.starts_with('[') {
        "json"
    } else if inicio.starts_with('<') {
        "xml"
    } else {
        "csv"
    }
}

fn registros_json(conteudo: &str) -> Result<Vec<Registro>, String> {
    let valor = json::parse(conteudo)?;
    let itens: Vec<&Valor> = match &valor {
        Valor::Lista(l) => l.iter().collect(),
        Valor::Objeto(pares) => {
            // Exportações comuns embrulham a lista numa chave (data/itens/...).
            match pares.iter().find_map(|(_, v)| match v {
                Valor::Lista(l) if l.iter().all(|i| matches!(i, Valor::Objeto(_))) => Some(l),
                _ => None,
            }) {
                Some(l) => l.iter().collect(),
                None => vec![&valor],
            }
        }
        _ => return Err("JSON precisa ser uma lista de objetos ou um objeto".into()),
    };
    Ok(itens
        .iter()
        .map(|item| {
            let mut registro = Vec::new();
            item.achatar("", &mut registro);
            registro
        })
        .collect())
}

fn parse_csv(conteudo: &str) -> Result<Vec<Vec<String>>, String> {
    let primeira = conteudo.lines().next().unwrap_or("");
    let delimitador = if primeira.matches(';').count() > primeira.matches(',').count() {
        ';'
    } else if primeira.contains('\t') {
        '\t'
    } else {
        ','
    };
    let mut linhas: Vec<Vec<String>> = Vec::new();
    let mut campo = String::new();
    let mut linha: Vec<String> = Vec::new();
    let mut chars = conteudo.chars().peekable();
    let mut aspas = false;
    while let Some(c) = chars.next() {
        if aspas {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    campo.push('"');
                    chars.next();
                } else {
                    aspas = false;
                }
            } else {
                campo.push(c);
            }
        } else if c == '"' && campo.is_empty() {
            aspas = true;
        } else if c == delimitador {
            linha.push(std::mem::take(&mut campo));
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            linha.push(std::mem::take(&mut campo));
            if linha.iter().any(|v| !v.trim().is_empty()) {
                linhas.push(std::mem::take(&mut linha));
            } else {
                linha.clear();
            }
        } else {
            campo.push(c);
        }
    }
    if aspas {
        return Err("CSV com aspas sem fechamento".into());
    }
    linha.push(campo);
    if linha.iter().any(|v| !v.trim().is_empty()) {
        linhas.push(linha);
    }
    Ok(linhas)
}

fn registros_csv(conteudo: &str) -> Result<Vec<Registro>, String> {
    let linhas = parse_csv(conteudo)?;
    let (cabecalho, dados) = linhas
        .split_first()
        .ok_or("CSV vazio (nem cabeçalho tem)")?;
    let colunas: Vec<String> = cabecalho.iter().map(|c| c.trim().to_string()).collect();
    Ok(dados
        .iter()
        .map(|linha| {
            colunas
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    (
                        c.clone(),
                        linha.get(i).map(|v| v.trim().to_string()).unwrap_or_default(),
                    )
                })
                .collect()
        })
        .collect())
}

// XML simples: elementos, atributos, texto, entidades e CDATA. Os filhos
// do elemento raiz viram registros; subelementos viram campos (aninhado
// com ponto), atributos viram `@nome` e texto solto vira `#texto`.
#[derive(Debug)]
struct Elemento {
    nome: String,
    atributos: Vec<(String, String)>,
    filhos: Vec<Elemento>,
    texto: String,
}

fn decodificar_entidades(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn parse_xml(conteudo: &str) -> Result<Elemento, String> {
    let bytes = conteudo.as_bytes();
    let mut pos = 0usize;
    fn pular_misc(conteudo: &str, pos: &mut usize) {
        loop {
            let resto = &conteudo[*pos..];
            let aparado = resto.trim_start();
            *pos += resto.len() - aparado.len();
            if aparado.starts_with("<?") {
                match aparado.find("?>") {
                    Some(fim) => *pos += fim + 2,
                    None => return,
                }
            } else if aparado.starts_with("<!--") {
                match aparado.find("-->") {
                    Some(fim) => *pos += fim + 3,
                    None => return,
                }
            } else if aparado.starts_with("<!DOCTYPE") {
                match aparado.find('>') {
                    Some(fim) => *pos += fim + 1,
                    None => return,
                }
            } else {
                return;
            }
        }
    }
    fn elemento(conteudo: &str, pos: &mut usize) -> Result<Elemento, String> {
        let resto = &conteudo[*pos..];
        if !resto.starts_with('<') {
            return Err(format!("esperava '<' na posição {}", *pos));
        }
        let fim_tag = resto.find('>').ok_or("tag XML sem fechamento")?;
        let tag = &resto[1..fim_tag];
        let autofechada = tag.ends_with('/');
        let tag = tag.trim_end_matches('/').trim();
        let mut partes = tag.splitn(2, char::is_whitespace);
        let nome = partes.next().unwrap_or("").to_string();
        if nome.is_empty() {
            return Err("tag XML sem nome".into());
        }
        let mut atributos = Vec::new();
        let mut resto_attr = partes.next().unwrap_or("").trim();
        while !resto_attr.is_empty() {
            let igual = resto_attr.find('=').ok_or("atributo XML sem '='")?;
            let attr_nome = resto_attr[..igual].trim().to_string();
            let depois = resto_attr[igual + 1..].trim_start();
            let aspas = depois.chars().next().ok_or("atributo sem valor")?;
            if aspas != '"' && aspas != '\'' {
                return Err("atributo XML sem aspas".into());
            }
            let fim = depois[1..]
                .find(aspas)
                .ok_or("atributo XML sem fechamento")?;
            atributos.push((
                attr_nome,
                decodificar_entidades(&depois[1..1 + fim]),
            ));
            resto_attr = depois[1 + fim + 1..].trim();
        }
        *pos += fim_tag + 1;
        let mut el = Elemento {
            nome,
            atributos,
            filhos: Vec::new(),
            texto: String::new(),
        };
        if autofechada {
            return Ok(el);
        }
        loop {
            let resto = &conteudo[*pos..];
            if resto.is_empty() {
                return Err(format!("elemento <{}> sem fechamento", el.nome));
            }
            if let Some(fechamento) = resto.strip_prefix("</") {
                let fim = fechamento.find('>').ok_or("fechamento XML inválido")?;
                let nome_fecha = fechamento[..fim].trim();
                if nome_fecha != el.nome {
                    return Err(format!(
                        "fechamento </{nome_fecha}> não combina com <{}>",
                        el.nome
                    ));
                }
                *pos += 2 + fim + 1;
                el.texto = decodificar_entidades(el.texto.trim());
                return Ok(el);
            }
            if resto.starts_with("<![CDATA[") {
                let fim = resto.find("]]>").ok_or("CDATA sem fechamento")?;
                el.texto.push_str(&resto[9..fim]);
                *pos += fim + 3;
            } else if resto.starts_with("<!--") {
                let fim = resto.find("-->").ok_or("comentário sem fechamento")?;
                *pos += fim + 3;
            } else if resto.starts_with('<') {
                el.filhos.push(elemento(conteudo, pos)?);
            } else {
                let fim = resto.find('<').unwrap_or(resto.len());
                el.texto.push_str(&resto[..fim]);
                *pos += fim;
            }
        }
    }
    pular_misc(conteudo, &mut pos);
    let _ = bytes;
    elemento(conteudo, &mut pos)
}

fn achatar_elemento(el: &Elemento, prefixo: &str, saida: &mut Registro) {
    for (nome, valor) in &el.atributos {
        let chave = if prefixo.is_empty() {
            format!("@{nome}")
        } else {
            format!("{prefixo}.@{nome}")
        };
        saida.push((chave, valor.clone()));
    }
    if el.filhos.is_empty() {
        let chave = if prefixo.is_empty() {
            "#texto".to_string()
        } else {
            prefixo.to_string()
        };
        saida.push((chave, el.texto.clone()));
        return;
    }
    if !el.texto.is_empty() {
        let chave = if prefixo.is_empty() {
            "#texto".to_string()
        } else {
            format!("{prefixo}.#texto")
        };
        saida.push((chave, el.texto.clone()));
    }
    // Filhos repetidos ganham índice para não se sobrescreverem.
    let mut contagem: Vec<(String, usize)> = Vec::new();
    for filho in &el.filhos {
        let total = el.filhos.iter().filter(|f| f.nome == filho.nome).count();
        let chave_base = if prefixo.is_empty() {
            filho.nome.clone()
        } else {
            format!("{prefixo}.{}", filho.nome)
        };
        let chave = if total > 1 {
            let entrada = contagem
                .iter_mut()
                .find(|(n, _)| *n == filho.nome)
                .map(|(_, c)| {
                    *c += 1;
                    *c
                })
                .unwrap_or_else(|| {
                    contagem.push((filho.nome.clone(), 0));
                    0
                });
            format!("{chave_base}.{entrada}")
        } else {
            chave_base
        };
        achatar_elemento(filho, &chave, saida);
    }
}

fn registros_xml(conteudo: &str) -> Result<Vec<Registro>, String> {
    let raiz = parse_xml(conteudo)?;
    if raiz.filhos.is_empty() {
        let mut registro = Vec::new();
        achatar_elemento(&raiz, "", &mut registro);
        return Ok(vec![registro]);
    }
    Ok(raiz
        .filhos
        .iter()
        .map(|filho| {
            let mut registro = Vec::new();
            achatar_elemento(filho, "", &mut registro);
            // O nome do elemento repetido vira campo de tipo, útil no inventário.
            registro.insert(0, ("_elemento".to_string(), filho.nome.clone()));
            registro
        })
        .collect())
}

// -------------------------------------------------------------- normalização

pub fn colunas_de(registros: &[Registro]) -> Vec<String> {
    let mut colunas: Vec<String> = Vec::new();
    for registro in registros {
        for (chave, _) in registro {
            if !colunas.contains(chave) {
                colunas.push(chave.clone());
            }
        }
    }
    colunas
}

pub fn ler_fonte(nome: &str, conteudo: &str) -> Result<Fonte, String> {
    let formato = detectar_formato(nome, conteudo);
    let registros = match formato {
        "json" => registros_json(conteudo)?,
        "xml" => registros_xml(conteudo)?,
        _ => registros_csv(conteudo)?,
    };
    let colunas = colunas_de(&registros);
    Ok(Fonte {
        nome: nome.to_string(),
        formato: formato.to_string(),
        registros,
        colunas,
        bytes: conteudo.len(),
        sha256: sha256_hex(conteudo.as_bytes()),
    })
}

fn celula(registro: &Registro, coluna: &str) -> String {
    registro
        .iter()
        .find(|(k, _)| k == coluna)
        .map(|(_, v)| v.trim().to_string())
        .unwrap_or_default()
}

pub fn exportar_json(fonte: &Fonte) -> String {
    let mut saida = String::from("[\n");
    for (i, registro) in fonte.registros.iter().enumerate() {
        let campos: Vec<String> = fonte
            .colunas
            .iter()
            .map(|c| format!("{}: {}", json::texto(c), json::texto(&celula(registro, c))))
            .collect();
        saida.push_str(&format!(
            "  {{{}}}{}\n",
            campos.join(", "),
            if i + 1 < fonte.registros.len() { "," } else { "" }
        ));
    }
    saida.push_str("]\n");
    saida
}

fn escapar_csv(valor: &str) -> String {
    if valor.contains([',', '"', '\n', ';']) {
        format!("\"{}\"", valor.replace('"', "\"\""))
    } else {
        valor.to_string()
    }
}

pub fn exportar_csv(fonte: &Fonte) -> String {
    let mut saida = fonte
        .colunas
        .iter()
        .map(|c| escapar_csv(c))
        .collect::<Vec<_>>()
        .join(",");
    saida.push('\n');
    for registro in &fonte.registros {
        saida.push_str(
            &fonte
                .colunas
                .iter()
                .map(|c| escapar_csv(&celula(registro, c)))
                .collect::<Vec<_>>()
                .join(","),
        );
        saida.push('\n');
    }
    saida
}

pub fn exportar_markdown(fonte: &Fonte) -> String {
    let escapar = |v: &str| v.replace('|', "\\|").replace('\n', " ");
    let mut saida = format!(
        "| {} |\n| {} |\n",
        fonte.colunas.join(" | "),
        fonte.colunas.iter().map(|_| "---").collect::<Vec<_>>().join(" | ")
    );
    for registro in &fonte.registros {
        saida.push_str(&format!(
            "| {} |\n",
            fonte
                .colunas
                .iter()
                .map(|c| escapar(&celula(registro, c)))
                .collect::<Vec<_>>()
                .join(" | ")
        ));
    }
    saida
}

pub fn converter(nome: &str, conteudo: &str, para: &str) -> Result<String, String> {
    let fonte = ler_fonte(nome, conteudo)?;
    match para {
        "json" => Ok(exportar_json(&fonte)),
        "csv" => Ok(exportar_csv(&fonte)),
        "md" | "markdown" => Ok(exportar_markdown(&fonte)),
        outro => Err(format!(
            "formato de destino desconhecido: {outro} (use json, csv ou md)"
        )),
    }
}

fn fonte_json(fonte: &Fonte) -> String {
    let colunas: Vec<String> = fonte.colunas.iter().map(|c| json::texto(c)).collect();
    format!(
        "{{\"nome\": {}, \"formato_origem\": {}, \"registros\": {}, \
         \"colunas\": [{}], \"bytes_origem\": {}, \"sha256_origem\": {}, \
         \"sha256_json_normalizado\": {}}}",
        json::texto(&fonte.nome),
        json::texto(&fonte.formato),
        fonte.registros.len(),
        colunas.join(", "),
        fonte.bytes,
        json::texto(&fonte.sha256),
        json::texto(&sha256_hex(exportar_json(fonte).as_bytes())),
    )
}

pub fn inventario(fontes: &[Fonte]) -> String {
    let total_registros: usize = fontes.iter().map(|f| f.registros.len()).sum();
    let total_bytes: usize = fontes.iter().map(|f| f.bytes).sum();
    let itens: Vec<String> = fontes.iter().map(fonte_json).collect();
    format!(
        "{{\"fontes\": [{}], \"total_fontes\": {}, \"total_registros\": {}, \
         \"total_bytes_origem\": {}, \"nota\": \"inventário local; confira o \
         sha256 depois de transportar os arquivos\"}}",
        itens.join(", "),
        fontes.len(),
        total_registros,
        total_bytes
    )
}

/// POST principal: {nome, conteudo, para} -> inventário da fonte + convertido.
pub fn analisar(corpo: &str) -> Result<String, String> {
    let valor = json::parse(corpo)?;
    let nome = valor
        .get("nome")
        .and_then(|v| v.como_texto())
        .unwrap_or("colado.txt");
    let conteudo = valor
        .get("conteudo")
        .and_then(|v| v.como_texto())
        .ok_or("informe 'conteudo' com a exportação colada")?;
    if conteudo.trim().is_empty() {
        return Err("conteúdo vazio: cole uma exportação JSON, CSV ou XML".into());
    }
    let para = valor
        .get("para")
        .and_then(|v| v.como_texto())
        .unwrap_or("json");
    let fonte = ler_fonte(nome, conteudo)?;
    let convertido = converter(nome, conteudo, para)?;
    Ok(format!(
        "{{\"fonte\": {}, \"para\": {}, \"convertido\": {}}}",
        fonte_json(&fonte),
        json::texto(para),
        json::texto(&convertido)
    ))
}

// --------------------------------------------------------------------- demo

pub const DEMO_CONTATOS: &str = r#"[
  {"nome": "Ana Ribeiro", "email": "ana@exemplo.com", "cidade": "Curitiba",
   "tags": ["familia", "aniversario"]},
  {"nome": "Bruno Sales", "email": "bruno@exemplo.com", "cidade": "Recife",
   "tags": ["trabalho"]},
  {"nome": "Clara Nunes", "email": "clara@exemplo.com", "cidade": "Belém",
   "tags": ["familia"]},
  {"nome": "Diego Prado", "email": "diego@exemplo.com", "cidade": "Goiânia",
   "tags": []}
]
"#;

pub const DEMO_PEDIDOS: &str = "pedido;cliente;item;valor\n\
1001;Ana Ribeiro;\"Livro, edição capa dura\";89,90\n\
1002;Bruno Sales;Teclado mecânico;349,00\n\
1003;Clara Nunes;Caderno pautado;24,50\n\
1004;Diego Prado;Mochila;199,90\n\
1005;Ana Ribeiro;Caneta tinteiro;129,00\n";

pub const DEMO_NOTAS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<notas>
  <nota id="n1" fixada="sim"><titulo>Ideias de viagem</titulo><texto>Serra &amp; mar no mesmo feriado</texto></nota>
  <nota id="n2"><titulo>Lista de compras</titulo><texto>Café, filtro e queijo</texto></nota>
  <nota id="n3"><titulo>Receita</titulo><texto>Bolo de cenoura da vó</texto></nota>
</notas>
"#;

pub fn fontes_demo() -> Vec<Fonte> {
    vec![
        ler_fonte("contatos.json", DEMO_CONTATOS).expect("demo válida"),
        ler_fonte("pedidos.csv", DEMO_PEDIDOS).expect("demo válida"),
        ler_fonte("notas.xml", DEMO_NOTAS).expect("demo válida"),
    ]
}

pub fn demo() -> String {
    let fontes = fontes_demo();
    let amostra = exportar_markdown(&fontes[2]);
    format!(
        "{{\"agente\": \"ara651\", \"rotulo\": \"simulação local (dados fictícios)\", \
         \"data_referencia\": \"{DATA_REFERENCIA}\", \"inventario\": {}, \
         \"amostra_markdown_notas\": {}}}",
        inventario(&fontes),
        json::texto(&amostra)
    )
}
