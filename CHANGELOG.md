# Changelog

## 1.0.0 — 2026-12-15

- Primeira versão do ARA 651 Exportador Universal: leitura de exportações
  locais JSON (com achatamento de aninhados), CSV (vírgula, ponto e
  vírgula ou tab, com aspas) e XML simples (atributos, entidades, CDATA),
  normalização para registros e reexportação em formatos abertos
  (JSON/CSV/Markdown), inventário com checksums SHA-256 implementado na
  stdlib e interface web em 127.0.0.1:6510 (doca de carga com contêiner).
- Demo e testes 100% offline (simulação local rotulada); nenhuma rede.
