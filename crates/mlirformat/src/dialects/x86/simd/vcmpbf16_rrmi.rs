//! `x86.vcmpbf16_rrmi`：`vcmpbf16`（寄存器、寄存器、内存、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Kreg;
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vcmpbf16`
#[mlir::op(
    "x86.vcmpbf16_rrmi",
    generic_only,
    mcfmt = "EVEX.128.F2.0F3A.W0 C2 /r ib | EVEX.256.F2.0F3A.W0 C2 /r ib | EVEX.512.F2.0F3A.W0 C2 /r ib",
    asmfmt = "vcmpbf16 k1 {k1}, xmm2, m128/m16bcst, imm8 | vcmpbf16 k1 {k1}, ymm2, m256/m16bcst, imm8 | vcmpbf16 k1 {k1}, zmm2, m512/m16bcst, imm8",
    op_en = "RVMI",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcmpbf16Rrmi {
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
    /// 内存操作数广播（`{1toN}`）
    #[attr]
    pub bcst: bool,
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Kreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Use, Role::Mem, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for Vcmpbf16Rrmi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1], mem: Mem::of(self.base, self.index, &self.addr), bcst: self.bcst, imm: self.imm, mask: self.mask, merge: self.merge, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vcmpbf16_rrmi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vcmpbf16_rrmi")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), bcst: v.bcst, imm: v.imm, mask: v.mask, merge: v.merge, enc: v.enc, dst: t.next().and_then(|x| Kreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
