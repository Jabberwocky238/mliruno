//! arith 方言的规范化规则：逐条照 MLIR `ArithCanonicalization.td`（DRR）与 `ArithOps.cpp` 的
//! `getCanonicalizationPatterns`（LLVM 23）。
//!
//! 照 DRR 生成代码的行为：匹配常量用 `m_Constant` 且只认整数标量（`IntegerAttr`）；改写时先建新常量、再建新 op，
//! 都插在根 op 之前，最后用新 op 的结果替换根 op。新建的常量不去重，留给驱动下一轮的预扫描。
//! 优先级是源模式里 op 的个数；同一根 op 的规则按 MLIR 登记的先后登记。

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{ApInt, Attribute, Const, Extended, OpId, Scalar, Str, Type, ValueId};
use mlirformat::dialects::arith::{self, CmpIPredicate};

use super::super::fold::has_flags;
use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(AddIAddConstant)
        .add(AddISubConstantRhs)
        .add(AddISubConstantLhs)
        .add(AddIMulNegativeOneRhs)
        .add(AddIMulNegativeOneLhs);
    t.add(SubIRhsAddConstant)
        .add(SubILhsAddConstant)
        .add(SubIRhsSubConstantRhs)
        .add(SubIRhsSubConstantLhs)
        .add(SubILhsSubConstantRhs)
        .add(SubILhsSubConstantLhs)
        .add(SubISubILhsRhsLhs);
    t.add(MulIMulIConstant);
    t.add(AndIAndIConstant);
    t.add(OrIOrIConstant);
    t.add(XOrIXOrIConstant).add(XOrINotCmpI);
}

// ---- 共用 ----

/// `v` 由常量 op 定义、值是整数标量时的值（DRR 的 `ConstantLikeMatcher APIntAttr`）
fn int_const(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<ApInt> {
    let k = Const::try_from(&rw.constant(v)?).ok()?;
    if k.elements || k.ty.int_width().is_none() {
        return None;
    }
    k.values[0].int()
}

/// 同上，并要求常量的类型就是 `ty`（DRR 的 `IntAttrTypeMatchesResult`）
fn int_const_of(rw: &Rewriter<'_, '_>, v: ValueId, ty: &Type<'_>) -> Option<ApInt> {
    let k = Const::try_from(&rw.constant(v)?).ok()?;
    if k.elements || k.ty != *ty || k.ty.int_width().is_none() {
        return None;
    }
    k.values[0].int()
}

/// `v` 是值全为 -1 的整数常量（标量或 splat：`getIntOrSplatIntValue(..)->isAllOnes()`）
fn is_all_ones(rw: &Rewriter<'_, '_>, v: ValueId) -> bool {
    let Some(k) = rw.constant(v).and_then(|a| Const::try_from(&a).ok()) else { return false };
    let Some(&first) = k.values.first() else { return false };
    k.values.iter().all(|x| *x == first) && first.int().is_some_and(ApInt::is_all_ones)
}

/// 在 `before` 之前新建值为 `k` 的 `arith.constant`，返回它的结果
fn constant(rw: &mut Rewriter<'_, '_>, k: Const<'static>, before: OpId) -> ValueId {
    let result = k.ty.clone();
    let c = rw.create(
        &arith::Constant {
            value: k.into(),
            result,
            ..Default::default()
        },
        before,
    );
    rw.ssa().result(c, 0)
}

/// 在 `before` 之前新建类型为 `ty`、值为 `v` 的整数标量常量
fn int_constant(rw: &mut Rewriter<'_, '_>, v: ApInt, ty: &Type<'static>, before: OpId) -> ValueId {
    constant(rw, Const::int(v, ty.clone()), before)
}

/// 溢出标志属性 `overflow<..>`（空为 `none`）
fn overflow(flags: &[&str]) -> Option<Attribute<'static>> {
    let body = if flags.is_empty() { String::from("<none>") } else { alloc::format!("<{}>", flags.join(", ")) };
    Some(Attribute::Extended {
        ext: Box::new(Extended {
            name: Str::from("arith.overflow"),
            body: Some(Str::from(body)),
            params: Vec::new(),
        }),
        ty: None,
    })
}

/// 两个 op 的溢出标志取交集（最保守的组合：MLIR 的 `mergeOverflowFlags`）
fn merge_overflow(a: &Option<Attribute<'_>>, b: &Option<Attribute<'_>>) -> Option<Attribute<'static>> {
    let both: Vec<&str> = ["nsw", "nuw"].into_iter().filter(|f| has_flags(a, &[f]) && has_flags(b, &[f])).collect();
    overflow(&both)
}

