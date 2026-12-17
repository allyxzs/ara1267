.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1267 demo
serve: build
	./bin/ara1267 serve
grafico: build
	./bin/ara1267 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1267 grafico /tmp/ara1267-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1267-grafico-check.svg
	./bin/ara1267 demo > /dev/null
	./bin/ara1267 painel exemplo/equipes.json > /dev/null
clean:
	cargo clean
