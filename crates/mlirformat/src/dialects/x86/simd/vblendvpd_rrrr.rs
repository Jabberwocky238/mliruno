//! `x86.vblendvpd_rrrr`：`vblendvpd`（寄存器、寄存器、寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vblendvpd`
#[mlir::op(
    "x86.vblendvpd_rrrr",
    generic_only,
    mcfmt = "VEX.128.66.0F3A.W0 4B /r /is4 | VEX.256.66.0F3A.W0 4B /r /is4",
    asmfmt = "vblendvpd xmm1, xmm2, xmm3, xmm4 | vblendvpd ymm1, ymm2, ymm3, ymm4",
    op_en = "RVML"
)]
#[derive(PartialEq)]
pub struct VblendvpdRrrr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 第 3 个操作数（读）
    pub src2: ValueId,
    /// 第 4 个操作数（读）
    pub src3: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Use, Role::Use, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VblendvpdRrrr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.src2, self.src3], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vblendvpd_rrrr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vblendvpd_rrrr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), src3: u.next().unwrap_or_default(), enc: v.enc, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
