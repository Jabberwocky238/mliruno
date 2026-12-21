//! `x86.ret_i`：`ret`（立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec::Vec;

use mlircontext::ValueId;

use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `ret`
#[mlir::op(
    "x86.ret_i",
    generic_only,
    mcfmt = "66 C2 iw o16 | C2 iw o32 N.E. | C2 iw o32",
    asmfmt = "{alt} ret imm16 | ret imm16 | ret imm16",
    op_en = "I",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct RetI {
    /// 隐式读（调用参数 / 返回值所在的物理寄存器）；汇编、机器码不打印
    pub implicit_uses: Vec<ValueId>,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const ROLES: &[Role] = &[Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for RetI {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.ret_i")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.ret_i")?;
        Ok(Self { imm: v.imm, enc: v.enc, ..Self::default() })
    }
}
