//! `x86.adc_fi`：`adc`（写死的操作数、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Eflags, Gpr};
use super::super::sdm::{Args, Decoded, Opnd, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `adc`
#[mlir::op(
    "x86.adc_fi",
    generic_only,
    mcfmt = "14 ib",
    asmfmt = "adc <al>, imm8",
    op_en = "FI"
)]
#[derive(PartialEq)]
pub struct AdcFi {
    /// 隐式读的 `al`
    pub al: ValueId,
    /// 读的条件标志
    pub flags: ValueId,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 隐式写的 `al`
    #[dtype]
    pub al_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Fixed, Role::Imm];

const FLAGS: Flags = Flags { read: true, write: true, uses: &[(Opnd::R(8), 0)], defs: &[(Opnd::R(8), 0)] };

impl<'a> SdmInsn<'a> for AdcFi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.al_out.to_type(), self.eflags.to_type()], uses: vec![self.al, self.flags], imm: self.imm, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.adc_fi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(Self::SDM, ROLES, FLAGS, d, ssa, p, "x86.adc_fi")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { al: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), imm: v.imm, al_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
