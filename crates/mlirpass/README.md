# mlirpass

English | [中文](README.zh-CN.md)

The IR transformation layer of mliruno; depends on `mlircontext`, `mlirformat` and the
register allocator `unoalloc`. It covers IR
transformations of any shape.

- `Pass`: each pass is a struct that runs on one op; `PassManager` is itself a `Pass` and can be nested.
- Native parallelism: `PassManager::nest` runs an inner pipeline on a kind of child op; those children are lent out
  as independent IR, processed in parallel by the executor, then returned. Nested ops must be isolated from above
  (as MLIR's `IsolatedFromAbove`).
- Behaviors (`Fold`, `Branch`, `Select`, ...) are traits implemented per op struct and dispatched statically.
- Contents: upstream-style transforms and conversions, an LLVM-style mid-end for the `llvm` dialect (SROA, GVN, loop passes,
  vectorizers, ...), instruction selection, scheduling and register allocation for aarch64, riscv and x86-64.
- Executors: the entry point makes one `functable::MultiThreadExecutor` and passes it down.

## How passes, behaviors and analyses work together

| Layer | Directory | Answers | May change the IR |
|---|---|---|---|
| behavior | `src/behaviors/` | how this op does it: folding, effects, branch targets, instruction selection | only through the rewriting interface it is given (such as `Rewriter`) |
| analysis | `src/analysis/` | facts about this IR: dominance, loops, aliasing, liveness, the call graph | no, read-only |
| pass | `src/passes/` | what to change, and in which order | yes |

Dependencies go one way: `behaviors` ← `analysis` ← `passes`. Behaviors never use analyses; analyses never use passes.

Where code belongs:
- It differs per op: a behavior trait implemented per op struct when a family of ops shares it, a method of the op itself when only that op has it. Analyses and passes query the behavior tables; no long `match` over ops, no comparing op names as strings.
- A fact computed from the IR: an analysis, one directory each, even when a single pass uses it. Check the list in `src/analysis/mod.rs` before writing a new one.
- What to change and how far it got (plans, worklists): the pass.

One run:
1. The pipeline shares one behavior table (`Behaviors::upstream(&dialects)`; extensions register their own ops there); a pass borrows it from `rw.behaviors()`.
2. The pass builds an analysis, which queries those tables where ops differ.
3. The pass decides from the results, then changes the IR.
4. When the IR changes, the cache decides by version number whether a result still holds; passes declare nothing.

Complexity:
- Take loops from `rw.loops(region)`: one cache per function, shared by neighbouring per-function passes, reused while control flow is unchanged. Compute other analyses once per function and query many times; never search the graph again for each op or call site.
- Use `IdSet` / `IdMap` for membership and lookup, not `Vec::contains`.
- Update incrementally when the change determines the new result. `Inline` computes the blocks on a cycle once per function (`BlockSccs::looped`); whether an inlined call is in a loop follows from the call site and the call's original block in the callee.
- Dominance comes from `rw.dominators(region)`; the tree lives in the graph and is rebuilt only when control flow changes. The IR cannot be edited while the tree is held, so ask first, then edit.

The x86, aarch64 and riscv instruction selection, scheduling and register allocation are behind the features `dialect-x86`, `dialect-aarch64` and `dialect-riscv`, all off by default.
