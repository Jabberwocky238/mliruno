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

mod layout;

pub use layout::{Layout, Shape};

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