/// 新建 `addi(lhs, rhs)` 并替换根 `root`
fn replace_with_addi(rw: &mut Rewriter<'_, '_>, root: OpId, lhs: ValueId, rhs: ValueId, flags: Option<Attribute<'static>>, ty: &Type<'static>) -> bool {
    let n = rw.create(
        &arith::AddI {
            lhs,
            rhs,
            overflow_flags: flags,
            result: ty.clone(),
            ..Default::default()
        },
        root,
    );
    let r = rw.ssa().result(n, 0);
    rw.replace(root, &[r]);
    true
}

/// 新建 `subi(lhs, rhs)` 并替换根 `root`
fn replace_with_subi(rw: &mut Rewriter<'_, '_>, root: OpId, lhs: ValueId, rhs: ValueId, flags: Option<Attribute<'static>>, ty: &Type<'static>) -> bool {
    let n = rw.create(
        &arith::SubI {
            lhs,
            rhs,
            overflow_flags: flags,
            result: ty.clone(),
            ..Default::default()
        },
        root,
    );
    let r = rw.ssa().result(n, 0);
    rw.replace(root, &[r]);
    true
}

// ---- addi ----

/// addi(addi(x, c0), c1) → addi(x, c0 + c1)
struct AddIAddConstant;

impl<'a> Rule<'a> for AddIAddConstant {
    type Root = arith::AddI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::AddI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::AddI>(r.lhs) else { return false };
        let (Some(c0), Some(c1)) = (int_const(rw, inner.rhs), int_const(rw, r.rhs)) else { return false };
        let c = int_constant(rw, c0.add(c1), &r.result, op);
        replace_with_addi(rw, op, inner.lhs, c, merge_overflow(&inner.overflow_flags, &r.overflow_flags), &r.result)
    }
}

/// addi(subi(x, c0), c1) → addi(x, c1 - c0)
struct AddISubConstantRhs;

impl<'a> Rule<'a> for AddISubConstantRhs {
    type Root = arith::AddI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::AddI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::SubI>(r.lhs) else { return false };
        let (Some(c0), Some(c1)) = (int_const(rw, inner.rhs), int_const(rw, r.rhs)) else { return false };
        let c = int_constant(rw, c1.sub(c0), &r.result, op);
        replace_with_addi(rw, op, inner.lhs, c, merge_overflow(&inner.overflow_flags, &r.overflow_flags), &r.result)
    }
}

/// addi(subi(c0, x), c1) → subi(c0 + c1, x)
struct AddISubConstantLhs;

impl<'a> Rule<'a> for AddISubConstantLhs {
    type Root = arith::AddI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::AddI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::SubI>(r.lhs) else { return false };
        let (Some(c0), Some(c1)) = (int_const(rw, inner.lhs), int_const(rw, r.rhs)) else { return false };
        let c = int_constant(rw, c0.add(c1), &r.result, op);
        replace_with_subi(rw, op, c, inner.rhs, merge_overflow(&inner.overflow_flags, &r.overflow_flags), &r.result)
    }
}

/// addi(x, muli(y, -1)) → subi(x, y)
struct AddIMulNegativeOneRhs;

impl<'a> Rule<'a> for AddIMulNegativeOneRhs {
    type Root = arith::AddI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::AddI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(m) = rw.def::<arith::MulI>(r.rhs) else { return false };
        if !is_all_ones(rw, m.rhs) {
            return false;
        }
        replace_with_subi(rw, op, r.lhs, m.lhs, overflow(&[]), &r.result)
    }
}

/// addi(muli(x, -1), y) → subi(y, x)
struct AddIMulNegativeOneLhs;

impl<'a> Rule<'a> for AddIMulNegativeOneLhs {
    type Root = arith::AddI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::AddI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(m) = rw.def::<arith::MulI>(r.lhs) else { return false };
        if !is_all_ones(rw, m.rhs) {
            return false;
        }
        replace_with_subi(rw, op, r.rhs, m.lhs, overflow(&[]), &r.result)
    }
}

// ---- subi ----

/// subi(addi(x, c0), c1) → addi(x, c0 - c1)（MLIR 这里不保留溢出标志）
struct SubIRhsAddConstant;

