//! `x86.vpshufbitqmb_rrr`：`vpshufbitqmb`（寄存器、寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Kreg;
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vpshufbitqmb`
#[mlir::op(
    "x86.vpshufbitqmb_rrr",
    generic_only,
    mcfmt = "EVEX.128.66.0F38.W0 8F /r | EVEX.256.66.0F38.W0 8F /r | EVEX.512.66.0F38.W0 8F /r",
    asmfmt = "vpshufbitqmb k1 {k1}, xmm2, xmm3 | vpshufbitqmb k1 {k1}, ymm2, ymm3 | vpshufbitqmb k1 {k1}, zmm2, zmm3",
    op_en = "RVM",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpshufbitqmbRrr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 第 3 个操作数（读）
    pub src2: ValueId,
    /// 写掩码（`!x86.k`）
    pub mask: Option<ValueId>,
    /// 合并掩码时目的寄存器的旧值
    pub merge: Option<ValueId>,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Kreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Use, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VpshufbitqmbRrr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.src2], mask: self.mask, merge: self.merge, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vpshufbitqmb_rrr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vpshufbitqmb_rrr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), mask: v.mask, merge: v.merge, enc: v.enc, dst: t.next().and_then(|x| Kreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
