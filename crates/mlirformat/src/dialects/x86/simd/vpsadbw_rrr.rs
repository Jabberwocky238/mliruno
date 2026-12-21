//! `x86.vpsadbw_rrr`：`vpsadbw`（寄存器、寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vpsadbw`
#[mlir::op(
    "x86.vpsadbw_rrr",
    generic_only,
    mcfmt = "VEX.128.66.0F.WIG F6 /r | VEX.256.66.0F.WIG F6 /r | EVEX.128.66.0F.W0 F6 /r | EVEX.256.66.0F.W0 F6 /r | EVEX.512.66.0F.W0 F6 /r",
    asmfmt = "vpsadbw xmm1, xmm2, xmm3 | vpsadbw ymm1, ymm2, ymm3 | vpsadbw xmm1, xmm2, xmm3 | vpsadbw ymm1, ymm2, ymm3 | vpsadbw zmm1, zmm2, zmm3",
    op_en = "RVM"
)]
#[derive(PartialEq)]
pub struct VpsadbwRrr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 第 3 个操作数（读）
    pub src2: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Use, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VpsadbwRrr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.src2], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vpsadbw_rrr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vpsadbw_rrr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), enc: v.enc, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
