//! JSON mínimo (parser + escape) só com a biblioteca padrão.
//! Objetos preservam a ordem das chaves, como numa exportação real.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(String),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn como_texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    /// Achata o valor em pares chave=texto (aninhado vira `pai.filho`,
    /// lista de escalares vira texto separado por vírgula).
    pub fn achatar(&self, prefixo: &str, saida: &mut Vec<(String, String)>) {
        match self {
            Valor::Objeto(pares) => {
                if pares.is_empty() {
                    saida.push((prefixo.to_string(), String::new()));
                }
                for (k, v) in pares {
                    let chave = if prefixo.is_empty() {
                        k.clone()
                    } else {
                        format!("{prefixo}.{k}")
                    };
                    v.achatar(&chave, saida);
                }
            }
            Valor::Lista(itens) => {
                if itens.iter().all(|i| !matches!(i, Valor::Objeto(_) | Valor::Lista(_))) {
                    let textos: Vec<String> = itens.iter().map(|i| i.escalar()).collect();
                    saida.push((prefixo.to_string(), textos.join(", ")));
                } else {
                    for (i, item) in itens.iter().enumerate() {
                        item.achatar(&format!("{prefixo}.{i}"), saida);
                    }
                }
            }
            _ => saida.push((prefixo.to_string(), self.escalar())),
        }
    }
    fn escalar(&self) -> String {
        match self {
            Valor::Nulo => String::new(),
            Valor::Bool(b) => b.to_string(),
            Valor::Numero(n) => n.clone(),
            Valor::Texto(s) => s.clone(),
            _ => String::new(),
        }
    }
}

pub fn texto(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    saida.push('"');
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida.push('"');
    saida
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espiar(&mut self) -> Result<u8, String> {
        self.espacos();
        self.bytes
            .get(self.pos)
            .copied()
            .ok_or_else(|| "JSON terminou no meio".to_string())
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        if self.espiar()? == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperava {:?} na posição {}", b as char, self.pos))
        }
    }
    fn literal(&mut self, palavra: &str, valor: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(palavra.as_bytes()) {
            self.pos += palavra.len();
            Ok(valor)
        } else {
            Err(format!("literal inválido na posição {}", self.pos))
        }
    }
    fn cadeia(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut saida = String::new();
        loop {
            let b = *self
                .bytes
                .get(self.pos)
                .ok_or("cadeia JSON sem fechamento")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(saida),
                b'\\' => {
                    let e = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => saida.push('"'),
                        b'\\' => saida.push('\\'),
                        b'/' => saida.push('/'),
                        b'b' => saida.push('\u{0008}'),
                        b'f' => saida.push('\u{000c}'),
                        b'n' => saida.push('\n'),
                        b'r' => saida.push('\r'),
                        b't' => saida.push('\t'),
                        b'u' => {
                            let hex = |p: &mut Parser| -> Result<u32, String> {
                                let trecho = p
                                    .bytes
                                    .get(p.pos..p.pos + 4)
                                    .ok_or("\\u incompleto")?;
                                let s = std::str::from_utf8(trecho)
                                    .map_err(|_| "\\u inválido")?;
                                p.pos += 4;
                                u32::from_str_radix(s, 16).map_err(|_| "\\u inválido".into())
                            };
                            let mut codigo = hex(self)?;
                            if (0xD800..0xDC00).contains(&codigo)
                                && self.bytes.get(self.pos) == Some(&b'\\')
                                && self.bytes.get(self.pos + 1) == Some(&b'u')
                            {
                                self.pos += 2;
                                let baixo = hex(self)?;
                                codigo = 0x10000
                                    + ((codigo - 0xD800) << 10)
                                    + baixo.saturating_sub(0xDC00);
                            }
                            saida.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape JSON desconhecido".into()),
                    }
                }
                _ => {
                    // Recompõe o caractere UTF-8 a partir do byte inicial.
                    let inicio = self.pos - 1;
                    let resto = &self.bytes[inicio..];
                    let s = std::str::from_utf8(resto).unwrap_or("");
                    let c = s.chars().next().ok_or("UTF-8 inválido no JSON")?;
                    saida.push(c);
                    self.pos = inicio + c.len_utf8();
                }
            }
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut pares = Vec::new();
                if self.espiar()? == b'}' {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    let chave = self.cadeia()?;
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        _ => return Err("esperava , ou } no objeto".into()),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut itens = Vec::new();
                if self.espiar()? == b']' {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err("esperava , ou ] na lista".into()),
                    }
                }
            }
            b'"' => Ok(Valor::Texto(self.cadeia()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => {
                let inicio = self.pos;
                while self.pos < self.bytes.len()
                    && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
                {
                    self.pos += 1;
                }
                if inicio == self.pos {
                    return Err(format!("valor JSON inválido na posição {inicio}"));
                }
                let numero = std::str::from_utf8(&self.bytes[inicio..self.pos])
                    .unwrap()
                    .to_string();
                numero
                    .parse::<f64>()
                    .map_err(|_| format!("número inválido: {numero}"))?;
                Ok(Valor::Numero(numero))
            }
        }
    }
}

pub fn parse(conteudo: &str) -> Result<Valor, String> {
    let mut p = Parser {
        bytes: conteudo.as_bytes(),
        pos: 0,
    };
    let v = p.valor()?;
    p.espacos();
    if p.pos != p.bytes.len() {
        return Err("lixo depois do fim do JSON".into());
    }
    Ok(v)
}
