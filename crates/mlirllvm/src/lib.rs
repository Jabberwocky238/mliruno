//! LLVM in Rust: LLVM IR ([`ir`], read from and written as `.ll`), its intrinsics
//! ([`intrinsics`]), and CPU machine code from it ([`codegen`]: upstream LLVM's `CodeGen` and
//! `Target/*`).
//!
//! Being ported off MLIR (SPEC 3A): `src/passes`, `src/patterns`, `src/targets`, `transform.rs`
//! and `registry.gen.rs` are the lowerings into the llvm dialect that move to mlirpass's
//! `conversion/`, no longer built here; `codegen/prep.rs`, `simplify.rs` and `tre.rs` (the
//! llvm dialect's `-O1`..`-O3` clean-up) are not built either, until `opt/` takes their place.

#![no_std]

extern crate alloc;
#[cfg(any(test, feature = "std"))]
extern crate std;

mod codegen;
mod intrinsics;
mod ir;
mod object;
mod opt;
mod plugin;

#[cfg(feature = "target.aarch64")]
pub use codegen::AArch64Emit;
#[cfg(feature = "target.mips32")]
pub use codegen::Mips32Emit;
#[cfg(feature = "target.mips64")]
pub use codegen::Mips64Emit;
#[cfg(any(feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32"))]
pub use codegen::Optimism;
#[cfg(feature = "target.riscv32")]
pub use codegen::Riscv32Emit;
#[cfg(feature = "target.x86")]
pub use codegen::X86Emit;
#[cfg(feature = "target.x86_64")]
pub use codegen::X86_64Emit;
pub use codegen::{
    CodeModel, DataKind, DataReloc, Emit, Hole, HoleKind, Insts, Layout, Legal, LegalFunction, LegalOp, Linkage, MachineCode, MachineData, MachineReloc, Math, ModuleData,
    NoInsts, Operand, OptLevel, Pairs, RelocKind, Shape, Stencil, StencilEmit, Stencils, VaList, Words, legalize,
};
pub use intrinsics::{Expand, Intrinsic, Intrinsics, Lowering, Prop, Sig};
pub use ir::{
    Atomic, Attr, BinOp, Block, BlockId, Bundles, Call, CallAttrs, CastOp, ConstExpr, ConstKind, Constant, Error, FPred, FastMath, Flags, FloatKind, Function, FunctionType, GepFlags,
    Global, IPred, InlineAsm, Inst, InstId, IntFlags, Module, Op, Ordering, Param, ParamAttrs, RmwOp, Tail, TargetType, Type, Value, parse,
};
pub use object::{Arch, Compiled, Format, Target, compile, compile_with, write};
pub use opt::{Context, EarlyCse, FunctionPass, Gvn, InstCombine, InstSimplify, Licm, Mem2Reg, ModulePass, Pass, Passes, Pipeline, Sccp, SimplifyCfg, Sroa, TailCallElim};
pub use plugin::{Plugin, Registry};
