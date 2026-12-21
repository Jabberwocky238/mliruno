//! `x86.sha256rnds2_rrf`：`sha256rnds2`（寄存器、寄存器、写死的操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `sha256rnds2`
#[mlir::op(
    "x86.sha256rnds2_rrf",
    generic_only,
    mcfmt = "0F 38 CB /r",
    asmfmt = "sha256rnds2 xmm1, xmm2, <xmm0>",
    op_en = "RMF"
)]
#[derive(PartialEq)]
pub struct Sha256rnds2Rrf {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 隐式读的 `xmm0`
    pub xmm0: ValueId,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Tied, Role::Use, Role::Fixed];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::V(0), 0)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Sha256rnds2Rrf {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.src2, self.xmm0], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.sha256rnds2_rrf")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.sha256rnds2_rrf")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), xmm0: u.next().unwrap_or_default(), dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
