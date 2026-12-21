//! `x86.scasq_fq`：`scasq`（写死的操作数、串指令的内存）。由 `scripts/x86/gen_simd.py` 按 LLVM 的 X86 指令表生成，不要手改。

use alloc::vec;

use mlircontext::ValueId;

use crate::dialects::x86::reg::{Eflags, Gpr};
use crate::dialects::x86::sdm::{Args, Decoded, EncVariant, Opnd, SdmInsn, Track};
use crate::dialects::x86::vinsn::{Flags, Role, Vals, args, bind};
use crate::{ParseError, PrintError, Reg, SsaCfg, mlir};

/// `scasq`
#[mlir::op(
    "x86.scasq_fq",
    generic_only,
    mcfmt = "REX.W AF | F3 REX.W AF | F2 REX.W AF",
    asmfmt = "scasq <rax>, dstidx64 | rep scasq <rax>, dstidx64 | repne scasq <rax>, dstidx64",
    op_en = "FS"
)]
#[derive(PartialEq)]
pub struct ScasqFq {
    /// 隐式读的 `rax`
    pub rax: ValueId,
    /// 隐式读的 `edi`
    pub edi: ValueId,
    /// 源的段超越（0：不写；1..6 依次 `es` `cs` `ss` `ds` `fs` `gs`）
    #[attr]
    pub seg: u8,
    /// 地址宽度（0：64 位；32：`[esi]` / `[edi]`）
    #[attr]
    pub asize: u8,
    /// 编码变体（0：最短）
    #[attr]
    pub enc: EncVariant,
    /// 隐式写的 `edi`
    #[dtype]
    pub edi_out: Gpr,
    /// 条件标志结果
    #[dtype]
    pub eflags: Eflags,
}

const ROLES: &[Role] = &[Role::Fixed, Role::Str(1)];

const FLAGS: Flags = Flags { read: false, write: true, uses: &[(Opnd::R(64), 0), (Opnd::R(32), 7)], defs: &[(Opnd::R(32), 7)], kwb: false };

impl<'a> SdmInsn<'a> for ScasqFq {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        let v = Vals { defs: vec![self.edi_out.to_type(), self.eflags.to_type()], uses: vec![self.rax, self.edi], seg: self.seg, asize: self.asize, enc: self.enc, ..Vals::default() };
        args(ROLES, FLAGS, &v, ssa, "x86.scasq_fq")
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Result<Self, ParseError> {
        let v = bind(&p.sdm_rows(), ROLES, FLAGS, d, ssa, p, "x86.scasq_fq")?;
        let mut u = v.uses.iter().copied();
        let mut t = v.defs.iter();
        Ok(Self { rax: u.next().unwrap_or_default(), edi: u.next().unwrap_or_default(), seg: v.seg, asize: v.asize, enc: v.enc, edi_out: t.next().and_then(|x| Gpr::from_type(x).ok()).unwrap_or_default(), eflags: Eflags, ..Self::default() })
    }
}
