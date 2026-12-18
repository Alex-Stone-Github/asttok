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

# Output 

From the example `main.c` file. It generates something like this. Structures
are defined in `ast.rs`.

```sh
(Block Start)
    FUNC RET:void NAME:nothing    (Block Start)
        (EXPR [I'3'])
    (Block End)
    (DECLARE void globality)
    (ASSIGN [V'globality'] = [I'3'])
    FUNC RET:int NAME:main    (Block Start)
        (DECLARE int b)
        (ASSIGN [V'b'] = [I'4'])
        (DECLARE int a)
        (ASSIGN [V'a'] = [[I'3']+[V'b']])
        (EXPR [printf([S'Some random text to be %d printed!\n'],[V'a'])])
        (RETURN [V'a'])
    (Block End)
(Block End)
```
