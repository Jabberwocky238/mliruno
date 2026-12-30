//! 两边都是 `i32` 零扩展的 `i64` 乘法选成 `umull`（`umaddl` 加零寄存器）：直接读两个 32 位源，不先零扩展。
//!
//! `mul` 的规则（优先级高于公共的整数二元运算）连同只给它用的 `zext` 一起选；那些 `zext` 先不转换
//! （[`RuleTable::defer`]），由这条规则删掉。乘法只被同块一个 `add` / `sub` 用时让给公共规则合成乘加。

use mlirformat::Shaped;
use crate::behaviors::{fused_mul};
use mlircontext::{OpId, ValueId, Context};
use mlirformat::dialects::llvm;

use crate::behaviors::ISel;
use super::emit::Emit;
use crate::{RuleRewriter, Rule, RuleTable};

/// `i64` 乘法 `mul` 能用 `umull`：两边各是 `i32` 的 `zext`（给出源与只被这次乘法用的 `zext`）或 0..=`u32::MAX` 的常量，
/// 且至少一边是 `zext`。只认源恰为 32 位的：更窄的源按约定是符号扩展的，低 32 位不等于零扩展的值
/// `umull` 的一边：还没转换的 `zext i32`（llvm 的源，只被这次乘法用时连 zext 一起删），或已经转换成 32 位零扩展的
/// 寄存器值（[`Emit::u32_src`]：转换会立即改接使用者，先转换了的 zext 按 llvm op 认不出）
#[derive(Clone, Copy)]
enum U32Src {
    Llvm(ValueId, Option<OpId>),
    Reg(ValueId),
}

fn mul_u32_parts(ctx: &Context, e: &Emit<'_, '_, '_>, mul: OpId) -> Option<[U32Src; 2]> {
    let ssa = e.ir();
    let m = ssa.op(mul).get::<llvm::MulOp>()?;
    if <Emit<'_, '_, '_> as ISel<'_, '_>>::width_of(ctx, m.res) != Some(64) {
        return None;
    }
    let part = |v: ValueId| -> Option<U32Src> {
        let d = ssa.value(v).defining_op()?;
        let z = ssa.op(d).get::<llvm::ZExtOp>()?;
        (Shaped::int_width_of(ssa.value(z.arg).ty(), ctx).map(|(w, _)| w) == Some(32)).then(|| U32Src::Llvm(z.arg, (ssa.value(v).uses().len() == 1).then_some(d)))
    };
    // 已转换的一边：类型转换的输入是目标的 32 位零扩展
    let cast_in = |v: ValueId| -> Option<ValueId> {
        let c = ssa.value(v).defining::<mlirformat::dialects::builtin::UnrealizedConversionCast>()?;
        match c.inputs[..] {
            [x] => Some(x),
            _ => None,
        }
    };
    let (pa, pb) = (part(m.lhs), part(m.rhs));
    let (ca, cb) = (cast_in(m.lhs), cast_in(m.rhs));
    let (lhs, rhs) = (m.lhs, m.rhs);
    let pa = pa.or_else(|| ca.and_then(|x| e.u32_src(ctx, x)).map(U32Src::Reg));
    let pb = pb.or_else(|| cb.and_then(|x| e.u32_src(ctx, x)).map(U32Src::Reg));
    let small = |k: Option<i64>| k.is_some_and(|k| (0..=i64::from(u32::MAX)).contains(&k));
    match (pa, pb) {
        (Some(a), Some(b)) => Some([a, b]),
        (Some(a), None) if small(e.const_int(ctx, rhs)) => Some([a, U32Src::Llvm(rhs, None)]),
        (None, Some(b)) if small(e.const_int(ctx, lhs)) => Some([U32Src::Llvm(lhs, None), b]),
        _ => None,
    }
}

/// 只被一次能用 `umull` 的乘法用到的 `zext`：留给乘法直接读源
fn deferred_zext(rw: &mut RuleRewriter<'_, '_>, op: OpId) -> bool {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let res = ssa.op(op).results()[0];
    let [u] = ssa.value(res).uses() else { return false };
    let user = u.op;
    if !ssa.op(user).is::<llvm::MulOp>() || fused_mul(rw, user, true).is_some() {
        return false;
    }
    mul_u32_parts(ctx, &Emit::new(rw, op), user).is_some_and(|p| p.iter().any(|s| matches!(*s, U32Src::Llvm(_, Some(z)) if z == op)))
}

/// `mul`：两边是 `i32` 的零扩展时 `umull`；否则交给公共规则
struct Umull;

impl<'a> Rule<'a> for Umull {
    type Root = llvm::MulOp;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, _: &llvm::MulOp, op: OpId, rw: &mut RuleRewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if fused_mul(rw, op, true).is_some() {
            return false;
        }
        let mut e = Emit::new(rw, op);
        let Some(parts) = mul_u32_parts(ctx, &e, op) else { return false };
        let mut regs = [ValueId::default(); 2];
        let mut dead = [None; 2];
        for (i, p) in parts.into_iter().enumerate() {
            regs[i] = match p {
                U32Src::Llvm(v, z) => {
                    dead[i] = z;
                    let Some(r) = e.get(v) else { return false };
                    r
                }
                U32Src::Reg(r) => r,
            };
        }
        let r = e.umull(regs[0], regs[1]);
        e.replace(op, &[r]);
        for z in dead.into_iter().flatten() {
            e.rw().erase(z);
        }
        true
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(Umull);
    t.defer::<llvm::ZExtOp>(move |op, rw| deferred_zext(rw, op));
}
