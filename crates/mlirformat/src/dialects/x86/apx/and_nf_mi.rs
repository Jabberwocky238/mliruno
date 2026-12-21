//! `x86.and_nf_mi`：`and`（内存、立即数）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use mlircontext::ValueId;

use crate::dialects::x86::mem::{Addr, Mem};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, SsaCfg, mlir};

/// `and`
#[mlir::op(
    "x86.and_nf_mi",
    generic_only,
    mcfmt = "EVEX.128.66.MAP4.W0.NF 83 /4 ib | EVEX.128.66.MAP4.W0.NF 81 /4 iw | EVEX.128.MAP4.W0.NF 83 /4 ib | EVEX.128.MAP4.W0.NF 81 /4 id | EVEX.128.MAP4.W1.NF 81 /4 id | EVEX.128.MAP4.W1.NF 83 /4 ib | EVEX.128.MAP4.W0.NF 80 /4 ib",
    asmfmt = "{nf} and m16, imm16 | {nf} and m16, imm16 | {nf} and m32, imm32 | {nf} and m32, imm32 | {nf} and m64, imm64 | {nf} and m64, imm64 | {nf} and m8, imm8",
    op_en = "MI",
    disp8n = "1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndNfMi {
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
    /// 立即数
    #[attr]
    pub imm: i64,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
}

const ROLES: &[Role] = &[Role::Mem, Role::Imm];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[], defs: &[], kwb: false };

impl<'a> SdmInsn<'a> for AndNfMi {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { mem: Mem::of(self.base, self.index, &self.addr), msize: self.msize, imm: self.imm, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.and_nf_mi")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.and_nf_mi")?;
        Ok(Self { base: v.mem.base, index: v.mem.index, addr: v.mem.addr(), msize: v.msize, imm: v.imm, enc: v.enc, ..Self::default() })
    }
}
