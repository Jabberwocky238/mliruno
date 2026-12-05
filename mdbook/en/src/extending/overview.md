# Upstream or plugin?

The first question for anything you want to add: **is it in upstream MLIR / LLVM 23.1.5?**

- **Yes** — it belongs in mliruno itself (mlirformat, mlirpass, mlirtarget, mlirllvm), checked against
  the upstream tools like everything else there.
- **No** — it is an **extension**: it lives in *your* crate, and mliruno never names it. Vendor ISA
  extensions (T-Head XuanTie `XThead*`), accelerator dialects, a company's own passes, a C front end: all
  extensions.

For example, XuanTie's `XThead*` extensions are not upstream MLIR: MLIR has no xthead dialect (the only
RISC-V-specific dialect, `vcix`, is SiFive's vector coprocessor interface). So the
[case study](riscvc.md) declares its own `xuantie` dialect and passes in its own crate and composes
them with mliruno's.

## Static composition, no plugin loading

There is no `dlopen`, no run-time registry, no `Plugin::register`. An extension is **compiled in**:

| Layer | What you write in your crate | How it joins mliruno |
|---|---|---|
| Ops | structs with `#[mlir::op]` | — |
| Dialect | `#[mlir::dialect("ns", ops = [..])]` enum | a variant of your registry |
| Registry | `#[mlir::registry]` enum, plus `#[mlirformat::mlir::upstream]` | it *is* the `O` everything runs on |
| What ops are | `impl BranchOpInterface for MyOp`, ... (mlirformat's traits) | listed in your dialect's `interfaces = [..]` |
| Folds, canonicalization | `impl DialectRewrites<'a, O> for MyDialect` (mlirpass's trait) | picked up by `canonicalize` through the registry |
| Patterns | `impl Pattern<'a, O>` | in your passes, `apply_greedily` |
| Passes | `impl Pass<'a, O, X>` | `BothPasses<mlirpass::Transforms, Mine>` |
| Driver | your own `main` | parse with your registry, run your pass set |
| LLVM IR side | mlirllvm `Plugin`: intrinsics, LLVM passes | `Registry::load(&MyPlugin)` |

Everything upstream — the parser, printer, verifier, generic passes, exporters — works on your
registry unchanged. A pass that needs one of your ops says `O: Contains<MyOp>`; a registry without
your dialect does not compile it.

## What mliruno may gain for you

Sometimes an extension needs a hook mliruno lacks. Then mliruno gains a **generic extension point**
(useful to any extension, shaped like upstream's), never the extension itself. For example, emitting
instructions mlirllvm's backend does not know is a generic need (upstream's answer is `.insn`); the
XuanTie instructions themselves stay in the extension crate.

The rest of this part walks through each layer, in the order you would write them.
