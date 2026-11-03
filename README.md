# Metal App Template

This is your starting point for building apps for the [Metal16 pocket computer](https://metal-hw.com).

By implementing your apps on top of this package, your app will automatically support:
- Running on the physical Metal16 device
- Running on your personal computer (bin/sim)
- Running in the browser via wasm. (wip)

It is recommended to fork this repo, so that you can rebase and get updates in the future.

We provide a basic 'tennis' game to show you how everything fits together.
As long as you implement the App interface in src/app.rs, these various deployments should just work.

## Building / Targets

We include a simple Makefile to simplify building.

```shell

# Build & run local sim
make

# Build the local simulator (powered by sdl2)
make sim

# Build for web
make web

# Build for hardware
make metal

# Flash/program your connected device
make flash
```
