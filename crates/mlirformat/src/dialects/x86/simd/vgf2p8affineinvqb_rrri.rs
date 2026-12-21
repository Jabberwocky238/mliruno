//! `x86.vgf2p8affineinvqb_rrri`：`vgf2p8affineinvqb`（寄存器、寄存器、寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vgf2p8affineinvqb`
#[mlir::op(
    "x86.vgf2p8affineinvqb_rrri",
    generic_only,
    mcfmt = "VEX.128.66.0F3A.W1 CF /r ib | VEX.256.66.0F3A.W1 CF /r ib | EVEX.128.66.0F3A.W1 CF /r ib | EVEX.256.66.0F3A.W1 CF /r ib | EVEX.512.66.0F3A.W1 CF /r ib",
    asmfmt = "vgf2p8affineinvqb xmm1, xmm2, xmm3, imm8 | vgf2p8affineinvqb ymm1, ymm2, ymm3, imm8 | vgf2p8affineinvqb xmm1 {k1}{z}, xmm2, xmm3, imm8 | vgf2p8affineinvqb ymm1 {k1}{z}, ymm2, ymm3, imm8 | vgf2p8affineinvqb zmm1 {k1}{z}, zmm2, zmm3, imm8",
    op_en = "RVMI",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vgf2p8affineinvqbRrri {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 第 3 个操作数（读）
    pub src2: ValueId,
    /// 写掩码（`!x86.k`）
    pub mask: Option<ValueId>,
    /// 合并掩码时目的寄存器的旧值
    pub merge: Option<ValueId>,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// `{z}`：没选中的元素清零
    #[attr]
    pub zero: bool,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Use, Role::Use, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Vgf2p8affineinvqbRrri {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.src2], imm: self.imm, mask: self.mask, merge: self.merge, zero: self.zero, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vgf2p8affineinvqb_rrri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vgf2p8affineinvqb_rrri")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), imm: v.imm, mask: v.mask, merge: v.merge, zero: v.zero, enc: v.enc, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
