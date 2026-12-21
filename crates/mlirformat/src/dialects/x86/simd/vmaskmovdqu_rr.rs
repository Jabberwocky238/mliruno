//! `x86.vmaskmovdqu_rr`：`vmaskmovdqu`（寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `vmaskmovdqu`
#[mlir::op(
    "x86.vmaskmovdqu_rr",
    generic_only,
    mcfmt = "VEX.128.66.0F.WIG F7 /r",
    asmfmt = "vmaskmovdqu xmm1, xmm2",
    op_en = "RM"
)]
#[derive(PartialEq)]
pub struct VmaskmovdquRr {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 第 2 个操作数（读）
    pub src2: ValueId,
    /// 隐式读的 `rdi`
    pub rdi: ValueId,
}

const ROLES: &[Role] = &[Role::Use, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(64), 7)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VmaskmovdquRr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.src1, self.src2, self.rdi], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vmaskmovdqu_rr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vmaskmovdqu_rr")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), rdi: u.next().unwrap_or_default(), ..Self::default() })
    }
}
