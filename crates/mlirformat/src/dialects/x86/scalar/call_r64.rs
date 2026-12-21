//! `x86.call_r64`：`call`（寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use alloc::vec::Vec;

use mlircontext::{Ty, ValueId};

use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `call`
#[mlir::op(
    "x86.call_r64",
    generic_only,
    mcfmt = "FF /2 | 3E FF /2",
    asmfmt = "call r64 | notrack call r64",
    op_en = "M"
)]
#[derive(PartialEq)]
pub struct CallR64 {
    /// 第 1 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `rsp`
    pub rsp: ValueId,
    /// 隐式读（调用参数 / 返回值所在的物理寄存器）；汇编、机器码不打印
    pub implicit_uses: Vec<ValueId>,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 隐式写（返回值所在的物理寄存器）；汇编、机器码不打印
    #[dtype]
    pub implicit_defs: Vec<Ty>,
}

const ROLES: &[Role] = &[Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(64), 4)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for CallR64 {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.src1, self.rsp], enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.call_r64")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.call_r64")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), rsp: u.next().unwrap_or_default(), enc: v.enc, ..Self::default() })
    }
}
