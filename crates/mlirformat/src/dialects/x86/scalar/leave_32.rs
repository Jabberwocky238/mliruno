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
    mcfmt = "C9 N.E.",
    asmfmt = "leave ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Leave32 {
    /// 隐式读的 `ebp`
    pub ebp: ValueId,
    /// 隐式读的 `esp`
    pub esp: ValueId,
    /// 隐式写的 `ebp`
    #[dtype]
    pub ebp_out: Gpr,
    /// 隐式写的 `esp`
    #[dtype]
    pub esp_out: Gpr,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 5), (Opnd::R(32), 4)], defs: &[(Opnd::R(32), 5), (Opnd::R(32), 4)], kwb: false };

impl<'a> SdmInsn<'a> for Leave32 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.ebp_out.to_type(), self.esp_out.to_type()], uses: vec![self.ebp, self.esp], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.leave")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.leave")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { ebp: u.next().unwrap_or_default(), esp: u.next().unwrap_or_default(), ebp_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), esp_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
