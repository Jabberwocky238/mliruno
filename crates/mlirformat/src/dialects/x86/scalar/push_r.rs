//! `x86.push_r`：`push`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `push`
#[mlir::op(
    "x86.push_r",
    generic_only,
    mcfmt = "66 50+rd o16 | 50+rd o32 N.E.",
    asmfmt = "push r16 | push r32",
    op_en = "O"
)]
#[derive(PartialEq)]
pub struct PushR {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `esp`
    pub esp: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 隐式写的 `esp`
    #[dtype]
    pub esp_out: Gpr,
}

const ROLES: &[Role] = &[Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 4)], defs: &[(Opnd::R(32), 4)], kwb: false };

impl<'a> SdmInsn<'a> for PushR {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.esp_out.to_type()], uses: vec![self.src1, self.esp], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.push_r")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.push_r")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), esp: u.next().unwrap_or_default(), enc: v.enc, esp_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
