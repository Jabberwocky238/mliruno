//! `aarch64.cls`：CLS（前导符号位计数），`cls <Rd>, <Rn>`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// CLS：前导符号位计数
#[mlir::op(
    "aarch64.cls",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`cls` $rd `,` $rn",
    mcfmt = "{rd.wide,rn.wide}:1 1011010110 00000 000101 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Cls {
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
        check_asm_mc::<Cls>(&[("cls x18, x19", 0xDAC0_1672), ("cls w20, w21", 0x5AC0_16B4)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Cls>(&["cls w0, x1"]);
    }
}
