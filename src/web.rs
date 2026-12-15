//! Interface-objeto: doca de carga com contêiner sendo carregado de
//! caixas rotuladas por uma grua.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 651 — Exportador Universal</title>
<style>
*{box-sizing:border-box}
body{margin:0;font-family:'Trebuchet MS',Verdana,sans-serif;color:#22303a;min-height:100vh;
background:linear-gradient(#bfd9e2 0 300px,#8a7a63 300px 340px,#6e6049 340px)}
header{text-align:center;padding:18px 10px 0}
h1{margin:0;font-size:34px;letter-spacing:1px;color:#173a4d}
.sub{color:#3d5a6b;margin:4px 0 0}
.doca{position:relative;max-width:1060px;margin:8px auto 0;height:330px}
.grua{position:absolute;left:56px;top:0;width:14px;height:250px;background:#37474f}
.grua:before{content:"";position:absolute;left:0;top:6px;width:560px;height:12px;background:#37474f}
.grua:after{content:"";position:absolute;left:-34px;bottom:0;width:82px;height:16px;background:#263238}
.cabo{position:absolute;top:18px;width:3px;height:120px;background:#263238;animation:desce 5s ease-in-out infinite alternate}
@keyframes desce{from{height:86px}to{height:150px}}
.caixa-pendurada{position:absolute;top:100%;left:50%;transform:translateX(-50%);width:104px;
background:#c9a86a;border:3px solid #8a6a35;border-radius:4px;padding:8px 4px;text-align:center;
font-size:12px;font-weight:bold;color:#5a4318;box-shadow:0 10px 18px #0005}
.conteiner{position:absolute;right:36px;bottom:26px;width:470px;height:196px;border:5px solid #7a2e1d;
border-radius:6px;background:repeating-linear-gradient(90deg,#b5533c 0 26px,#a34a33 26px 38px);
box-shadow:0 16px 28px #0006;color:#ffe9dd;padding:14px 18px}
.conteiner b{font-size:21px;letter-spacing:2px}
.conteiner .porta{position:absolute;right:0;top:0;bottom:0;width:64px;border-left:4px solid #7a2e1d;
background:repeating-linear-gradient(0deg,#a34a33 0 30px,#8f3f2a 30px 36px)}
.pilha{position:absolute;left:36px;bottom:26px;display:flex;flex-direction:column-reverse;gap:6px}
.caixa{background:#d9bd8a;border:3px solid #8a6a35;border-radius:4px;padding:9px 14px;min-width:230px;
font-size:14px;box-shadow:0 6px 12px #0004}
.caixa .rotulo{background:#fffdf4;border:1px dashed #8a6a35;border-radius:3px;padding:1px 7px;
font-family:ui-monospace,monospace;font-size:12px}
main{max-width:1060px;margin:14px auto 36px;padding:0 14px;display:grid;
grid-template-columns:1.15fr .85fr;gap:16px}
@media(max-width:820px){main{grid-template-columns:1fr}.conteiner{width:300px}.pilha{display:none}}
.manifesto{background:#fffdf4;border:2px solid #8a7a63;border-radius:8px;padding:18px;
box-shadow:5px 5px 0 #6e604966}
.manifesto h2{margin-top:0;color:#173a4d}
.linha{border-bottom:1px dashed #b3a37e;padding:8px 0;font-size:14px}
.linha code{font-size:11px;color:#6a6558;word-break:break-all}
textarea,input,select{width:100%;font-family:ui-monospace,monospace;font-size:12px;
border:2px solid #8a7a63;border-radius:6px;background:#fff;padding:8px}
textarea{min-height:118px}
button{background:#b5533c;color:#ffe9dd;border:0;border-radius:7px;padding:9px 16px;
font:inherit;font-weight:bold;cursor:pointer}
button:hover{background:#96422e}
pre{background:#22303a;color:#dcefe4;border-radius:8px;padding:12px;overflow:auto;
font-size:12px;max-height:300px}
.nota{font-size:13px;color:#6a6558;font-style:italic}
</style></head><body>
<header><h1>🏗️ Exportador Universal</h1>
<p class="sub">ARA 651 · seus dados saindo de qualquer serviço em formato aberto — doca local, 127.0.0.1:6510</p></header>
<section class="doca" aria-label="Doca de carga com contêiner e grua">
<div class="grua"></div>
<div class="cabo" style="left:470px"><div class="caixa-pendurada" id="pendurada">📦 carregando…</div></div>
<div class="pilha" id="pilha"></div>
<div class="conteiner"><b>FORMATO ABERTO</b><div id="resumo">…</div>
<div class="nota" style="color:#ffd9c9">JSON · CSV · Markdown — sem cadeado de fornecedor</div>
<div class="porta"></div></div>
</section>
<main>
<section class="manifesto"><h2>Manifesto de carga — inventário da demo</h2>
<div id="inventario">…</div>
<p class="nota">Cada caixa sai com checksum SHA-256 da origem e do JSON
normalizado: confira depois do transporte se nada se perdeu no caminho.</p>
</section>
<section class="manifesto"><h2>Despachar outra exportação</h2>
<p class="nota">Cole uma exportação JSON, CSV ou XML. A conversão acontece
nesta doca, sem sair da máquina — nada é enviado a serviço nenhum.</p>
<input id="nome" value="exportacao.csv" aria-label="Nome do arquivo">
<textarea id="conteudo" aria-label="Conteúdo da exportação">nome;cidade
Ana;Curitiba
Bruno;Recife</textarea>
<p><select id="para" aria-label="Formato de destino">
<option value="json">para JSON aberto</option>
<option value="csv">para CSV aberto</option>
<option value="md">para tabela Markdown</option></select></p>
<p><button id="converter">Carregar no contêiner</button></p>
<div id="resultado"></div>
</section>
</main>
<script>
const esc=s=>String(s).replace(/[&<>\"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
function mostrar(d){
 const inv=d.inventario;
 document.getElementById('resumo').textContent=
  inv.total_fontes+' fontes · '+inv.total_registros+' registros · '+inv.total_bytes_origem+' bytes';
 document.getElementById('pilha').innerHTML=inv.fontes.map(f=>
  '<div class="caixa">📦 <span class="rotulo">'+esc(f.nome)+'</span> '+
  f.registros+' registros</div>').join('');
 document.getElementById('pendurada').textContent='📦 '+inv.fontes[1].nome;
 document.getElementById('inventario').innerHTML=inv.fontes.map(f=>
  '<div class="linha"><b>'+esc(f.nome)+'</b> ('+esc(f.formato_origem)+' → aberto) · '+
  f.registros+' registros · colunas: '+f.colunas.map(esc).join(', ')+
  '<br><code>sha256 origem '+esc(f.sha256_origem.slice(0,24))+'… · json '+
  esc(f.sha256_json_normalizado.slice(0,24))+'…</code></div>').join('')+
  '<p class="nota">Amostra (notas.xml em Markdown):</p><pre>'+esc(d.amostra_markdown_notas)+'</pre>';
}
fetch('/api/demo').then(r=>r.json()).then(mostrar);
document.getElementById('converter').onclick=async()=>{
 const r=await fetch('/api/exportar',{method:'POST',
  headers:{'Content-Type':'application/json'},
  body:JSON.stringify({nome:document.getElementById('nome').value,
   conteudo:document.getElementById('conteudo').value,
   para:document.getElementById('para').value})});
 const d=await r.json();
 document.getElementById('resultado').innerHTML=d.erro?'<p>⚠️ '+esc(d.erro)+'</p>':
  '<p>✅ '+d.fonte.registros+' registro(s) de '+esc(d.fonte.formato_origem)+
  ' para '+esc(d.para)+' · sha256 '+esc(d.fonte.sha256_origem.slice(0,16))+'…</p>'+
  '<pre>'+esc(d.convertido)+'</pre>';
};
</script></body></html>
"##;
