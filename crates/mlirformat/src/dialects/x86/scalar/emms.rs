//! `x86.emms`：`emms`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{X87};
use crate::dialects::x86::vreg::Mmx;
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `emms`
#[mlir::op(
    "x86.emms",
    generic_only,
    mcfmt = "0F 77",
    asmfmt = "emms ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Emms {
    /// 隐式读的 `x87`
    pub x87: ValueId,
    /// 隐式写的 `mm0`
    #[dtype]
    pub mm0_out: Mmx,
    /// 隐式写的 `mm1`
    #[dtype]
    pub mm1_out: Mmx,
    /// 隐式写的 `mm2`
    #[dtype]
    pub mm2_out: Mmx,
    /// 隐式写的 `mm3`
    #[dtype]
    pub mm3_out: Mmx,
    /// 隐式写的 `mm4`
    #[dtype]
    pub mm4_out: Mmx,
    /// 隐式写的 `mm5`
    #[dtype]
    pub mm5_out: Mmx,
    /// 隐式写的 `mm6`
    #[dtype]
    pub mm6_out: Mmx,
    /// 隐式写的 `mm7`
    #[dtype]
    pub mm7_out: Mmx,
    /// 隐式写的 `x87`
    #[dtype]
    pub x87_out: X87,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::X87, 0)], defs: &[(Opnd::MM, 0), (Opnd::MM, 1), (Opnd::MM, 2), (Opnd::MM, 3), (Opnd::MM, 4), (Opnd::MM, 5), (Opnd::MM, 6), (Opnd::MM, 7), (Opnd::X87, 0)], kwb: false };

impl<'a> SdmInsn<'a> for Emms {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.mm0_out.to_type(), self.mm1_out.to_type(), self.mm2_out.to_type(), self.mm3_out.to_type(), self.mm4_out.to_type(), self.mm5_out.to_type(), self.mm6_out.to_type(), self.mm7_out.to_type(), self.x87_out.to_type()], uses: vec![self.x87], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.emms")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.emms")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { x87: u.next().unwrap_or_default(), mm0_out: t.next().and_then(|x| Mmx::from_type(x).ok()).unwrap_or_default(), mm1_out: t.next().and_then(|x| Mmx::from_type(x).ok()).unwrap_or_default(), mm2_out: t.next().and_then(|x| Mmx::from_type(x).ok()).unwrap_or_default(), mm3_out: t.next().and_then(|x| Mmx::from_type(x).ok()).unwrap_or_default(), mm4_out: t.next().and_then(|x| Mmx::from_type(x).ok()).unwrap_or_default(), mm5_out: t.next().and_then(|x| Mmx::from_type(x).ok()).unwrap_or_default(), mm6_out: t.next().and_then(|x| Mmx::from_type(x).ok()).unwrap_or_default(), mm7_out: t.next().and_then(|x| Mmx::from_type(x).ok()).unwrap_or_default(), x87_out: t.next().and_then(|x| X87::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
