//! `riscv.c_fsdsp`：C.FSDSP（C 扩展），`c.fsdsp fa0, 16(sp)`。注册了它，C 扩展里这种形式就算启用。

use mlircontext::ValueId;

use super::reg::Fpr;
use super::regin::Sp;
use crate::{ImmIn, mlir};

/// C.FSDSP：以 sp 为基址存双精度，`fsd rs2, imm(sp)`
#[mlir::op(
    "riscv.c_fsdsp",
    format = "$data `,` $rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($data) `,` type($rs1) `->` `(` `)`",
    asmfmt = "`c.fsdsp` $data `,` $imm `(` $rs1 `)`",
    mcfmt = "101 imm[5:3] imm[8:6] data:5 10",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CFsdsp {
    /// 存的数据
    #[dtype(reg = Fpr)]
    pub data: ValueId,
    /// 基址 rs1
    #[dtype(reg = Sp)]
    pub rs1: ValueId,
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
        check_c::<CFsdsp>(&[("c.fsdsp fa0, 16(sp)", &[0x2A, 0xA8])]);
    }
}
/// 写 rs1 + imm 处 8 字节
impl crate::MemAccess for CFsdsp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &mlircontext::StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm.0, ..crate::Access::write(self.rs1, crate::AccessSize::Fixed(Some(8))) }])
    }
}
