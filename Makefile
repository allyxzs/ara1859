.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1859 demo
grafico: build
	./bin/ara1859 grafico assets/grafico.svg
serve: build
	./bin/ara1859 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1859 grafico /tmp/ara1859-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1859-grafico-check.svg
	./bin/ara1859 demo > /dev/null
	./bin/ara1859 plan exemplo/plano.json > /dev/null
clean:
	cargo clean
