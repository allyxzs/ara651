# ARA 651 — Exportador Universal

![Demonstração do ARA 651](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: grua içando caixa para o contêiner">

**Seus dados saindo de qualquer serviço em formato aberto — a doca onde nenhuma caixa fica presa.**

Você exportou seus dados de um serviço e recebeu um JSON aninhado, um CSV
com ponto e vírgula ou um XML esquisito. O ARA 651 lê essas exportações
**locais**, normaliza tudo para registros planos e reexporta em formatos
abertos — **JSON, CSV ou tabela Markdown** — com inventário do que saiu
e checksum SHA-256 de cada caixa. É Rust só com biblioteca padrão
(zero crates), local e privado: nenhum serviço é acessado.

## O que ele faz

- **Leitores de verdade** — JSON (lista de objetos ou embrulhado numa
  chave como `data`, com achatamento `endereco.cidade` e listas virando
  texto), CSV (vírgula, ponto e vírgula ou tab detectados, aspas e
  quebras dentro do campo) e XML simples (atributos viram `@id`,
  entidades e CDATA decodificados, filhos repetidos ganham índice).
- **Normalização** — colunas na ordem em que aparecem, células aparadas,
  campo ausente vira vazio: a mesma tabela alimenta os três destinos.
- **Formatos abertos de saída** — JSON indentado, CSV com escape correto
  e Markdown com `|` escapado, prontos para importar em qualquer lugar.
- **Inventário com checksums** — por fonte: formato de origem, nº de
  registros, colunas, bytes, SHA-256 do arquivo original e do JSON
  normalizado (implementação própria conferida contra o vetor de
  `"abc"`, já que a stdlib do Rust não traz hash criptográfico).
- **Zero rede** — demo, testes e CI são 100% offline, com simulação
  local rotulada e dados fictícios.

## Demonstração (valores conferidos)

A demo despacha três exportações de exemplo (`exemplo/contatos.json`,
`exemplo/pedidos.csv`, `exemplo/notas.xml`):

```console
$ ./bin/ara651 demo
$ ./bin/ara651 inventario exemplo/contatos.json exemplo/pedidos.csv exemplo/notas.xml
```

Resultado: **3 fontes, 12 registros** (4 contatos JSON, 5 pedidos CSV
com ponto e vírgula, 3 notas XML) e **998 bytes** de origem, cada fonte
com seu SHA-256. As notas em Markdown saem assim:

| _elemento | @id | @fixada | titulo | texto |
| --- | --- | --- | --- | --- |
| nota | n1 | sim | Ideias de viagem | Serra & mar no mesmo feriado |
| nota | n2 |  | Lista de compras | Café, filtro e queijo |
| nota | n3 |  | Receita | Bolo de cenoura da vó |

![Interface: doca de carga com contêiner](assets/print.png)

![Gráfico da demo](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Sem crates externas.

```bash
./bin/ara651 demo                                   # simulação local offline
./bin/ara651 inventario exemplo/contatos.json exemplo/pedidos.csv exemplo/notas.xml
./bin/ara651 converter exemplo/pedidos.csv --para json
./bin/ara651 converter exemplo/notas.xml --para md --saida notas.md
./bin/ara651 converter exemplo/contatos.json --para csv
./bin/ara651 grafico                                # regenera assets/grafico.svg
./bin/ara651 serve                                  # http://127.0.0.1:6510
./bin/ara651 --version
```

## Interface web

`./bin/ara651 serve` abre a doca de carga em **http://127.0.0.1:6510**
(somente localhost): a grua iça caixas rotuladas para o contêiner
**FORMATO ABERTO**, a pilha mostra as fontes e o manifesto lista o
inventário com checksums. Cole uma exportação e converta na hora.

API JSON local:

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok": true, "agente": "ara651", "porta": 6510}` |
| `GET /api/demo` | inventário da demo + amostra em Markdown |
| `POST /api/exportar` | corpo `{"nome", "conteudo", "para"}` → fonte inventariada + texto convertido |

## Testes

```bash
make test    # cargo test: SHA-256, parsers, conversões, demo e servidor
make check   # testes + grafico byte a byte + inventário/conversão no exemplo
```

## Privacidade

Local e privado por construção: só lê os arquivos que você indicar, a
interface escuta só em `127.0.0.1` e nenhuma rede é acessada. Os
checksums servem para você conferir, depois de transportar os arquivos
do seu jeito, que nada se perdeu ou mudou no caminho.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
