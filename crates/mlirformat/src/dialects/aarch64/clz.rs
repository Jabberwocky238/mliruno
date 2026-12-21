//! `aarch64.clz`：CLZ（前导零计数），`clz <Rd>, <Rn>`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// CLZ：前导零计数
#[mlir::op(
    "aarch64.clz",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`clz` $rd `,` $rn",
    mcfmt = "{rd.wide,rn.wide}:1 1011010110 00000 000100 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Clz {
    /// 操作数 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Clz>(&[("clz x14, x15", 0xDAC0_11EE), ("clz w16, w17", 0x5AC0_1230)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Clz>(&["clz x0, w1"]);
    }
}
