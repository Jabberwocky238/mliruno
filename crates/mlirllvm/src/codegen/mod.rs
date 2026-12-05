//! CPU machine code from LLVM IR (upstream LLVM's `CodeGen` and `Target/*`): the legalizer
//! (`ir` into [`lir`], what instruction selection reads), per backend the instruction selection
//! (LLVM's fast selector at -O0, its SelectionDAG patterns above), the register allocation and
//! frame, and the encoding; and a JIT's stencils.

mod insts;
mod lir;
mod legal;
#[cfg_attr(
    not(all(feature = "target.x86_64", feature = "target.aarch64", feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32")),
    allow(dead_code, unused_imports, reason = "the backends share these tables and helpers: a build with some of them uses part")
)]
mod machine;
mod stencil;
#[cfg(feature = "target.aarch64")]
mod aarch64;
#[cfg(feature = "target.mips32")]
mod mips32;
#[cfg(feature = "target.mips64")]
mod mips64;
#[cfg(feature = "target.riscv32")]
mod riscv32;
#[cfg(feature = "target.x86")]
mod x86;
#[cfg(feature = "target.x86_64")]
mod x86_64;

use alloc::vec::Vec;

pub(crate) use legal::constant_bytes;
pub use legal::{legalize, DataKind, DataReloc, Layout, Legal, Linkage, MachineData, ModuleData, Pairs, Shape, VaList};
pub use insts::{Insts, NoInsts, Operand, Words};
pub use lir::{Function as LegalFunction, Math, Op as LegalOp};
pub use machine::{CodeModel, MachineCode, MachineReloc, RelocKind};
#[cfg(any(feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32"))]
pub use machine::Optimism;
pub use stencil::{Hole, HoleKind, Stencil, StencilEmit, Stencils};
#[cfg(feature = "target.aarch64")]
pub use aarch64::AArch64Emit;
#[cfg(feature = "target.mips32")]
pub use mips32::Mips32Emit;
#[cfg(feature = "target.mips64")]
pub use mips64::Mips64Emit;
#[cfg(feature = "target.riscv32")]
pub use riscv32::Riscv32Emit;
#[cfg(feature = "target.x86")]
pub use x86::X86Emit;
#[cfg(feature = "target.x86_64")]
pub use x86_64::X86_64Emit;

#[cfg_attr(not(any(feature = "target.x86_64", feature = "target.aarch64", feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32")), allow(unused_imports, reason = "with no backend nothing reads a type's machine value type"))]
use machine::Mvt;

/// A backend: machine code for each function of a module.
pub trait Emit {
    fn emit<X: moremath::Executor + Sync>(&self, fs: &[lir::Function], x: &X) -> Result<Vec<MachineCode>, crate::ir::Error>;
}

/// How much the backend optimizes, as `llc -O0` .. `-O3`: `O0` is LLVM's fast instruction
/// selector, the others its SelectionDAG patterns and register allocation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OptLevel {
    O0,
    O1,
    #[default]
    O2,
    O3,
}
