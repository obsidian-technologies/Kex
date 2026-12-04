# Kex language reference

Kex is dynamically typed and interpreted. Semicolons are optional. The public
syntax is unchanged; this document is a concise reference for the syntax that is
implemented by the engine.

## Comments

```kex
// line comment
/* block
   comment */
```

## Variables

```kex
let mutable = 1;   // reassignable
const FIXED = 2;   // immutable
let empty;         // null
```

`let` is mutable and `const` is immutable. Declarations inside a block are scoped
to that block.

## Types

- `num` — 64-bit floating point
- `str` — UTF-8 text
- `bool` — `true` / `false`
- `null`
- `array` — `[1, 2, 3]`
- `object` — `{ key: value }`, insertion ordered
- `range` — `1..5`, `1..=5`, `1..10 by 2`
- `fn` — user function or lambda
- `error` — thrown error value

`type_of(value)` returns the type name. `to_str`, `to_num`, `to_int`, `to_bool`,
`to_array` and `cast(value, "type")` perform explicit conversion.

## Strings

Double-quoted strings interpolate `{expression}`. Single-quoted strings are
literal. Backticks create multiline templates.

```kex
let n = 10;
kxout("sum is {n + 2}");
kxout('no {interpolation}');
kxout("{n:x} {n:04} {n:.2f}");
let html = `
  <h1>{n}</h1>
`;
```

## Operators

```
+ - * / % **        arithmetic
== != < > <= >=     comparison
&& || !             logical
& | ^ ~ << >>       bitwise
??                  null coalescing
?:                  ternary
.. ..= .. by        ranges
++ --               increment/decrement
= += -= *= /= %= &&= ||= ??=   assignment
```

Numbers support `0x`, `0b`, `0o`, underscores (`1_000_000`) and exponents
(`1e-3`).

## Control flow

```kex
if (n % 2 == 0) {
    kxout("even");
} elif (n % 3 == 0) {
    kxout("three");
} else {
    kxout("odd");
}

for i in range(1, 5) { kxout(i); }
for (let j = 0; j < 3; j++) { kxout(j); }
while (n > 0) { n--; }
do { kxout("once"); } while (false);

switch (n) {
    case 10: kxout("ten"); break;
    default: kxout("other");
}
```

## Functions

```kex
fn add(x, y) { return x + y; }

let square = (v) => v * v;
let addAll = (a, b) => { return a + b; };
```

Functions capture the scope they are declared in. Recursion and closures are
supported.

## Arrays and objects

```kex
let nums = [5, 3, 9, 1];
nums[0] = 42;
nums = nums.sort();

let cfg = { host: "local", port: 8080 };
kxout(cfg.host, keys(cfg));
```

Many builtins are also methods. Mutating method calls write their result back to
a simple receiver variable:

```kex
let items = [];
items.push("x");   // items is now ["x"]
```

## Modules

```kex
import "kexco";

kxout(kexco_version);
```

A module runs once and its top-level declarations are copied into the importing
scope. `export` marks a name explicitly. Local `kexco/` folders are found before
installed packs.

## Errors

```kex
try {
    error("boom");
} catch (e) {
    kxout("caught " + e);
} finally {
    kxout("done");
}
```

Runtime diagnostics include the source line. Parser and lexer diagnostics also
include the column.

## System calls

```kex
kxsys "echo hello";     // or: syscall "echo hello"
```

Runs through `cmd /C` on Windows and `sh -c` elsewhere.

## Standard library

Run `kex builtins` for the full alphabetized list. Groups include output, input,
types, strings, arrays, objects, JSON, files and paths, environment, math, time,
base64, hashing, desktop (`winapp_*`) and host bridge functions.

## See also

- [README](../README.md) — language tour and library documentation
- [CLI reference](CLI.md)
- [Architecture](ARCHITECTURE.md)
