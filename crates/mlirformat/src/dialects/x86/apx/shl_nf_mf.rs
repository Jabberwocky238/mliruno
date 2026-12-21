//! `x86.shl_nf_mf`：`shl`（内存、写死的操作数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `shl`
#[mlir::op(
    "x86.shl_nf_mf",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0.NF D3 /4 | EVEX.128.MAP4.W0.NF D3 /4 | EVEX.128.MAP4.W1.NF D3 /4 | EVEX.128.MAP4.W0.NF D2 /4",
    asmfmt = "{nf} shl m16, <cl> | {nf} shl m32, <cl> | {nf} shl m64, <cl> | {nf} shl m8, <cl>",
    op_en = "MF",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShlNfMf {
    /// 隐式读的 `cl`
    pub cl: ValueId,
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
}

const ROLES: &[Role] = &[Role::Mem, Role::Fixed];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(8), 1)], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for ShlNfMf {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { uses: vec![self.cl], mem: Mem::of(self.base, self.index, &self.addr), msize: self.msize, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.shl_nf_mf")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.shl_nf_mf")?;
        let mut u = v.uses.iter().copied();
        Ok(Self { cl: u.next().unwrap_or_default(), base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, enc: v.enc, ..Self::default() })
    }
}
