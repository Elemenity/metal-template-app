.PHONY: default ci web sim metal flash repl

default: simbuild
	./target/release/sim

lint:
	cargo clippy -- -D warnings

# Rebuild sim on any change, useful during development.
repl:
	find src/ -name "*.rs" | entr -c make simbuild

# Any targets to build automatically in CI.
ci: simbuild web metal lint

# build the local simulator
sim:
	cargo run --release --bin sim --features sdl
simbuild:
	cargo build --release --bin sim --features sdl

# build for web
web:
	wasm-pack build --target web # generates pkg/

# build for metal16 / baremetal
metal:
	cargo build --target thumbv7em-none-eabihf --bin metal

flash:
	echo "flash not supported."
