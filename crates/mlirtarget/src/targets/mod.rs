#[cfg(feature = "target.glsl")]
mod glsl;
#[cfg(feature = "target.x86_64")]
mod x86_64;
#[cfg(feature = "target.aarch64")]
mod aarch64;
#[cfg(feature = "target.x86")]
mod x86;
#[cfg(feature = "target.mips32")]
mod mips32;
#[cfg(feature = "target.mips64")]
mod mips64;
#[cfg(feature = "target.riscv32")]
mod riscv32;
#[cfg(any(feature = "target.x86_64", feature = "target.aarch64", feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32"))]
mod machine;
mod stencil;

pub use stencil::*;
// SPIR-V binaries: mlirpass's, the writer mlirbytecode's.
#[cfg(feature = "target.spirv")]
pub use mlirpass::SpirvBinary;
#[cfg(feature = "target.glsl")]
pub use glsl::*;
#[cfg(feature = "target.x86_64")]
pub use x86_64::{X86_64Code, X86_64Emit, X86_64Reloc};
#[cfg(feature = "target.aarch64")]
pub use aarch64::{AArch64Code, AArch64Emit, AArch64Reloc};
#[cfg(feature = "target.x86")]
pub use x86::X86Emit;
#[cfg(feature = "target.mips32")]
pub use mips32::Mips32Emit;
#[cfg(feature = "target.mips64")]
pub use mips64::Mips64Emit;
#[cfg(feature = "target.riscv32")]
pub use riscv32::Riscv32Emit;
#[cfg(any(feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32"))]
pub use machine::{MachineCode, MachineReloc, RelocKind};
#[cfg(any(feature = "target.x86_64", feature = "target.aarch64", feature = "target.x86", feature = "target.mips32", feature = "target.mips64", feature = "target.riscv32"))]
pub use machine::{Callee, DagDst, DagPattern, DagSrc, Fast, FastEmit, Isd, Kinds, MachineOperand, Mvt, OperandKind, Sd, Template};
