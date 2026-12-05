//! Legalization (LLVM's type legalizer, `LowerSwitch`, `ExpandVAArg` and the atomic expansions,
//! in one walk over LLVM IR): every function of a module rewritten into a [`lir::Function`], on
//! values each in one register, after its intrinsics are lowered for the target
//! ([`crate::intrinsics::Intrinsics::lower`]).
//!
//! - Aggregates and vectors become their scalars (`extractvalue`, `insertelement`, ...: picking
//!   scalars), integers wider than a register its halves (`add` with the carry, `mul` / `udiv` /
//!   shifts as `__multi3` / `__udivdi3` / `__ashlti3`), floats on a target without an FPU their
//!   bits (`fadd` as `__adddf3`). A value of several scalars is passed, returned and carried
//!   by a block as them.
//! - `getelementptr` becomes a byte offset, `alloca` a byte count, `switch` compares and
//!   branches, `va_arg` the loads and the step of a pointer `va_list`; atomics become
//!   `__atomic_*` calls.
//!
//! [`lir::Function`]: super::lir::Function

mod abi;
mod data;
mod layout;
mod lower;

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::vec::Vec;

pub(crate) use data::constant_bytes;
pub use data::{DataKind, DataReloc, Linkage, MachineData, ModuleData};
pub use layout::{Layout, Shape};

use super::lir;
use crate::intrinsics::Intrinsics;
use crate::ir::{Error, FloatKind, Module, Type};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Legal {
    pub ptr_bits: u32,
    /// The widest integer a register holds.
    pub reg_bits: u32,
    /// No FPU: floats are their bits and their arithmetic libcalls (`__adddf3`).
    pub soft_float: bool,
    pub va_list: VaList,
    /// Which arguments of two registers' bits (an `i64` of a 32-bit target, a soft-float
    /// `double`) start on an even register / an 8-byte stack slot: a padding word goes before one
    /// that would not (o32 every argument, RV32 the variadic ones).
    pub pairs: Pairs,
    /// An `i8` / `i16` argument marked `signext` / `zeroext` is passed extended to 32 bits (not on
    /// Apple arm64, whose stack holds it at its own size; the backend extends it in a register).
    pub promote: bool,
    /// A `<2 x float>` crosses a call (argument, result) as the one `double` of its bits: x86-64
    /// SysV passes it in one SSE register.
    pub pack_v2f32: bool,
    /// The target has a fused multiply-add: a scalar float `llvm.intr.fmuladd` stays one (AArch64's
    /// `fmadd`); otherwise it is an `llvm.fmul` and an `llvm.fadd`.
    pub fma: bool,
    /// The target has the float operations of [`lower`]'s `hw_math` (square root, absolute value,
    /// rounding, min/max): a scalar float intrinsic of them stays its llvm op (AArch64's `fsqrt`,
    /// `fabs`, `frintm`...); otherwise it is a libm call.
    pub hw_math: bool,
    /// The target has 64- and 128-bit vector registers (AArch64's NEON): a vector of `i8` to
    /// `i64`, `f32` or `f64` elements 64 or 128 bits wide stays one value, a wider one is its
    /// 128-bit pieces, and the ops the backend selects on them (loads, stores, the arithmetic,
    /// shuffles, the lanes' extraction and insertion...) stay vector ops; the others work on the
    /// lanes as they do without it.
    pub vectors: bool,
    /// The target traps on a load or store less aligned than its size (MIPS, RISC-V): such an
    /// access is made of narrower ones (LLVM's `expandUnalignedLoad` / `expandUnalignedStore`).
    pub strict_align: bool,
}

impl Legal {
    /// The lanes of each piece a vector of `n` elements of `e` is kept as (with
    /// [`Legal::vectors`]): all of them when it is 64 or 128 bits wide, 128 bits' worth when it is
    /// a multiple of that; `None` when it is taken apart.
    pub fn kept_lanes(n: u64, e: &Type) -> Option<u64> {
        let bits = match e {
            Type::Int(w @ (8 | 16 | 32 | 64)) => u64::from(*w),
            Type::Float(FloatKind::Float) => 32,
            Type::Float(FloatKind::Double) => 64,
            _ => return None,
        };
        match n * bits {
            64 | 128 if n > 1 => Some(n),
            w if w > 128 && w % 128 == 0 => Some(128 / bits),
            _ => None,
        }
    }

    /// Whether a value of `t` is a vector this target keeps in vector registers.
    pub fn keeps(&self, t: &Type) -> bool {
        self.vectors && matches!(t, Type::Vector { len, scalable: false, elem } if Self::kept_lanes(u64::from(*len), elem).is_some())
    }
}

/// Every function with a body in `m` legalized for `legal`; `m`'s intrinsics lowered for it
/// first ([`Intrinsics::lower`]), the kept ones read off `intrinsics`.
pub fn legalize(m: &Module, legal: &Legal, intrinsics: &Intrinsics<'_>) -> Result<Vec<lir::Function>, Error> {
    let layout = Layout::new(m.datalayout.as_deref().unwrap_or(""), legal.ptr_bits, &m.types);
    let tls: BTreeSet<_> = m.globals.iter().filter(|g| g.thread_local.is_some()).map(|g| g.name.clone()).collect();
    m.functions.iter().filter(|f| !f.is_declaration()).map(|f| lower::Tr::run(f, legal, &layout, intrinsics, &tls).map_err(|e| Error(format!("@{}: {}", f.name, e.0)))).collect()
}

/// See `Legal::pairs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pairs {
    None,
    Variadic,
    All,
}

/// How a target's `va_list` reaches the variadic arguments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VaList {
    /// A pointer to them, each in slots of `slot` bytes, aligned to its own alignment up to
    /// `max_align` (Apple arm64, i386, MIPS, RISC-V): `va_arg` loads and steps it.
    Pointer { slot: u64, max_align: u64 },
    /// A struct of `size` bytes the target's `va_start` fills and clang's `va_arg` code reads
    /// (x86-64 SysV, AAPCS64).
    Struct { size: u64 },
}

