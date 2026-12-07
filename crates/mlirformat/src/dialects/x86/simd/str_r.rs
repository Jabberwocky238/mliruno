//! `x86.str_r`：`str`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use super::super::reg::Gpr;
use super::super::sdm::{Args, Decoded, SdmInsn, Track};
use super::super::vinsn::{Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `str`
#[mlir::op(
    "x86.str_r",
    generic_only,
    mcfmt = "REX.W 0F 00 /1",
    asmfmt = "str r64",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct StrR {
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Def];

impl<'a> SdmInsn<'a> for StrR {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], ..Vals::default() };
        args(ROLES, &v, ssa, "x86.str_r")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(Self::SDM, ROLES, d, ssa, p, "x86.str_r")?;
        let mut t = v.defs.iter();
        Ok(Self { dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
