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
        Some(Attribute::Str { lit, .. }) => String::from(&**lit),
        _ => String::new(),
    };
    let layout = Layout::new(&spec, legal.ptr_bits);
    let mut fs = Vec::new();
    functions(body, root, &mut fs);
    let mut tls = alloc::collections::BTreeSet::new();
    if let Some(&r) = body[root].regions.first() {
        for &b in body[r].blocks.iter() {
            for op in body.block_ops(b) {
                if body[op].name == "llvm.mlir.global" && body[op].has_flag("thread_local_") {
                    tls.insert(String::from(body[op].get_str("sym_name").unwrap_or("")));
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
    if body[op].name == "llvm.func" {
        if body[op].regions.first().is_some_and(|&r| !body[r].blocks.is_empty()) {
            out.push(op);
        }
        return;
    }
    for &region in body[op].regions.iter() {
        for &block in body[region].blocks.iter() {
            for child in body.block_ops(block) {
                functions(body, child, out);
            }
        }
    }
}
