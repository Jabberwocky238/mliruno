//! `x86.vpmacssdql_rrrr`：`vpmacssdql`（寄存器、寄存器、寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vpmacssdql`
#[mlir::op(
    "x86.vpmacssdql_rrrr",
    generic_only,
    mcfmt = "XOP.128.08.W0 87 /r /is4",
    asmfmt = "vpmacssdql xmm1, xmm2, xmm3, xmm4",
    op_en = "RVML"
)]
#[derive(PartialEq)]
pub struct VpmacssdqlRrrr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 第 3 个操作数（读）
    pub src2: ValueId,
    /// 第 4 个操作数（读）
    pub src3: ValueId,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Use, Role::Use, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VpmacssdqlRrrr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.src2, self.src3], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vpmacssdql_rrrr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vpmacssdql_rrrr")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), src2: u.next().unwrap_or_default(), src3: u.next().unwrap_or_default(), dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
