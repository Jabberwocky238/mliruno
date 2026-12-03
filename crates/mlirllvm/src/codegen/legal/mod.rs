//! Legalization (LLVM's type legalizer, `ExpandIntrinsics`, `LowerSwitch`, the `PreISelIntrinsic`
//! and atomic expansions, in one walk over the llvm dialect): every function of a module rewritten
//! into the ops each backend selects, on values each in one register.
//!
//! - Aggregates and vectors become their scalars (`extractvalue`, `insertelement`, ...: picking
//!   scalars), integers wider than a register its halves (`add` with the carry, `mul` / `udiv` /
//!   shifts as `__multi3` / `__udivdi3` / `__ashlti3`), floats on a target without an FPU their
//!   bits (`fadd` as `__adddf3`). A value of several scalars is passed, returned (an `llvm.call`
//!   of several results, an `llvm.return` of several operands) and carried by a block as them.
//! - `getelementptr` becomes a byte offset (one index over `i8`), `alloca` a byte count of `i8`,
//!   `switch` compares and branches, `va_arg` the loads and the step of a pointer `va_list`.
//! - Intrinsics become libcalls (`memcpy`, libm, `__popcountdi2`), the ops they are
//!   (`llvm.abs` as a compare and a select), or nothing (`llvm.lifetime.start`); atomics become
//!   `__atomic_*` calls.
//!
//! What stays for a backend: constants (scalars), `addressof`, the integer and float arithmetic,
//! `icmp` / `fcmp` / `select`, the casts between scalars, `load` / `store` of a scalar, the byte
//! `getelementptr`, `alloca` of bytes (a count that may vary), direct and indirect calls,
//! `br` / `cond_br` / `return` / `unreachable`, `fence`, `inline_asm`, `llvm.intr.vastart`,
//! `llvm.intr.stacksave` / `stackrestore`, and `llvm.intr.threadlocal.address`: the address of a
//! `thread_local` global (its `global_name`) in the running thread, what `addressof` of one is.

mod data;
mod layout;
mod lower;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlirformat::{Attribute, Error};

use crate::{Body, OpId};
pub use data::{DataKind, DataReloc, Linkage, MachineData, ModuleData};
pub use layout::{Layout, Shape, float_bits};

/// What a target takes: how wide its registers and pointers are, whether it has an FPU, how its
/// `va_list` is laid out.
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
}

/// What the legalizer says of each scalar argument of a call (`legal.args`, the callee's address
/// not counted) and each parameter of a function (`legal.params`): the argument of the source it
/// is part of, that argument's size and alignment, and how the ABI passes it. A backend places a
/// group as its target's ABI places that argument (a composite is not split between registers
/// and the stack on AAPCS64, a two-word scalar is 8-aligned on the RV32 stack, ...).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArgAbi {
    pub group: u32,
    pub size: u32,
    pub align: u32,
    pub flags: u8,
}

impl ArgAbi {
    /// A word of a `byval` struct's copy: passed in the stack argument area, never in a register.
    pub const MEMORY: u8 = 1;
    /// The hidden pointer to the result's memory (`sret`): `x8` on AArch64; an i386 callee pops it.
    pub const SRET: u8 = 2;
    pub const SEXT: u8 = 4;
    pub const ZEXT: u8 = 8;
    /// A member of a homogeneous float aggregate (up to four floats of one kind).
    pub const HFA: u8 = 16;
    /// Part of an aggregate (an array or a struct).
    pub const COMPOSITE: u8 = 32;

    pub fn has(self, flag: u8) -> bool {
        self.flags & flag != 0
    }

    pub fn encode(self) -> i64 {
        i64::from(self.flags) | i64::from(self.align.max(1).trailing_zeros()) << 8 | i64::from(self.size.min(0xf_ffff)) << 12 | i64::from(self.group) << 32
    }

    pub fn decode(v: i64) -> Self {
        ArgAbi { flags: v as u8, align: 1 << ((v >> 8) & 15), size: ((v >> 12) & 0xf_ffff) as u32, group: (v >> 32) as u32 }
    }

    /// The `legal.args` / `legal.params` of `op`, if it has them.
    pub fn of(body: &Body<'_>, op: OpId, attr: &str) -> Option<Vec<ArgAbi>> {
        match body[op].get(attr)? {
            Attribute::DenseArray { values, .. } => Some(values.iter().filter_map(|s| s.parse::<i64>().ok()).map(Self::decode).collect()),
            _ => None,
        }
    }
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

/// Rewrites every function in `root` into ops the backends select (see the module).
pub fn legalize(body: &mut Body<'_>, root: OpId, legal: &Legal) -> Result<(), Error> {
    let spec = match body[root].get("llvm.data_layout") {
        Some(Attribute::Str { lit, .. }) => String::from(&*lit),
        _ => String::new(),
    };
    let layout = Layout::new(&spec, legal.ptr_bits);
    let mut fs = Vec::new();
    functions(body, root, &mut fs);
    let mut tls = alloc::collections::BTreeSet::new();
    if let Some(&r) = body[root].regions().first() {
        for &b in body[r].blocks.iter() {
            for op in body.block_ops(b) {
                if body[op].name() == "llvm.mlir.global" && body[op].has_flag("thread_local_") {
                    tls.insert(body[op].get_str("sym_name").unwrap_or_default());
                }
            }
        }
    }
    for f in fs {
        let name = body[f].get_str("sym_name").map(String::from).unwrap_or_default();
        lower::Tr::run(body, f, legal, &layout, &tls).map_err(|e| Error(format!("@{name}: {}", e.0)))?;
    }
    Ok(())
}

/// The `llvm.func`s with a body in `op`.
fn functions(body: &Body<'_>, op: OpId, out: &mut Vec<OpId>) {
    if body[op].name() == "llvm.func" {
        if body[op].regions().first().is_some_and(|&r| !body[r].blocks.is_empty()) {
            out.push(op);
        }
        return;
    }
    for &region in body[op].regions().iter() {
        for &block in body[region].blocks.iter() {
            for child in body.block_ops(block) {
                functions(body, child, out);
            }
        }
    }
}
