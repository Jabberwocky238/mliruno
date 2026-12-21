//! `x86.popfq`：`popfq`（无操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `popfq`
#[mlir::op(
    "x86.popfq",
    generic_only,
    mcfmt = "9D o32 | 9D o32",
    asmfmt = "popfq  | popf ",
    op_en = "ZO"
)]
#[derive(PartialEq)]
pub struct Popfq {
    /// 隐式读的 `rsp`
    pub rsp: ValueId,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 隐式写的 `rsp`
    #[dtype]
    pub rsp_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(64), 4)], defs: &[(Opnd::R(64), 4)], kwb: false };

impl<'a> SdmInsn<'a> for Popfq {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rsp_out.to_type(), self.eflags.to_type()], uses: vec![self.rsp], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.popfq")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.popfq")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { rsp: u.next().unwrap_or_default(), enc: v.enc, rsp_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
