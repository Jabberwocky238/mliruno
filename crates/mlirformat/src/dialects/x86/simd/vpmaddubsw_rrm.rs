//! `x86.vpmaddubsw_rrm`：`vpmaddubsw`（寄存器、寄存器、内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::vreg::Vreg;
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `vpmaddubsw`
#[mlir::op(
    "x86.vpmaddubsw_rrm",
    generic_only,
    mcfmt = "VEX.128.66.0F38.WIG 04 /r | VEX.256.66.0F38.WIG 04 /r | EVEX.128.66.0F38.W0 04 /r | EVEX.256.66.0F38.W0 04 /r | EVEX.512.66.0F38.W0 04 /r",
    asmfmt = "vpmaddubsw xmm1, xmm2, m128 | vpmaddubsw ymm1, ymm2, m256 | vpmaddubsw xmm1 {k1}{z}, xmm2, m128 | vpmaddubsw ymm1 {k1}{z}, ymm2, m256 | vpmaddubsw zmm1 {k1}{z}, zmm2, m512",
    op_en = "RVM",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpmaddubswRrm {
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
    /// `{z}`：没选中的元素清零
    #[attr]
    pub zero: bool,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 结果寄存器
    #[dtype]
    pub dst: Vreg,
}

const ROLES: &[Role] = &[Role::Def, Role::Use, Role::Mem];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for VpmaddubswRrm {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.dst.to_type()], uses: vec![self.src1], mem: Mem::of(self.base, self.index, &self.addr), mask: self.mask, merge: self.merge, zero: self.zero, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.vpmaddubsw_rrm")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.vpmaddubsw_rrm")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { src1: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), mask: v.mask, merge: v.merge, zero: v.zero, enc: v.enc, dst: t.next().and_then(|x| Vreg::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
