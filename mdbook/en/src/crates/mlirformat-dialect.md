# Dialects and registries

There are three concepts and no more: **op**, **dialect**, **registry**.

## Dialect

A dialect is declared once, with `#[mlir::dialect]` in its `mod.rs`. The enum it writes *is* the
dialect, named `<Name>Dialect`, with its namespace as `Dialect::NAMESPACE`:

```rust
#[mlir::dialect(
    "cf",
    ops = [Br<'a>, CondBr<'a>, Assert<'a>, Switch<'a>],
    interfaces = [BranchOpInterface(Br, CondBr, Switch)]
)]
pub enum CfDialect<'a> {}
// writes: enum CfDialect<'a> { Br(Box<Br<'a>>), CondBr(Box<CondBr<'a>>), .. }
```

- An op listed whose name is outside the namespace does not compile.
- `interfaces = [..]` lists which op implements which interface; the macro writes the enum-level
  dispatch from it (see [Interfaces](mlirformat-interface.md)).
- Dialect-level checks are `impl VerifyDialect` on the enum.

## Registry

A registry is an enum of dialect enums, one level deep:

```rust
#[mlir::registry]
enum Core<'a> {
    Builtin(BuiltinDialect<'a>),
    Func(FuncDialect<'a>),
    Arith(ArithDialect<'a>),
    Cf(CfDialect<'a>),
    #[cfg(feature = "dialect.scf")]
    Scf(ScfDialect<'a>),
}
```

It writes mlircontext's `Registry`, mlirformat's `Registry` (read, print, check by `match`),
`Embed<D>` for each dialect, and `Contains<T>` for every op through a blanket impl over `Leaf`
(the dialect an op belongs to) — so the registry need not know a dialect's ops.

## All of upstream

There is no `UpstreamOp` type. The convenience macro writes the upstream dialects as variants of
*your* enum, each only where its `dialect.<name>` feature is on:

```rust
#[mlirformat::mlir::upstream]   // writes Cf(CfDialect), Arith(ArithDialect), ... for each dialect turned on
#[mlir::registry]
enum Ops<'a> { Mine(MyDialect<'a>) }   // empty if you have no dialect of your own
```

## Dialect dependencies

A dialect that needs another (nvgpu → nvvm → llvm) says so through Cargo feature dependencies; a test
checks they agree with upstream's `dependentDialects`.

## Upstream dialects

`affine`, `arith`, `async`, `bufferization`, `builtin`, `cf`, `complex`, `emitc`, `func`, `gpu`,
`index`, `linalg`, `llvm`, `math`, `memref`, `pdl`, `scf`, `shape`, `tensor`, `tosa`, `ub`, `vector`,
`x86`, `arm_neon`, `arm_sve`, `arm_sme`, `nvgpu`, `nvvm`, `amdgpu`, `rocdl`, `xegpu`, `xevm`, `spirv`,
`acc`, `irdl`, `ml_program`, `mpi`, `omp`, `pdl_interp`, `ptr`, `quant`, `shard`, `smt`,
`sparse_tensor`, `transform`, `vcix`, `wasmssa`.

Each is a module of mlirformat (`mlirformat::scf`, ...) — the one place `pub mod` is allowed.
