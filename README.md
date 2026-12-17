# ASTTOK

This is a project where I attempt to parse c code. It is a work in
progress and as of now this program read `src/main.c`, tokenizes it,
parses it, and dumps it to stdout. This will likely never be a realy
interpreter or parser and is more of a learning exercise.
Fundamental types are defined in `ast`, parsing logic is in `expr`.
As of right now this project also only depends on `std` and is
otherwise a _dependency free_ program.

# Usage

cargo run
