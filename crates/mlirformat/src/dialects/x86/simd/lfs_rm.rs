//! `x86.lfs_rm`：`lfs`（寄存器、内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use super::super::reg::Gpr;
use super::super::mem::{Addr, Mem};
use super::super::sdm::{Args, Decoded, SdmInsn, Track};
use super::super::vinsn::{Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `lfs`
#[mlir::op(
    "x86.lfs_rm",
    generic_only,
    mcfmt = "REX.W 0F B4 /r",
    asmfmt = "lfs r64, m",
    op_en = "RM",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LfsRm {
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 结果寄存器
    #[dtype]
    pub dst: Gpr,
}

const ROLES: &[Role] = &[Role::Def, Role::Mem];

impl<'a> SdmInsn<'a> for LfsRm {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], mem: Mem::of(self.base, self.index, &self.addr), ..Vals::default() };
        args(ROLES, &v, ssa, "x86.lfs_rm")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(Self::SDM, ROLES, d, ssa, p, "x86.lfs_rm")?;
        let mut t = v.defs.iter();
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), dst: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
