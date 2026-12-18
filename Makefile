.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1787 demo
serve: build
	./bin/ara1787 serve
grafico: build
	./bin/ara1787 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1787 grafico /tmp/ara1787-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1787-grafico-check.svg
	./bin/ara1787 demo > /dev/null
	./bin/ara1787 atlas exemplo/estadio.json > /dev/null
clean:
	cargo clean
