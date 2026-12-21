//! `x86.fnstsw_f`：`fnstsw`（写死的操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr, X87};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `fnstsw`
#[mlir::op(
    "x86.fnstsw_f",
    generic_only,
    mcfmt = "DF E0",
    asmfmt = "fnstsw <ax>",
    op_en = "F"
)]
#[derive(PartialEq)]
pub struct FnstswF {
    /// 隐式读的 `x87`
    pub x87: ValueId,
    /// 隐式写的 `ax`
    #[dtype]
    pub ax_out: Gpr,
    /// 隐式写的 `x87`
    #[dtype]
    pub x87_out: X87,
}

const ROLES: &[Role] = &[Role::Fixed];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::X87, 0)], defs: &[(Opnd::R(16), 0), (Opnd::X87, 0)], kwb: false };

impl<'a> SdmInsn<'a> for FnstswF {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.ax_out.to_type(), self.x87_out.to_type()], uses: vec![self.x87], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.fnstsw_f")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.fnstsw_f")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { x87: u.next().unwrap_or_default(), ax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), x87_out: t.next().and_then(|x| X87::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
