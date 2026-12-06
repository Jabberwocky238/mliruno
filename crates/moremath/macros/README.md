# moremath-macros

English | [中文](README.zh-CN.md)

The proc-macro sub-crate of `moremath`. Depend on `moremath` only and use its re-exports; do not depend on this
crate directly.

| macro | what |
| --- | --- |
| `bit![word, [12..=15]]` | read a bit field by its datasheet indices (low first, `=` required) |
| `pack![u32, [25..=31] = f7, [0..=6] = 0x2b]` | build a word from its fields; overlaps, out-of-width and literal overflow are compile errors |
| `pick!(b == 0 ? u32::MAX : a / b)` | C's conditional operator, both arms lazy |
