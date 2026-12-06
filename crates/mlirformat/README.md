# mlirformat

English | [中文](README.zh-CN.md)

The format layer of mliruno; depends on `mlircontext` and `moremath`.

- `SsaCfg`: the foundation of the whole compiler — every analysis and transformation works on it
  (ops, regions, blocks, values, types, attributes).
- Six read/write traits and three aggregates:
  - `IRParse` / `IRPrint` (aggregate `IR`): IR text;
  - `AsmParse` / `AsmPrint` (aggregate `Asm`): assembly;
  - `MCParse` / `MCPrint` (aggregate `MC`): machine code.
- Dialect registration: the `Dialect` trait and runtime `register_op::<T>()`; whole-block `parse_asm` / `print_asm` /
  `parse_mc` / `print_mc` look ops up by dense kind id, mnemonic table and machine-code decode buckets.
- Every dialect lives here: `mlirformat::dialects::<dialect>::<Op>`, one folder per dialect, one file per op.
  Upstream dialects (builtin, func, arith, gpu, linalg, ...) use `#[mlir::op]`; target dialects (aarch64) are handwritten.
