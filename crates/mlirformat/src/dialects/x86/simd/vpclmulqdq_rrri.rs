//! `x86.vpclmulqdq_rrri`：`vpclmulqdq`（寄存器、寄存器、寄存器、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vpclmulqdq`
#[mlir::op(
    "x86.vpclmulqdq_rrri",
    generic_only,
    mcfmt = "VEX.128.66.0F3A.WIG 44 /r ib | VEX.256.66.0F3A.WIG 44 /r ib | EVEX.128.66.0F3A.W0 44 /r ib | EVEX.256.66.0F3A.W0 44 /r ib | EVEX.512.66.0F3A.W0 44 /r ib",
    asmfmt = "vpclmulqdq xmm1, xmm2, xmm3, imm8 | vpclmulqdq ymm1, ymm2, ymm3, imm8 | vpclmulqdq xmm1, xmm2, xmm3, imm8 | vpclmulqdq ymm1, ymm2, ymm3, imm8 | vpclmulqdq zmm1, zmm2, zmm3, imm8",
    op_en = "RVMI"
)]
#[derive(PartialEq)]
pub struct VpclmulqdqRrri {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 第 3 个操作数（读）
    pub src2: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Use, Role::Use, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VpclmulqdqRrri {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.src2], imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vpclmulqdq_rrri")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vpclmulqdq_rrri")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), imm: v.imm, enc: v.enc, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
