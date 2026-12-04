//! CPU machine code from LLVM IR (upstream LLVM's `CodeGen` and `Target/*`): the legalizer
//! (`ir` into [`lir`], what instruction selection reads), per backend the instruction selection
//! (LLVM's fast selector at -O0, its SelectionDAG patterns above), the register allocation and
//! frame, and the encoding; and a JIT's stencils.

pub mod lir;
mod legal;

pub use legal::{legalize, DataKind, DataReloc, Layout, Legal, Linkage, MachineData, ModuleData, Pairs, Shape, VaList};
