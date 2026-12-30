//! x86-64 自己的 llvm 内建函数选指令规则；与目标无关的（`memcpy`、`ctlz`、`bswap`、最值、饱和加减……）在
//! `conversions/isel/intr.rs`。只用 x86-64 基线指令（不假定 `lzcnt` / `tzcnt` / `popcnt`）。
//!
//! - 64 位前导 / 尾随零个数（[`clz`] / [`ctz`]，`ISel` 用）：`bsr` / `bsf`，源为零时 ZF = 1，`cmove` 换成 -1 / 64。
//! - 目标特性内建（[`X86Intrinsic`]）：`llvm.call_intrinsic "llvm.x86.…"` 直接选成对应的一条机器指令（调用它的函数带
//!   `target_feature`，指令一定可用），不逐道展开：`pshufb`、`pmulhuw`、`pmaddubsw`、`pclmulqdq`、`sha256msg1` / `sha256msg2` / `sha256rnds2`。
//! - `fabs`：与掩码相与清符号位。`maxnum` / `minnum` 的 NaN 规则与 `maxsd` / `minsd` 不同，还没做（规则不匹配）。

use crate::behaviors::IntForm;
use mlircontext::{OpId, ValueId, AttrData};
use mlirformat::dialects::llvm;
use mlirformat::dialects::x86;

use crate::behaviors::ISel as _;
use crate::passes::conversions::Cast;
use super::emit::{CC_E, Class, Emit, VV, xmm};
use crate::{Rewriter, Rule, RuleTable};

/// 64 位的前导零个数（源为 0 时 64）
pub(super) fn clz<W: IntForm>(e: &mut Emit<'_, '_, '_, W>, x: ValueId) -> ValueId {
    let b = e.op(&x86::BsrRr { src1: x, src2: x, dst: e.rd(), ..Default::default() });
    let (pos, zf) = (e.rw.ssa().op(b).results()[0], e.rw.ssa().op(b).results()[1]);
    let m1 = e.li(-1);
    let pos = e.select(zf, CC_E, m1, pos);
    let k = e.li(i64::from(e.bits() - 1));
    e.sub(k, pos)
}

/// 64 位的尾随零个数（源为 0 时 64）
pub(super) fn ctz<W: IntForm>(e: &mut Emit<'_, '_, '_, W>, x: ValueId) -> ValueId {
    let b = e.op(&x86::BsfRr { src1: x, src2: x, dst: e.rd(), ..Default::default() });
    let (pos, zf) = (e.rw.ssa().op(b).results()[0], e.rw.ssa().op(b).results()[1]);
    let k = e.li(i64::from(e.bits()));
    e.select(zf, CC_E, k, pos)
}

/// llvm.intr.fabs：清符号位
struct FAbs;

impl<'a> Rule<'a> for FAbs {
    type Root = llvm::FAbsOp;

    fn rewrite(&self, r: &llvm::FAbsOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(c) = Class::of(ctx, rw.ssa().value(r.in_).ty()).filter(|c| c.is_float()) else { return false };
        let mut e = Emit::new(rw, op);
        let Some(x) = e.get(r.in_) else { return false };
        let (fw, mask) = if c == Class::F32 { (crate::behaviors::FpWidth::F32, 0x7fff_ffff) } else { (crate::behaviors::FpWidth::F64, i64::MAX) };
        let m = crate::behaviors::FISel::fbits(&mut e, fw, mask);
        let v = e.v(&x86::AndpsRr { src1: x, src2: m, dst: VV, ..Default::default() });
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

/// `llvm.call_intrinsic "llvm.x86.…"`：x86 目标特性内建直接对应的机器指令（两地址：第 0 个源即结果）
struct X86Intrinsic;

impl<'a> Rule<'a> for X86Intrinsic {
    type Root = llvm::CallIntrinsicOp;

    fn rewrite(&self, r: &llvm::CallIntrinsicOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let AttrData::Str { text: lit, .. } = ctx.attr_data(r.intrin) else { return false };
        let Some(name) = ctx.sym_str(*lit).strip_prefix("llvm.x86.") else { return false };
        if r.results.len() != 1 || r.args.len() < 2 {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let (Some(a), Some(b)) = (e.get(r.args[0]), e.get(r.args[1])) else { return false };
        let v = match name {
            "ssse3.pshuf.b.128" => e.v(&x86::PshufbRr { src1: a, src2: b, dst: VV, ..Default::default() }),
            "sse2.pmulhu.w" => e.v(&x86::PmulhuwRr { src1: a, src2: b, dst: VV, ..Default::default() }),
            "ssse3.pmadd.ub.sw.128" => e.v(&x86::PmaddubswRr { src1: a, src2: b, dst: VV, ..Default::default() }),
            "pclmulqdq" => {
                let Some(imm) = r.args.get(2).and_then(|&k| e.const_int(ctx, k)) else { return false };
                e.v(&x86::PclmulqdqRri { src1: a, src2: b, imm: imm & 0xFF, dst: VV, ..Default::default() })
            }
            "sha256msg1" => e.v(&x86::Sha256msg1Rr { src1: a, src2: b, dst: VV, ..Default::default() }),
            "sha256msg2" => e.v(&x86::Sha256msg2Rr { src1: a, src2: b, dst: VV, ..Default::default() }),
            // 第三个源（两轮的 WK）固定在 xmm0
            "sha256rnds2" => {
                let Some(k) = r.args.get(2).and_then(|&k| e.get(k)) else { return false };
                let k0 = e.fmv_to(k, xmm(0));
                e.v(&x86::Sha256rnds2Rrf { src1: a, src2: b, xmm0: k0, dst: VV, ..Default::default() })
            }
            _ => return false,
        };
        Cast::replace(e.rw, op, &[v]);
        true
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(FAbs);
    t.add(X86Intrinsic);
}
