//! `x86.neg_evex_m`：`neg`（内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags};
use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `neg`
#[mlir::op(
    "x86.neg_evex_m",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0 F7 /3 | EVEX.128.MAP4.W0 F7 /3 | EVEX.128.MAP4.W1 F7 /3 | EVEX.128.MAP4.W0 F6 /3",
    asmfmt = "{evex} neg m16 | {evex} neg m32 | {evex} neg m64 | {evex} neg m8",
    op_en = "M",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct NegEvexM {
    /// 内存操作数的基址
    pub base: Option<ValueId>,
    /// 内存操作数的变址
    pub index: Option<ValueId>,
    /// 内存操作数的倍数、位移等
    #[attr]
    pub addr: Addr,
    /// 内存宽度（字节；0：由寄存器定）
    #[attr]
    pub msize: u16,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Mem];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for NegEvexM {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.eflags.to_type()], mem: Mem::of(self.base, self.index, &self.addr), msize: self.msize, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.neg_evex_m")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.neg_evex_m")?;
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, enc: v.enc, eflags: Eflags, ..Self::default() })
    }
}
