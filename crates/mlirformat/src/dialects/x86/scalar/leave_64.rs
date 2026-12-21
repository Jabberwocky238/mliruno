//! `x86.leave`：`leave`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `leave`
#[mlir::op(
    "x86.leave",
    generic_only,
    mcfmt = "C9",
    asmfmt = "leave ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Leave64 {
    /// 隐式读的 `rbp`
    pub rbp: ValueId,
    /// 隐式读的 `rsp`
    pub rsp: ValueId,
    /// 隐式写的 `rbp`
    #[dtype]
    pub rbp_out: Gpr,
    /// 隐式写的 `rsp`
    #[dtype]
    pub rsp_out: Gpr,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(64), 5), (Opnd::R(64), 4)], defs: &[(Opnd::R(64), 5), (Opnd::R(64), 4)], kwb: false };

impl<'a> SdmInsn<'a> for Leave64 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rbp_out.to_type(), self.rsp_out.to_type()], uses: vec![self.rbp, self.rsp], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.leave")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.leave")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { rbp: u.next().unwrap_or_default(), rsp: u.next().unwrap_or_default(), rbp_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rsp_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
