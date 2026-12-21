//! `x86.popp_r`：`popp`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `popp`
#[mlir::op(
    "x86.popp_r",
    generic_only,
    mcfmt = "REX2 REX.W 58+rd",
    asmfmt = "popp r64",
    op_en = "O"
)]
#[derive(PartialEq)]
pub struct PoppR {
    /// 隐式读的 `rsp`
    pub rsp: ValueId,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
    /// 隐式写的 `rsp`
    #[dtype]
    pub rsp_out: Gpr,
}

const ROLES: &[Role] = &[Role::Def];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(64), 4)], defs: &[(Opnd::R(64), 4)], kwb: false };

impl<'a> SdmInsn<'a> for PoppR {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type(), self.rsp_out.to_type()], uses: vec![self.rsp], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.popp_r")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.popp_r")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { rsp: u.next().unwrap_or_default(), dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rsp_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
