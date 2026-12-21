//! `x86.ret`：`ret`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec::Vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `ret`
#[mlir::op(
    "x86.ret",
    generic_only,
    mcfmt = "66 C3 o16 | C3 o32 N.E. | C3 o32",
    asmfmt = "ret  | ret  | ret ",
    op_en = "ZO",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct Ret {
    /// 隐式读（调用参数 / 返回值所在的物理寄存器）；汇编、机器码不打印
    pub implicit_uses: Vec<ValueId>,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Ret {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.ret")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.ret")?;
        Ok(Self { enc: v.enc, ..Self::default() })
    }
}
