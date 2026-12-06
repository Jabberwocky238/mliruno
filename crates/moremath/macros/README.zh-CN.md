# moremath-macros

[English](README.md) | 中文

`moremath` 的过程宏子 crate。请只依赖 `moremath`，经它的重导出使用，不要直接依赖本 crate。

| 宏 | 作用 |
| --- | --- |
| `bit![word, [12..=15]]` | 按手册位号读位段（低位在前，必须写 `=`） |
| `pack![u32, [25..=31] = f7, [0..=6] = 0x2b]` | 由位段拼字；重叠、越界、字面量溢出为编译错误 |
| `pick!(b == 0 ? u32::MAX : a / b)` | C 的条件运算符，两支都惰性求值 |
