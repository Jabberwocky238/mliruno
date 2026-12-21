//! `x86.lodsq_fq`：`lodsq`（写死的操作数、串指令的内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `lodsq`
#[mlir::op(
    "x86.lodsq_fq",
    generic_only,
    mcfmt = "REX.W AD | F3 REX.W AD | F2 REX.W AD",
    asmfmt = "lodsq <rax>, srcidx64 | rep lodsq <rax>, srcidx64 | repne lodsq <rax>, srcidx64",
    op_en = "FS"
)]
#[derive(PartialEq)]
pub struct LodsqFq {
    /// 隐式读的 `esi`
    pub esi: ValueId,
    /// 源的段超越（0：不写；1..6 依次 `es` `cs` `ss` `ds` `fs` `gs`）
    #[attr]
    pub seg: u8,
    /// 地址宽度（0：64 位；32：`[esi]` / `[edi]`）
    #[attr]
    pub asize: u8,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 隐式写的 `rax`
    #[dtype]
    pub rax_out: Gpr,
    /// 隐式写的 `esi`
    #[dtype]
    pub esi_out: Gpr,
}

const ROLES: &[Role] = &[Role::Fixed, Role::Str(0)];

const FLAGS: Flags = Flags { read: false, write: false, uses: &[(Opnd::R(32), 6)], defs: &[(Opnd::R(64), 0), (Opnd::R(32), 6)], kwb: false };

impl<'a> SdmInsn<'a> for LodsqFq {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.rax_out.to_type(), self.esi_out.to_type()], uses: vec![self.esi], seg: self.seg, asize: self.asize, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.lodsq_fq")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.lodsq_fq")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { esi: u.next().unwrap_or_default(), seg: v.seg, asize: v.asize, enc: v.enc, rax_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), esi_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), ..Self::default() })
    }
}
