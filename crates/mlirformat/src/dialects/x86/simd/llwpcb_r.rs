//! `x86.llwpcb_r`：`llwpcb`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `llwpcb`
#[mlir::op(
    "x86.llwpcb_r",
    generic_only,
    mcfmt = "XOP.128.09.W0 12 /0 | XOP.128.09.W1 12 /0",
    asmfmt = "llwpcb r32 | llwpcb r64",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct LlwpcbR {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const ROLES: &[Role] = &[Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for LlwpcbR {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.src1], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.llwpcb_r")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.llwpcb_r")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), enc: v.enc, ..Self::default() })
    }
}
