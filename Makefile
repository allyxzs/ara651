# ARA 651 — Exportador Universal
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara651 demo

serve: build
	./bin/ara651 serve

grafico: build
	./bin/ara651 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara651 grafico /tmp/grafico-651.svg
	diff assets/grafico.svg /tmp/grafico-651.svg
	./bin/ara651 inventario exemplo/contatos.json exemplo/pedidos.csv exemplo/notas.xml > /dev/null
	./bin/ara651 converter exemplo/pedidos.csv --para md > /dev/null

clean:
	cargo clean
