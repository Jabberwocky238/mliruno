//! `aarch64.cbnz`：CBNZ，`cbnz <Wt|Xt>, <label>`。

use mlircontext::{BlockId, ValueId};

use alloc::vec::Vec;
use super::branch::COND_BR19;
use super::reg::Gpr;
use crate::mlir;

/// CBNZ
#[mlir::op(
    "aarch64.cbnz",
    format = "$rt (`wide` $wide^)? `,` $dest (`(` $dest_args^ `:` type($dest_args) `)`)? `,` $fall (`(` $fall_args^ `:` type($fall_args) `)`)? attr-dict `:` type($rt)",
    asmfmt = "`cbnz` $rt `,` $dest",
    mcfmt = "{wide,rt.wide}:1 011010 1 dest[20:2] rt:5 @fixup(COND_BR19)",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Cbnz {
    /// 测试的寄存器
    #[slot(Gpr)]
    pub rt: ValueId,
    /// 64 位
    pub wide: bool,
    /// 跳转目标
    pub dest: BlockId,
    /// 跳转目标的块参数
    #[slot]
    pub dest_args: Vec<ValueId>,
    /// 落空目标（布局上的下一块）
    pub fall: BlockId,
    /// 落空目标的块参数
    #[slot]
    pub fall_args: Vec<ValueId>,
}
