//! `x86.vucomxss_rr`：`vucomxss`（寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::sdm::{Args, Decoded, Rc, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vucomxss`
#[mlir::op(
    "x86.vucomxss_rr",
    generic_only,
    mcfmt = "EVEX.LIG.F3.0F.W0 2E /r",
    asmfmt = "vucomxss xmm1, xmm2 {sae}",
    op_en = "RM"
)]
#[derive(PartialEq)]
pub struct VucomxssRr {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 嵌入舍入 / `{sae}`
    #[attr]
    pub rc: Rc,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Use, Role::Use];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VucomxssRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.src1, self.src2], rc: self.rc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vucomxss_rr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vucomxss_rr")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), rc: v.rc, eflags: Eflags, ..Self::default() })
    }
}
