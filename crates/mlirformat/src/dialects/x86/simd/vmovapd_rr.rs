//! `x86.vmovapd_rr`：`vmovapd`（寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vmovapd`
#[mlir::op(
    "x86.vmovapd_rr",
    generic_only,
    mcfmt = "VEX.128.66.0F.WIG 28 /r | VEX.256.66.0F.WIG 28 /r | EVEX.128.66.0F.W1 28 /r | EVEX.256.66.0F.W1 28 /r | EVEX.512.66.0F.W1 28 /r | VEX.128.66.0F.WIG 29 /r (MR) | VEX.256.66.0F.WIG 29 /r (MR) | EVEX.128.66.0F.W1 29 /r (MR) | EVEX.256.66.0F.W1 29 /r (MR) | EVEX.512.66.0F.W1 29 /r (MR)",
    asmfmt = "vmovapd xmm1, xmm2 | vmovapd ymm1, ymm2 | vmovapd xmm1 {k1}{z}, xmm2 | vmovapd ymm1 {k1}{z}, ymm2 | vmovapd zmm1 {k1}{z}, zmm2 | vmovapd xmm1, xmm2 | vmovapd ymm1, ymm2 | vmovapd xmm1 {k1}{z}, xmm2 | vmovapd ymm1 {k1}{z}, ymm2 | vmovapd zmm1 {k1}{z}, zmm2",
    op_en = "RM",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmovapdRr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 写掩码（`!x86.k`）
    pub mask: Option<ValueId>,
    /// 合并掩码时目的寄存器的旧值
    pub merge: Option<ValueId>,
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

const ROLES: &[Role] = &[Role::Def, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VmovapdRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1], mask: self.mask, merge: self.merge, zero: self.zero, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vmovapd_rr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vmovapd_rr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), mask: v.mask, merge: v.merge, zero: v.zero, enc: v.enc, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
