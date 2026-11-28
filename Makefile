.PHONY: default all ci web sim simbuild metal flash repl test

# build and run the local simulator by default
default: simbuild
	./target/release/sim

all: ci

# targets to run in CI
ci: lint test simbuild metal web

test:
	cargo test

lint:
	cargo clippy -- -D warnings

# Rebuild sim on any change, useful during development.
repl:
	find src/ -name "*.rs" | entr -c make simbuild


# build the local simulator
sim:
	cargo run --release --bin sim --features sdl
simbuild:
	cargo build --release --bin sim --features sdl

# build for web
web:
	wasm-pack build --target web # generates pkg/
# serve web assets, so they can be used from the web player.
serve: web
	@echo "Starting web server with wasm assets."
	@echo "Load your web build at https://metal-hw.com/emulator/"
	@echo "Entrypoint (paste this into the web emu): http://127.0.0.1:8000/$(shell ls pkg/ | grep '.js$$')"
	cd pkg && python3 ../serve_cors.py

# build for metal16 / baremetal
metal: output.bin

BINARY=target/thumbv7em-none-eabihf/release/metal
output.bin: src/**/*.rs src/*.rs
	cargo build --release --target thumbv7em-none-eabihf --bin metal --features stm32
	arm-none-eabi-objcopy -O binary $(BINARY) output.bin

dfu:
	@echo attempting to program output.bin via dfu
	dfu-util -a 0 --dfuse-address 0x08000000:leave -D output.bin

# install dependencies that need root
deps_root:
	apt install libsdl2-dev binutils-arm-none-eabi
# install deps that run as user
deps:
	rustup target add thumbv7em-none-eabihf
	cargo install wasm-pack

