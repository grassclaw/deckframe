.PHONY: check demo studio office bundle
check:
	./hack/ci.sh

demo:
	cargo run --locked --release -- build examples/handoff.json

studio:
	RUSTFLAGS="$(RUSTFLAGS) --remap-path-prefix=$(HOME)=/builder --remap-path-prefix=$(CURDIR)=/deckframe --remap-path-prefix=$${CARGO_HOME:-$(HOME)/.cargo}=/cargo" cargo build --locked --release --lib --target wasm32-unknown-unknown
	python3 hack/studio.py

office: demo
	dotnet run --project hack/office -- dist/handoff.pptx

bundle: check demo studio
	python3 hack/bundle.py
