//! `x86.xstore`：`xstore`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `xstore`
#[mlir::op(
    "x86.xstore",
    generic_only,
    mcfmt = "0F A7 C0 | 0F A7 C0",
    asmfmt = "xstore  | xstorerng ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Xstore {
    /// 隐式读的 `rdx`
    pub rdx: ValueId,
    /// 隐式读的 `rdi`
    pub rdi: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 隐式写的 `rax`
    #[dtype]
    pub rax_out: Gpr,
    /// 隐式写的 `rdi`
    #[dtype]
    pub rdi_out: Gpr,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(64), 2), (Opnd::R(64), 7)], defs: &[(Opnd::R(64), 0), (Opnd::R(64), 7)], kwb: false };

impl<'a> SdmInsn<'a> for Xstore {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rax_out.to_type(), self.rdi_out.to_type()], uses: vec![self.rdx, self.rdi], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.xstore")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.xstore")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { rdx: u.next().unwrap_or_default(), rdi: u.next().unwrap_or_default(), enc: v.enc, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), rdi_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
