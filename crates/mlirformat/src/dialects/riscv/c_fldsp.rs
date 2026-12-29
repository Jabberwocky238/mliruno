//! `riscv.c_fldsp`：C.FLDSP（C 扩展），`c.fldsp fa0, 16(sp)`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::regin::Sp;
use crate::{ImmIn, mlir};

/// C.FLDSP：以 sp 为基址取双精度，`fld rd, imm(sp)`
#[mlir::op(
    "riscv.c_fldsp",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.fldsp` $rd `,` $imm `(` $rs1 `)`",
    mcfmt = "001 imm[5] rd:5 imm[4:3] imm[8:6] 10",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CFldsp {
    /// 基址 rs1
    #[dtype(reg = Sp)]
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
    /// 偏移
    pub imm: ImmIn<0, 504, 8>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CFldsp>(&[("c.fldsp fa0, 16(sp)", &[0x42, 0x25])]);
    }
}
/// 读 rs1 + imm 处 8 字节
impl crate::MemAccess for CFldsp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &mlircontext::StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm.0, ..crate::Access::read(self.rs1, crate::AccessSize::Fixed(Some(8))) }])
    }
}
