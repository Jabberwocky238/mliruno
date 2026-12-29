# Addresses and Control Flow

These rules apply to every target dialect (aarch64, riscv, x86 …).

## Unified fixups

x86 instructions have variable length, so block offsets are unknown while encoding. mliruno therefore
never computes an address during encoding:

1. An op writes 0 into its address field and records a `Fixup { at, kind, target, addend }` in
   `McOut`. `at` is the byte offset inside the instruction; `target` is `Block(BlockId)` or
   `Symbol(..)`.
2. `FixupKind` is defined by the dialect and is independent of the object format: aarch64 `Branch26`,
   `CondBr19`, `AdrpPage21`, `Lo12` …; x86 `Rel8`, `Rel32`, `Abs64` ….
3. The dialect provides `Fixups::apply(&Fixup, target_addr, &mut bytes)` through `Dialect::fixups()`,
   checks ranges itself and knows its PC base (start of instruction on aarch64, end on x86).

`print_mc` on a region:

```text
encode every op independently (parallel)
  → prefix-sum lengths → block offsets
  → apply fixups whose target is a block
  → pass fixups whose target is a symbol to mlirtarget (→ relocations)
```

**No relaxation in the format layer.** A fixup that does not fit is a `PrintError` pointing at the
op. Short and long jumps are different ops (x86 `jmp_rel8` / `jmp_rel32`); rewriting between them is
the job of `mlirpass`. riscv rewrites out-of-range conditional branches after register allocation; x86 instruction
selection always uses `rel32`; aarch64 has no rewrite yet, so an out-of-range conditional branch is an error.

## Explicit CFG edges

LLVM MIR lets a block fall through implicitly to its layout successor, and the CFG has to be
reconstructed with `analyzeBranch`; this has been a long-running source of bugs. mliruno follows the
Cranelift approach instead: all edges are explicit and independent of layout.

- Conditional branches (`b.cond`, `cbz`, `tbz`, x86 `jcc`) have two successors: the target and the
  fall-through. The fall-through **must** be the next block in layout; `print_mc` checks it.
  Assembly prints only the target.
- A block without a terminator gets `<ns>.fallthrough ^next(..)` from the parser: zero bytes, not
  printed in assembly, it only carries the edge and block arguments.
- Block layout is changed by passes, which then invert conditions, add `b`, or drop redundant
  `fallthrough`s.

## Registers across blocks

- Each block tracks **register unit → current value** on its own; a unit used before being defined
  in the block becomes a block argument.
- After the whole region is read, a fixed-point propagation runs over the edges: a target block's
  argument is fed by the predecessor's current value for that unit; if the predecessor has none, it
  gets a block argument too. Finally the successor operands of every branch are filled in.
- Convention: the **last n operand groups** of a branch op are the block arguments of its n
  successors; the fall-through is declared with `McOut::falls_to`.

## Blocks while parsing

- Assembly: a label `foo:` starts a block; `p.label(name)` returns or creates the `BlockId` (forward
  references allowed).
- Machine code: two passes. The first decodes into a scratch `SsaCfg` and records instruction offsets
  and `p.target(pc_rel)` targets; blocks are split at targets and after terminators. The second pass
  decodes for real and `p.target` returns blocks. Targets outside the range become symbols using the
  relocation table supplied by the caller.

## Symbols

- An op field holds a symbol attribute plus an `addend` (`@foo+8` in IR, `foo+8` in assembly).
  PC-relative targets (`bl`, `adr`, `adrp`) are `PcRel`: "symbol or known offset". Disassembly yields
  a known offset, which is encoded directly.
- aarch64 `:lo12:foo` is not a separate op: the immediate of `add` and of unsigned-offset loads is
  "number or `:lo12:` symbol" (`Lo12`).

## How target instructions are split into ops

- **One op = one semantics.** Spellings that differ only in encoding are one op, distinguished by
  fields: immediate vs. symbol; encoding chosen by value (aarch64 `ldr` scaled vs. `ldur` unscaled,
  with a "force unscaled" flag for byte-exact round trips); data register class.
- Operations that differ by one parameter take it as an attribute (like `arith.cmpi`'s predicate):
  rounding mode, signedness, condition code.
- Kept separate: different operand/result counts or kinds (pre/post-index write-back, register
  offsets) and different semantics (zero vs. sign extension).
- Registers sit on value types. The **op decides the read width** (like LLVM sub-register indices):
  writing `x0` and reading `w0` uses the same value, with no view op.
