.PHONY: default ci web sim metal flash repl

default: sim
	./target/release/sim

lint:
	cargo clippy -- -D warnings

# Rebuild sim on any change, useful during development.
repl:
	find src/ -name "*.rs" | entr -c make sim

# Any targets to build automatically in CI.
ci: sim web metal lint

# build the local simulator
sim:
	cargo build --release --bin sim --features sdl

# build for web
web:
	wasm-pack build --target web # generates pkg/

# build for metal16 and baremetal
metal:
	cargo build --target thumbv7em-none-eabihf

flash:
	echo "flash not supported."
