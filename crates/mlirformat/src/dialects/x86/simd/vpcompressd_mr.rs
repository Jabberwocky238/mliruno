//! `x86.vpcompressd_mr`：`vpcompressd`（内存、寄存器）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `vpcompressd`
#[mlir::op(
    "x86.vpcompressd_mr",
    generic_only,
    mcfmt = "EVEX.128.66.0F38.W0 8B /r | EVEX.256.66.0F38.W0 8B /r | EVEX.512.66.0F38.W0 8B /r",
    asmfmt = "vpcompressd m128 {k1}, xmm2 | vpcompressd m256 {k1}, ymm2 | vpcompressd m512 {k1}, zmm2",
    op_en = "MR",
    disp8n = "4",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcompressdMr {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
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
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const ROLES: &[Role] = &[Role::Mem, Role::Use];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VpcompressdMr {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.src1], mem: Mem::of(self.base, self.index, &self.addr), mask: self.mask, merge: self.merge, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vpcompressd_mr")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vpcompressd_mr")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), mask: v.mask, merge: v.merge, enc: v.enc, ..Self::default() })
    }
}
