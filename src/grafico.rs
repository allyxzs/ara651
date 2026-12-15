//! Gráfico SVG determinístico gerado pelo próprio agente (demo).

use crate::nucleo;

pub fn grafico_svg() -> String {
    let fontes = nucleo::fontes_demo();
    let cores = ["#b5533c", "#2e7d6b", "#3a6ea5"];
    let maior = fontes.iter().map(|f| f.registros.len()).max().unwrap_or(1).max(1);
    let total: usize = fontes.iter().map(|f| f.registros.len()).sum();
    let mut barras = String::new();
    let mut y = 108;
    for (i, fonte) in fontes.iter().enumerate() {
        let largura = 420 * fonte.registros.len() / maior;
        barras.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-size=\"15\" fill=\"#22303a\">{} ({})</text>\
             <rect x=\"230\" y=\"{y}\" width=\"{largura}\" height=\"26\" rx=\"4\" fill=\"{}\"/>\
             <text x=\"{}\" y=\"{}\" font-size=\"15\" fill=\"#22303a\">{} registros</text>\n",
            y + 18,
            fonte.nome,
            fonte.formato,
            cores[i % cores.len()],
            242 + largura,
            y + 18,
            fonte.registros.len()
        ));
        y += 46;
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"400\" \
         viewBox=\"0 0 760 400\" font-family=\"Verdana, sans-serif\">\n\
         <rect width=\"760\" height=\"400\" fill=\"#e8eef0\"/>\n\
         <text x=\"40\" y=\"46\" font-size=\"24\" fill=\"#173a4d\">ARA 651 — Exportador Universal</text>\n\
         <text x=\"40\" y=\"74\" font-size=\"15\" fill=\"#3d5a6b\">demo local: {} fontes · \
         {total} registros saindo em formato aberto (JSON/CSV/Markdown)</text>\n\
         {barras}\
         <rect x=\"40\" y=\"{}\" width=\"680\" height=\"52\" rx=\"6\" fill=\"#b5533c\"/>\n\
         <text x=\"58\" y=\"{}\" font-size=\"16\" fill=\"#ffe9dd\">contêiner FORMATO ABERTO · \
         checksum SHA-256 em cada caixa</text>\n\
         </svg>\n",
        fontes.len(),
        y + 14,
        y + 46
    )
}
