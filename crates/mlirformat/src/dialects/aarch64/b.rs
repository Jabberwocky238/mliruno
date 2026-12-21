//! `aarch64.b`：B，`b <label>`。

use mlircontext::{BlockId, ValueId};

use alloc::vec::Vec;
use super::branch::BRANCH26;
use crate::mlir;

/// B
#[mlir::op(
    "aarch64.b",
    format = "$dest (`(` $dest_args^ `:` type($dest_args) `)`)? attr-dict",
    asmfmt = "`b` $dest",
    mcfmt = "000101 dest[27:2] @fixup(BRANCH26)",
    traits(IsTerminator, NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct B {
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    pub dest_args: Vec<ValueId>,
}