impl<'a> Rule<'a> for SubIRhsAddConstant {
    type Root = arith::SubI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::AddI>(r.lhs) else { return false };
        let (Some(c0), Some(c1)) = (int_const(rw, inner.rhs), int_const(rw, r.rhs)) else { return false };
        let c = int_constant(rw, c0.sub(c1), &r.result, op);
        replace_with_addi(rw, op, inner.lhs, c, overflow(&[]), &r.result)
    }
}

/// subi(c1, addi(x, c0)) → subi(c1 - c0, x)
struct SubILhsAddConstant;

impl<'a> Rule<'a> for SubILhsAddConstant {
    type Root = arith::SubI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c1) = int_const(rw, r.lhs) else { return false };
        let Some(inner) = rw.def::<arith::AddI>(r.rhs) else { return false };
        let Some(c0) = int_const(rw, inner.rhs) else { return false };
        let c = int_constant(rw, c1.sub(c0), &r.result, op);
        replace_with_subi(rw, op, c, inner.lhs, merge_overflow(&inner.overflow_flags, &r.overflow_flags), &r.result)
    }
}

/// subi(subi(x, c0), c1) → subi(x, c0 + c1)
struct SubIRhsSubConstantRhs;

impl<'a> Rule<'a> for SubIRhsSubConstantRhs {
    type Root = arith::SubI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::SubI>(r.lhs) else { return false };
        let (Some(c0), Some(c1)) = (int_const(rw, inner.rhs), int_const(rw, r.rhs)) else { return false };
        let c = int_constant(rw, c0.add(c1), &r.result, op);
        replace_with_subi(rw, op, inner.lhs, c, merge_overflow(&inner.overflow_flags, &r.overflow_flags), &r.result)
    }
}

/// subi(subi(c0, x), c1) → subi(c0 - c1, x)
struct SubIRhsSubConstantLhs;

impl<'a> Rule<'a> for SubIRhsSubConstantLhs {
    type Root = arith::SubI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::SubI>(r.lhs) else { return false };
        let (Some(c0), Some(c1)) = (int_const(rw, inner.lhs), int_const(rw, r.rhs)) else { return false };
        let c = int_constant(rw, c0.sub(c1), &r.result, op);
        replace_with_subi(rw, op, c, inner.rhs, merge_overflow(&inner.overflow_flags, &r.overflow_flags), &r.result)
    }
}

/// subi(c1, subi(x, c0)) → subi(c0 + c1, x)
struct SubILhsSubConstantRhs;

impl<'a> Rule<'a> for SubILhsSubConstantRhs {
    type Root = arith::SubI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c1) = int_const(rw, r.lhs) else { return false };
        let Some(inner) = rw.def::<arith::SubI>(r.rhs) else { return false };
        let Some(c0) = int_const(rw, inner.rhs) else { return false };
        let c = int_constant(rw, c0.add(c1), &r.result, op);
        replace_with_subi(rw, op, c, inner.lhs, merge_overflow(&inner.overflow_flags, &r.overflow_flags), &r.result)
    }
}

/// subi(c1, subi(c0, x)) → addi(x, c1 - c0)
struct SubILhsSubConstantLhs;

impl<'a> Rule<'a> for SubILhsSubConstantLhs {
    type Root = arith::SubI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(c1) = int_const(rw, r.lhs) else { return false };
        let Some(inner) = rw.def::<arith::SubI>(r.rhs) else { return false };
        let Some(c0) = int_const(rw, inner.lhs) else { return false };
        let c = int_constant(rw, c1.sub(c0), &r.result, op);
        replace_with_addi(rw, op, inner.rhs, c, merge_overflow(&inner.overflow_flags, &r.overflow_flags), &r.result)
    }
}

/// subi(subi(a, b), a) → subi(0, b)
struct SubISubILhsRhsLhs;

impl<'a> Rule<'a> for SubISubILhsRhsLhs {
    type Root = arith::SubI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::SubI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::SubI>(r.lhs) else { return false };
        if inner.lhs != r.rhs {
            return false;
        }
        // 0 的类型取 b 的（vector / tensor 时是 splat）
        let ty = mlircontext::IntoStatic::into_static(rw.ssa().value_type(inner.rhs).clone());
        let shaped = ty.shaped().is_some();
        if shaped && ty.element_count().is_none() {
            return false;
        }
        let Some(z) = Scalar::zero(ty.element_type()) else { return false };
        let c = constant(
            rw,
            Const {
                ty,
                values: alloc::vec![z],
                elements: shaped,
            },
            op,
        );
        replace_with_subi(rw, op, c, inner.rhs, merge_overflow(&inner.overflow_flags, &r.overflow_flags), &r.result)
    }
}

