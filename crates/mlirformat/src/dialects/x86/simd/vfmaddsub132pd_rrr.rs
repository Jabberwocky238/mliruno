//! `x86.vfmaddsub132pd_rrr`：`vfmaddsub132pd`（寄存器、寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Rc, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vfmaddsub132pd`
#[mlir::op(
    "x86.vfmaddsub132pd_rrr",
    generic_only,
    mcfmt = "VEX.128.66.0F38.W1 96 /r | VEX.256.66.0F38.W1 96 /r | EVEX.128.66.0F38.W1 96 /r | EVEX.256.66.0F38.W1 96 /r | EVEX.512.66.0F38.W1 96 /r",
    asmfmt = "vfmaddsub132pd xmm1, xmm2, xmm3 | vfmaddsub132pd ymm1, ymm2, ymm3 | vfmaddsub132pd xmm1 {k1}{z}, xmm2, xmm3 | vfmaddsub132pd ymm1 {k1}{z}, ymm2, ymm3 | vfmaddsub132pd zmm1 {k1}{z}, zmm2, zmm3 {er}",
    op_en = "RVM",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vfmaddsub132pdRrr {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 第 3 个操作数（读）
    pub src3: ValueId,
    /// 写掩码（`!x86.k`）
    pub mask: Option<ValueId>,
    /// 合并掩码时目的寄存器的旧值
    pub merge: Option<ValueId>,
    /// `{z}`：没选中的元素清零
    #[attr]
    pub zero: bool,
    /// 嵌入舍入 / `{sae}`
    #[attr]
    pub rc: Rc,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Tied, Role::Use, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Vfmaddsub132pdRrr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.src2, self.src3], mask: self.mask, merge: self.merge, zero: self.zero, rc: self.rc, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vfmaddsub132pd_rrr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vfmaddsub132pd_rrr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), src3: u.next().unwrap_or_default(), mask: v.mask, merge: v.merge, zero: v.zero, rc: v.rc, enc: v.enc, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
