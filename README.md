# Ants on a circle puzzle.
Simulation and visualization tool to help understand the problem and develop ideas. In response to the 3b1b [december 2026 puzzle.](https://www.youtube.com/shorts/FRxrnyYaNuc)
## statement:
16 ants are placed at random points on a circle. Each ants goes clockwise or anticlockwise around the circle with 50% chance at the speed of exactly 1.
The circumference of the circle is exactly 100.0. What is the probability that, after exactly 100.0 seconds, an ant ends up exactly where it started?

## SPOILERS
This program won't spoil the solution of the puzzle directly, but it will definitely give away the main _idea_ behind it.
The configuration of the ants at the end of their journey is very peculiar. You're guaranteed to be surprised by it if you haven't already guessed it by yourself.

## Usage:
There are two executable files:
- ants_circle_cli
- ants_circle_draw
ants_circle_cli will simulate ant movements internally and produce the list of starting and ending positions of each ant. This program must be run in a terminal.
``` sh
./ants_circle_cli
```
ants_circle_draw is the Graphical program that actually animates the ants on the circle (the ants themselves are circles, I'm not exactly creative)
This program can be run normally OR from the terminal.

Everything else must be self explanatory.

## Compilation:
This is a Rust project managed by cargo. If you have the Rust development tools installed, simply run:
``` sh
cargo build --release
```
like with any other Rust project and you'll get the executables. If you wish to run them directly do
``` sh
cargo run --bin ants_circle_draw --release
cargo run --bin ants_circle_cli --release
```

## Advanced
The graphical program is made using `macroquad` Which can very easily output `WASM` files.
The ONLY reason I'm not doing this myself is because I don't currently have access to a VPS and I don't want to pay for one.
If you do have a VPS (or really, any website host that supports serving web assembly) it is EXTREMELY easy to compile this to WASM and host it on the web for easier access. If you do please let me know so I can link to your website on this repository.
see [here](https://github.com/not-fl3/macroquad#wasm) for instructions.