// ---- muli ----

/// muli(muli(x, c0), c1) → muli(x, c0 * c1)
struct MulIMulIConstant;

impl<'a> Rule<'a> for MulIMulIConstant {
    type Root = arith::MulI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::MulI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::MulI>(r.lhs) else { return false };
        let (Some(c0), Some(c1)) = (int_const_of(rw, inner.rhs, &r.result), int_const_of(rw, r.rhs, &r.result)) else {
            return false;
        };
        let c = int_constant(rw, c0.mul(c1), &r.result, op);
        let n = rw.create(
            &arith::MulI {
                lhs: inner.lhs,
                rhs: c,
                overflow_flags: merge_overflow(&inner.overflow_flags, &r.overflow_flags),
                result: r.result.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().result(n, 0);
        rw.replace(op, &[v]);
        true
    }
}

// ---- 位运算 ----

/// andi(andi(x, c0), c1) → andi(x, c0 & c1)
struct AndIAndIConstant;

impl<'a> Rule<'a> for AndIAndIConstant {
    type Root = arith::AndI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::AndI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::AndI>(r.lhs) else { return false };
        let (Some(c0), Some(c1)) = (int_const_of(rw, inner.rhs, &r.result), int_const_of(rw, r.rhs, &r.result)) else {
            return false;
        };
        let c = int_constant(rw, c0.and(c1), &r.result, op);
        let n = rw.create(
            &arith::AndI {
                lhs: inner.lhs,
                rhs: c,
                result: r.result.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().result(n, 0);
        rw.replace(op, &[v]);
        true
    }
}

/// ori(ori(x, c0), c1) → ori(x, c0 | c1)
struct OrIOrIConstant;

impl<'a> Rule<'a> for OrIOrIConstant {
    type Root = arith::OrI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::OrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::OrI>(r.lhs) else { return false };
        let (Some(c0), Some(c1)) = (int_const_of(rw, inner.rhs, &r.result), int_const_of(rw, r.rhs, &r.result)) else {
            return false;
        };
        let c = int_constant(rw, c0.or(c1), &r.result, op);
        let n = rw.create(
            &arith::OrI {
                lhs: inner.lhs,
                rhs: c,
                result: r.result.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().result(n, 0);
        rw.replace(op, &[v]);
        true
    }
}

/// xori(xori(x, c0), c1) → xori(x, c0 ^ c1)
struct XOrIXOrIConstant;

impl<'a> Rule<'a> for XOrIXOrIConstant {
    type Root = arith::XOrI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::XOrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::XOrI>(r.lhs) else { return false };
        let (Some(c0), Some(c1)) = (int_const_of(rw, inner.rhs, &r.result), int_const_of(rw, r.rhs, &r.result)) else {
            return false;
        };
        let c = int_constant(rw, c0.xor(c1), &r.result, op);
        let n = rw.create(
            &arith::XOrI {
                lhs: inner.lhs,
                rhs: c,
                result: r.result.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().result(n, 0);
        rw.replace(op, &[v]);
        true
    }
}

/// 取反的比较谓词（MLIR 的 `invertPredicate`）
fn invert(p: CmpIPredicate) -> CmpIPredicate {
    use CmpIPredicate::*;
    match p {
        eq => ne,
        ne => eq,
        slt => sge,
        sge => slt,
        sle => sgt,
        sgt => sle,
        ult => uge,
        uge => ult,
        ule => ugt,
        ugt => ule,
    }
}

/// xori(cmpi(p, a, b), true) → cmpi(!p, a, b)
struct XOrINotCmpI;

impl<'a> Rule<'a> for XOrINotCmpI {
    type Root = arith::XOrI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::XOrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(cmp) = rw.def::<arith::CmpI>(r.lhs) else { return false };
        let i1 = Type::I1;
        if !int_const_of(rw, r.rhs, &i1).is_some_and(ApInt::is_one) {
            return false;
        }
        let n = rw.create(
            &arith::CmpI {
                predicate: invert(cmp.predicate),
                lhs: cmp.lhs,
                rhs: cmp.rhs,
                ty: cmp.ty.clone(),
                result: cmp.result.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().result(n, 0);
        rw.replace(op, &[v]);
        true
    }
}
