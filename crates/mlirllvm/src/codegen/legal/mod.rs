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
//! `llvm.intr.stacksave` / `stackrestore`, `llvm.intr.threadlocal.address`.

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
    for f in fs {
        let name = body[f].get_str("sym_name").map(String::from).unwrap_or_default();
        lower::Tr::run(body, f, legal, &layout).map_err(|e| Error(format!("@{name}: {}", e.0)))?;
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
