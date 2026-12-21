//! `x86.shrd_evex_mrf`：`shrd`（内存、寄存器、写死的操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `shrd`
#[mlir::op(
    "x86.shrd_evex_mrf",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0 AD /r | EVEX.128.MAP4.W0 AD /r | EVEX.128.MAP4.W1 AD /r",
    asmfmt = "{evex} shrd m16, r16, <cl> | {evex} shrd m32, r32, <cl> | {evex} shrd m64, r64, <cl>",
    op_en = "MRF",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrdEvexMrf {
    /// 第 2 个操作数（读）
    pub src1: ValueId,
    /// 隐式读的 `cl`
    pub cl: ValueId,
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Mem, Role::Use, Role::Fixed];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(8), 1)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for ShrdEvexMrf {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], uses: vec![self.src1, self.cl], mem: Mem::of(self.base, self.index, &self.addr), enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.shrd_evex_mrf")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.shrd_evex_mrf")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { src1: u.next().unwrap_or_default(), cl: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
