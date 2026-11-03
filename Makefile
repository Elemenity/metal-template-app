.PHONY: default ci web sim metal flash repl

default: sim
	./target/release/sim

# Rebuild sim on any change, useful during development.
repl:
	find src/ -name "*.rs" | entr -c make

# Any targets to build automatically in CI.
ci: sim web metal

# build the local simulator
sim:
	cargo build --release --bin sim --features sdl

# build for web
web:
	echo "wasm not yet supported."

# build for metal16 and baremetal
metal:
	echo "metal not supported."

flash:
	echo "flash not supported."
