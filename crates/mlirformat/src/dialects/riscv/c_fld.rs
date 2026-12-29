//! `riscv.c_fld`：C.FLD（C 扩展），`c.fld fa0, 8(a1)`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::regin::{FprC, GprC};
use crate::{ImmIn, mlir};

/// C.FLD：取双精度，`fld rd', imm(rs1')`
#[mlir::op(
    "riscv.c_fld",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`c.fld` $rd `,` $imm `(` $rs1 `)`",
    mcfmt = "001 imm[5:3] rs1:3 imm[7:6] rd:3 00",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CFld {
    /// 基址 rs1
    #[dtype(reg = GprC)]
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: FprC,
    /// 偏移
    pub imm: ImmIn<0, 248, 8>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CFld>(&[("c.fld fa0, 8(a1)", &[0x88, 0x25])]);
    }
}
/// 读 rs1 + imm 处 8 字节
impl crate::MemAccess for CFld {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &mlircontext::StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm.0, ..crate::Access::read(self.rs1, crate::AccessSize::Fixed(Some(8))) }])
    }
}
