//! `x86.cfcmovne_rr32`：`cfcmovne`（寄存器、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::{Gpr};
use super::super::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use super::super::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `cfcmovne`
#[mlir::op(
    "x86.cfcmovne_rr32",
    generic_only,
    mcfmt = "EVEX.128.MAP4.W0.NF 45 /r | EVEX.128.MAP4.W0 45 /r (RM)",
    asmfmt = "cfcmovne r32, r32 | cfcmovne r32, r32",
    op_en = "MR"
)]
#[derive(PartialEq)]
pub struct CfcmovneRr32 {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 读的条件标志
    pub flags: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Def, Role::Use];

const FLAGS: Flags = Flags { read: true, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for CfcmovneRr32 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1, self.flags], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.cfcmovne_rr32")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.cfcmovne_rr32")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), flags: u.next().unwrap_or_default(), enc: v.enc, dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
