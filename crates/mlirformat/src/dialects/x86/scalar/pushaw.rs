//! `x86.pushaw`：`pushaw`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `pushaw`
#[mlir::op(
    "x86.pushaw",
    generic_only,
    mcfmt = "66 60 o16 N.E.",
    asmfmt = "pushaw ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Pushaw {
    /// 隐式读的 `edi`
    pub edi: ValueId,
    /// 隐式读的 `esi`
    pub esi: ValueId,
    /// 隐式读的 `ebp`
    pub ebp: ValueId,
    /// 隐式读的 `ebx`
    pub ebx: ValueId,
    /// 隐式读的 `edx`
    pub edx: ValueId,
    /// 隐式读的 `ecx`
    pub ecx: ValueId,
    /// 隐式读的 `eax`
    pub eax: ValueId,
    /// 隐式读的 `esp`
    pub esp: ValueId,
    /// 隐式写的 `esp`
    #[dtype]
    pub esp_out: Gpr,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 7), (Opnd::R(32), 6), (Opnd::R(32), 5), (Opnd::R(32), 3), (Opnd::R(32), 2), (Opnd::R(32), 1), (Opnd::R(32), 0), (Opnd::R(32), 4)], defs: &[(Opnd::R(32), 4)], kwb: false };

impl<'a> SdmInsn<'a> for Pushaw {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.esp_out.to_type()], uses: vec![self.edi, self.esi, self.ebp, self.ebx, self.edx, self.ecx, self.eax, self.esp], ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.pushaw")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.pushaw")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { edi: u.next().unwrap_or_default(), esi: u.next().unwrap_or_default(), ebp: u.next().unwrap_or_default(), ebx: u.next().unwrap_or_default(), edx: u.next().unwrap_or_default(), ecx: u.next().unwrap_or_default(), eax: u.next().unwrap_or_default(), esp: u.next().unwrap_or_default(), esp_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
