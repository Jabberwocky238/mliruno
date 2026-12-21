//! `x86.popaw`：`popaw`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `popaw`
#[mlir::op(
    "x86.popaw",
    generic_only,
    mcfmt = "66 61 o16 N.E.",
    asmfmt = "popaw ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Popaw {
    /// 隐式读的 `esp`
    pub esp: ValueId,
    /// 隐式写的 `edi`
    #[dtype]
    pub edi_out: Gpr,
    /// 隐式写的 `esi`
    #[dtype]
    pub esi_out: Gpr,
    /// 隐式写的 `ebp`
    #[dtype]
    pub ebp_out: Gpr,
    /// 隐式写的 `ebx`
    #[dtype]
    pub ebx_out: Gpr,
    /// 隐式写的 `edx`
    #[dtype]
    pub edx_out: Gpr,
    /// 隐式写的 `ecx`
    #[dtype]
    pub ecx_out: Gpr,
    /// 隐式写的 `eax`
    #[dtype]
    pub eax_out: Gpr,
    /// 隐式写的 `esp`
    #[dtype]
    pub esp_out: Gpr,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 4)], defs: &[(Opnd::R(32), 7), (Opnd::R(32), 6), (Opnd::R(32), 5), (Opnd::R(32), 3), (Opnd::R(32), 2), (Opnd::R(32), 1), (Opnd::R(32), 0), (Opnd::R(32), 4)], kwb: false };

impl<'a> SdmInsn<'a> for Popaw {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.edi_out.to_type(), self.esi_out.to_type(), self.ebp_out.to_type(), self.ebx_out.to_type(), self.edx_out.to_type(), self.ecx_out.to_type(), self.eax_out.to_type(), self.esp_out.to_type()], uses: vec![self.esp], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.popaw")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.popaw")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { esp: u.next().unwrap_or_default(), edi_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), esi_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ebp_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ebx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), edx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ecx_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), esp_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
