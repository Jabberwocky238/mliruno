//! `x86.cdqe`：`cdqe`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `cdqe`
#[mlir::op(
    "x86.cdqe",
    generic_only,
    mcfmt = "REX.W 98",
    asmfmt = "cdqe ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Cdqe {
    /// 隐式读的 `eax`
    pub eax: ValueId,
    /// 隐式写的 `rax`
    #[dtype]
    pub rax_out: Gpr,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 0)], defs: &[(Opnd::R(64), 0)], kwb: false };

impl<'a> SdmInsn<'a> for Cdqe {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rax_out.to_type()], uses: vec![self.eax], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.cdqe")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.cdqe")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { eax: u.next().unwrap_or_default(), rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
