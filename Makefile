.PHONY: default ci web sim metal flash

default: sim
	./target/release/sim

# Any targets to build automatically in CI.
ci: sim web metal

# build the local simulator
sim:
	cargo build --release --bin sim

# build for web
web:
	echo "wasm not yet supported."

# build for metal16 and baremetal
metal:
	echo "metal not supported."

flash:
	echo "flash not supported."
