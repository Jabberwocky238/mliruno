//! `x86.movq_xg`：`movq`（MMX 寄存器、通用寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Mmx;
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `movq`
#[mlir::op(
    "x86.movq_xg",
    generic_only,
    mcfmt = "REX.W 0F 6E /r",
    asmfmt = "movq mm1, r64",
    op_en = "RM"
)]
#[derive(PartialEq)]
pub struct MovqXg {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 结果寄存器
    #[dtype]
    pub dst: Mmx,
}

const ROLES: &[Role] = &[Role::Def, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for MovqXg {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.movq_xg")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.movq_xg")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), dst: t.next().and_then(|x| Mmx::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
