.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1963 demo
grafico:
	./bin/ara1963 grafico assets/grafico.svg
serve:
	./bin/ara1963 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1963 grafico /tmp/ara1963-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1963-grafico-check.svg
	./bin/ara1963 demo > /dev/null
	./bin/ara1963 curry exemplo/curry.json > /dev/null
clean:
	cargo clean
