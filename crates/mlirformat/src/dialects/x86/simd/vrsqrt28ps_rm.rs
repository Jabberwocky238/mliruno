//! `x86.vrsqrt28ps_rm`：`vrsqrt28ps`（寄存器、内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vrsqrt28ps`
#[mlir::op(
    "x86.vrsqrt28ps_rm",
    generic_only,
    mcfmt = "EVEX.512.66.0F38.W0 CC /r",
    asmfmt = "vrsqrt28ps zmm1 {k1}{z}, m512/m32bcst",
    op_en = "RM",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vrsqrt28psRm {
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 写掩码（`!x86.k`）
    pub mask: Option<ValueId>,
    /// 合并掩码时目的寄存器的旧值
    pub merge: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 内存操作数广播（`{1toN}`）
    #[attr]
    pub bcst: bool,
    /// `{z}`：没选中的元素清零
    #[attr]
    pub zero: bool,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Mem];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Vrsqrt28psRm {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], mem: Mem::of(self.base, self.index, &self.addr), bcst: self.bcst, mask: self.mask, merge: self.merge, zero: self.zero, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vrsqrt28ps_rm")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vrsqrt28ps_rm")?;
        let mut t = v.defs.iter();
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), bcst: v.bcst, mask: v.mask, merge: v.merge, zero: v.zero, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
