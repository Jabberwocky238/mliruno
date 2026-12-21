//! `x86.fxtract`：`fxtract`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{X87};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `fxtract`
#[mlir::op(
    "x86.fxtract",
    generic_only,
    mcfmt = "D9 F4",
    asmfmt = "fxtract ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Fxtract {
    /// 隐式读的 `x87`
    pub x87: ValueId,
    /// 隐式写的 `x87`
    #[dtype]
    pub x87_out: X87,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::X87, 0)], defs: &[(Opnd::X87, 0)], kwb: false };

impl<'a> SdmInsn<'a> for Fxtract {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.x87_out.to_type()], uses: vec![self.x87], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.fxtract")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.fxtract")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { x87: u.next().unwrap_or_default(), x87_out: t.next().and_then(|x| X87::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
