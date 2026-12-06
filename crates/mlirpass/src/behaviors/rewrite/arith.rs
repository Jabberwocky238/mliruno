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

use super::super::fold::{float_to_int, has_flags, int_to_float};
use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(AddIAddConstant)
        .add(AddISubConstantRhs)
        .add(AddISubConstantLhs)
        .add(AddIMulNegativeOneRhs)
        .add(AddIMulNegativeOneLhs);
    t.add(AddUIExtendedToAddI).add(SubUIExtendedToSubI);
    t.add(SubIRhsAddConstant)
        .add(SubILhsAddConstant)
        .add(SubIRhsSubConstantRhs)
        .add(SubIRhsSubConstantLhs)
        .add(SubILhsSubConstantRhs)
        .add(SubILhsSubConstantLhs)
        .add(SubISubILhsRhsLhs);
    t.add(MulIMulIConstant);
    t.add(MulSIExtendedToMulI).add(MulSIExtendedRhsOne).add(MulUIExtendedToMulI);
    t.add(XOrIXOrIConstant).add(XOrINotCmpI).add(XOrIOfExtUI).add(XOrIOfExtSI);
    t.add(SubFOfNegZero).add(MulFOfNegF).add(DivFOfNegF);
    t.add(CmpFIntToFPConst);
    t.add(ExtSIOfExtUI);
    t.add(TruncIExtSIToExtSI).add(TruncIExtUIToExtUI).add(TruncIShrSIToTrunciShrUI);
    t.add(TruncFSIToFPToSIToFP).add(TruncFUIToFPToUIToFP);
    t.add(AndIAndIConstant).add(AndOfExtUI).add(AndOfExtSI);
    t.add(OrIOrIConstant).add(OrOfExtUI).add(OrOfExtSI);
    t.add(UIToFPOfExtUI);
    t.add(SIToFPOfExtSI).add(SIToFPOfExtUI);
    t.add(IndexCastOfExtSI);
    t.add(IndexCastUIOfExtUI);
    t.add(BitcastOfBitcast);
    t.add(CmpIExtSI).add(CmpIExtUI);
    t.add(RedundantSelectFalse).add(RedundantSelectTrue).add(SelectNotCond).add(SelectI1ToNot);
    // select(cmpi p, a, b) 变 max / min：顺序照 MLIR 的登记（SelectCmpISgeToMaxSI, SelectCmpISgeToMinSI, ..）
    use CmpIPredicate::*;
    use MinMax::*;
    for (pred, to_max, to_min) in [
        (sge, false, true),
        (sgt, false, true),
        (sle, true, false),
        (slt, true, false),
        (uge, false, true),
        (ugt, false, true),
        (ule, true, false),
        (ult, true, false),
    ] {
        let (max, min) = if matches!(pred, sge | sgt | sle | slt) { (MaxSI, MinSI) } else { (MaxUI, MinUI) };
        t.add(SelectCmpIToMinMax { pred, swapped: to_max, op: max });
        t.add(SelectCmpIToMinMax { pred, swapped: to_min, op: min });
    }
    t.add(SelectToExtUI);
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
pub(super) fn invert(p: CmpIPredicate) -> CmpIPredicate {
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

// ---- 第二批：共用 ----

/// 值的类型（'static 副本）
fn ty_of(rw: &Rewriter<'_, '_>, v: ValueId) -> Type<'static> {
    mlircontext::IntoStatic::into_static(rw.ssa().value_type(v).clone())
}

/// 标量或元素的位宽（`getScalarOrElementWidth`）
fn elem_width(rw: &Rewriter<'_, '_>, v: ValueId) -> u32 {
    rw.ssa().value_type(v).bit_width().unwrap_or(0)
}

/// 两个值类型相同（DRR 的 `TypesMatch`）
fn same_type(rw: &Rewriter<'_, '_>, a: ValueId, b: ValueId) -> bool {
    rw.ssa().value_type(a) == rw.ssa().value_type(b)
}

/// `v` 是常量时的值（标量或 splat 取那个元素）
fn splat_of(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<Scalar> {
    let k = Const::try_from(&rw.constant(v)?).ok()?;
    let first = *k.values.first()?;
    k.values.iter().all(|x| *x == first).then_some(first)
}

/// 新建 op 并用它的结果替换根（单结果）
fn replace_with<T>(rw: &mut Rewriter<'_, '_>, root: OpId, t: &T) -> bool
where
    for<'b> T: mlircontext::Op<'b>,
{
    let n = rw.create(t, root);
    let v = rw.ssa().result(n, 0);
    rw.replace(root, &[v]);
    true
}

/// 新建 op（插在根之前），返回它的结果
fn make<T>(rw: &mut Rewriter<'_, '_>, root: OpId, t: &T) -> ValueId
where
    for<'b> T: mlircontext::Op<'b>,
{
    let n = rw.create(t, root);
    rw.ssa().result(n, 0)
}

/// 舍入方式没写（DRR 的 "default rounding mode"）
fn default_rounding(rm: Option<arith::RoundingMode>) -> bool {
    rm.is_none()
}

// ---- *_extended ----

/// addui_extended(x, y) → [addi(x, y), x]：进位结果没人用
struct AddUIExtendedToAddI;

impl<'a> Rule<'a> for AddUIExtendedToAddI {
    type Root = arith::AddUIExtended;

    fn rewrite(&self, r: &arith::AddUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !rw.ssa().uses(rw.ssa().result(op, 1)).is_empty() {
            return false;
        }
        let v = make(
            rw,
            op,
            &arith::AddI {
                lhs: r.lhs,
                rhs: r.rhs,
                overflow_flags: overflow(&[]),
                result: r.sum.clone(),
                ..Default::default()
            },
        );
        rw.replace(op, &[v, r.lhs]);
        true
    }
}

/// subui_extended(x, y) → [subi(x, y), x]：借位结果没人用
struct SubUIExtendedToSubI;

impl<'a> Rule<'a> for SubUIExtendedToSubI {
    type Root = arith::SubUIExtended;

    fn rewrite(&self, r: &arith::SubUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !rw.ssa().uses(rw.ssa().result(op, 1)).is_empty() {
            return false;
        }
        let v = make(
            rw,
            op,
            &arith::SubI {
                lhs: r.lhs,
                rhs: r.rhs,
                overflow_flags: overflow(&[]),
                result: r.diff.clone(),
                ..Default::default()
            },
        );
        rw.replace(op, &[v, r.lhs]);
        true
    }
}

/// mulsi_extended(x, y) → [muli(x, y), x]：高半部分没人用
struct MulSIExtendedToMulI;

impl<'a> Rule<'a> for MulSIExtendedToMulI {
    type Root = arith::MulSIExtended;

    fn rewrite(&self, r: &arith::MulSIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !rw.ssa().uses(rw.ssa().result(op, 1)).is_empty() {
            return false;
        }
        let v = make(
            rw,
            op,
            &arith::MulI {
                lhs: r.lhs,
                rhs: r.rhs,
                overflow_flags: overflow(&[]),
                result: r.low.clone(),
                ..Default::default()
            },
        );
        rw.replace(op, &[v, r.lhs]);
        true
    }
}

/// mulsi_extended(x, 1) → [x, extsi(cmpi slt, x, 0)]
struct MulSIExtendedRhsOne;

impl<'a> Rule<'a> for MulSIExtendedRhsOne {
    type Root = arith::MulSIExtended;

    fn rewrite(&self, r: &arith::MulSIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // 值为 1 且严格为正（i1 的 1 是 -1，不算）
        let Some(one) = splat_of(rw, r.rhs).and_then(Scalar::int) else { return false };
        if !(one.is_one() && one.width > 1) {
            return false;
        }
        let ty = ty_of(rw, r.lhs);
        let shaped = ty.shaped().is_some();
        let Some(z) = Scalar::zero(ty.element_type()) else { return false };
        if shaped && ty.element_count().is_none() {
            return false;
        }
        let zero = constant(
            rw,
            Const {
                ty: ty.clone(),
                values: alloc::vec![z],
                elements: shaped,
            },
            op,
        );
        let i1 = ty.with_element(Type::I1);
        let cmp = make(
            rw,
            op,
            &arith::CmpI {
                predicate: CmpIPredicate::slt,
                lhs: r.lhs,
                rhs: zero,
                ty: ty.clone(),
                result: i1.clone(),
                ..Default::default()
            },
        );
        let high = make(
            rw,
            op,
            &arith::ExtSI {
                input: cmp,
                in_ty: i1,
                out: r.high.clone(),
                ..Default::default()
            },
        );
        rw.replace(op, &[r.lhs, high]);
        true
    }
}

/// mului_extended(x, y) → [muli(x, y), x]：高半部分没人用
struct MulUIExtendedToMulI;

impl<'a> Rule<'a> for MulUIExtendedToMulI {
    type Root = arith::MulUIExtended;

    fn rewrite(&self, r: &arith::MulUIExtended, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !rw.ssa().uses(rw.ssa().result(op, 1)).is_empty() {
            return false;
        }
        let v = make(
            rw,
            op,
            &arith::MulI {
                lhs: r.lhs,
                rhs: r.rhs,
                overflow_flags: overflow(&[]),
                result: r.low.clone(),
                ..Default::default()
            },
        );
        rw.replace(op, &[v, r.lhs]);
        true
    }
}

// ---- 位运算与扩展 ----

/// 两边都是 extui / extsi 时取出被扩展的值与 nneg：(x, y, nneg_x, nneg_y)
fn both_extui(rw: &Rewriter<'_, '_>, a: ValueId, b: ValueId) -> Option<(ValueId, ValueId, bool, bool)> {
    let (ea, eb) = (rw.def::<arith::ExtUI>(a)?, rw.def::<arith::ExtUI>(b)?);
    same_type(rw, ea.input, eb.input).then_some((ea.input, eb.input, ea.non_neg, eb.non_neg))
}

fn both_extsi(rw: &Rewriter<'_, '_>, a: ValueId, b: ValueId) -> Option<(ValueId, ValueId)> {
    let (ea, eb) = (rw.def::<arith::ExtSI>(a)?, rw.def::<arith::ExtSI>(b)?);
    same_type(rw, ea.input, eb.input).then_some((ea.input, eb.input))
}

/// 位运算种类：在窄类型上新建同种运算
#[derive(Clone, Copy)]
enum Bitwise {
    And,
    Or,
    Xor,
}

fn bitwise(rw: &mut Rewriter<'_, '_>, root: OpId, k: Bitwise, x: ValueId, y: ValueId) -> ValueId {
    let result = ty_of(rw, x);
    match k {
        Bitwise::And => make(
            rw,
            root,
            &arith::AndI {
                lhs: x,
                rhs: y,
                result,
                ..Default::default()
            },
        ),
        Bitwise::Or => make(
            rw,
            root,
            &arith::OrI {
                lhs: x,
                rhs: y,
                result,
                ..Default::default()
            },
        ),
        Bitwise::Xor => make(
            rw,
            root,
            &arith::XOrI {
                lhs: x,
                rhs: y,
                result,
                ..Default::default()
            },
        ),
    }
}

/// op(extui(x), extui(y)) → extui(op(x, y))；nneg 由 `nneg` 合并
fn of_extui(rw: &mut Rewriter<'_, '_>, root: OpId, k: Bitwise, lhs: ValueId, rhs: ValueId, out: &Type<'static>, nneg: fn(bool, bool) -> bool) -> bool {
    let Some((x, y, n1, n2)) = both_extui(rw, lhs, rhs) else { return false };
    let v = bitwise(rw, root, k, x, y);
    let in_ty = ty_of(rw, v);
    replace_with(
        rw,
        root,
        &arith::ExtUI {
            input: v,
            non_neg: nneg(n1, n2),
            in_ty,
            out: out.clone(),
            ..Default::default()
        },
    )
}

/// op(extsi(x), extsi(y)) → extsi(op(x, y))
fn of_extsi(rw: &mut Rewriter<'_, '_>, root: OpId, k: Bitwise, lhs: ValueId, rhs: ValueId, out: &Type<'static>) -> bool {
    let Some((x, y)) = both_extsi(rw, lhs, rhs) else { return false };
    let v = bitwise(rw, root, k, x, y);
    let in_ty = ty_of(rw, v);
    replace_with(
        rw,
        root,
        &arith::ExtSI {
            input: v,
            in_ty,
            out: out.clone(),
            ..Default::default()
        },
    )
}

/// andi(extui(x), extui(y)) → extui(andi(x, y))：任一边 nneg，结果就 nneg
struct AndOfExtUI;

impl<'a> Rule<'a> for AndOfExtUI {
    type Root = arith::AndI;
    const BENEFIT: u16 = 3;

    fn rewrite(&self, r: &arith::AndI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        of_extui(rw, op, Bitwise::And, r.lhs, r.rhs, &r.result, |a, b| a || b)
    }
}

/// andi(extsi(x), extsi(y)) → extsi(andi(x, y))
struct AndOfExtSI;

impl<'a> Rule<'a> for AndOfExtSI {
    type Root = arith::AndI;
    const BENEFIT: u16 = 3;

    fn rewrite(&self, r: &arith::AndI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        of_extsi(rw, op, Bitwise::And, r.lhs, r.rhs, &r.result)
    }
}

/// ori(extui(x), extui(y)) → extui(ori(x, y))：两边都 nneg，结果才 nneg
struct OrOfExtUI;

impl<'a> Rule<'a> for OrOfExtUI {
    type Root = arith::OrI;
    const BENEFIT: u16 = 3;

    fn rewrite(&self, r: &arith::OrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        of_extui(rw, op, Bitwise::Or, r.lhs, r.rhs, &r.result, |a, b| a && b)
    }
}

/// ori(extsi(x), extsi(y)) → extsi(ori(x, y))
struct OrOfExtSI;

impl<'a> Rule<'a> for OrOfExtSI {
    type Root = arith::OrI;
    const BENEFIT: u16 = 3;

    fn rewrite(&self, r: &arith::OrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        of_extsi(rw, op, Bitwise::Or, r.lhs, r.rhs, &r.result)
    }
}

/// xori(extui(x), extui(y)) → extui(xori(x, y))：两边都 nneg，结果才 nneg
struct XOrIOfExtUI;

impl<'a> Rule<'a> for XOrIOfExtUI {
    type Root = arith::XOrI;
    const BENEFIT: u16 = 3;

    fn rewrite(&self, r: &arith::XOrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        of_extui(rw, op, Bitwise::Xor, r.lhs, r.rhs, &r.result, |a, b| a && b)
    }
}

/// xori(extsi(x), extsi(y)) → extsi(xori(x, y))
struct XOrIOfExtSI;

impl<'a> Rule<'a> for XOrIOfExtSI {
    type Root = arith::XOrI;
    const BENEFIT: u16 = 3;

    fn rewrite(&self, r: &arith::XOrI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        of_extsi(rw, op, Bitwise::Xor, r.lhs, r.rhs, &r.result)
    }
}

// ---- 扩展、截断、转换的组合 ----

/// extsi(extui(x)) → extui(x)
struct ExtSIOfExtUI;

impl<'a> Rule<'a> for ExtSIOfExtUI {
    type Root = arith::ExtSI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::ExtSI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(e) = rw.def::<arith::ExtUI>(r.input) else { return false };
        let in_ty = ty_of(rw, e.input);
        replace_with(
            rw,
            op,
            &arith::ExtUI {
                input: e.input,
                non_neg: e.non_neg,
                in_ty,
                out: r.out.clone(),
                ..Default::default()
            },
        )
    }
}

/// trunci(extsi(x)) → extsi(x)：只截掉了扩展出来的位
struct TruncIExtSIToExtSI;

impl<'a> Rule<'a> for TruncIExtSIToExtSI {
    type Root = arith::TruncI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::TruncI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(e) = rw.def::<arith::ExtSI>(r.input) else { return false };
        let (w_ext, w_tr, w_x) = (elem_width(rw, r.input), elem_width(rw, rw.ssa().result(op, 0)), elem_width(rw, e.input));
        if !(w_ext > w_tr && w_tr > 0 && w_tr > w_x && w_x > 0) {
            return false;
        }
        let in_ty = ty_of(rw, e.input);
        replace_with(
            rw,
            op,
            &arith::ExtSI {
                input: e.input,
                in_ty,
                out: r.out.clone(),
                ..Default::default()
            },
        )
    }
}

/// trunci(extui(x)) → extui(x)：只截掉了扩展出来的位
struct TruncIExtUIToExtUI;

impl<'a> Rule<'a> for TruncIExtUIToExtUI {
    type Root = arith::TruncI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::TruncI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(e) = rw.def::<arith::ExtUI>(r.input) else { return false };
        let (w_ext, w_tr, w_x) = (elem_width(rw, r.input), elem_width(rw, rw.ssa().result(op, 0)), elem_width(rw, e.input));
        if !(w_ext > w_tr && w_tr > 0 && w_tr > w_x && w_x > 0) {
            return false;
        }
        let in_ty = ty_of(rw, e.input);
        replace_with(
            rw,
            op,
            &arith::ExtUI {
                input: e.input,
                non_neg: e.non_neg,
                in_ty,
                out: r.out.clone(),
                ..Default::default()
            },
        )
    }
}

/// trunci(shrsi(x, c)) → trunci(shrui(x, c))：移位量恰好等于截掉的位数
struct TruncIShrSIToTrunciShrUI;

impl<'a> Rule<'a> for TruncIShrSIToTrunciShrUI {
    type Root = arith::TruncI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::TruncI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(sh) = rw.def::<arith::ShRSI>(r.input) else { return false };
        let Some(c) = rw.constant(sh.rhs) else { return false };
        let Some(amount) = splat_of(rw, sh.rhs).and_then(Scalar::int) else { return false };
        let diff = elem_width(rw, sh.lhs).wrapping_sub(elem_width(rw, rw.ssa().result(op, 0)));
        if amount.unsigned() != u128::from(diff) {
            return false;
        }
        // 移位量照原样再建一个常量
        let Ok(k) = Const::try_from(&c) else { return false };
        let c = constant(rw, k, op);
        let result = ty_of(rw, sh.lhs);
        let shr = make(
            rw,
            op,
            &arith::ShRUI {
                lhs: sh.lhs,
                rhs: c,
                is_exact: sh.is_exact,
                result,
                ..Default::default()
            },
        );
        let in_ty = ty_of(rw, shr);
        replace_with(
            rw,
            op,
            &arith::TruncI {
                input: shr,
                overflow_flags: r.overflow_flags.clone(),
                in_ty,
                out: r.out.clone(),
                ..Default::default()
            },
        )
    }
}

/// truncf(sitofp(x)) → sitofp(x)：默认舍入
struct TruncFSIToFPToSIToFP;

impl<'a> Rule<'a> for TruncFSIToFPToSIToFP {
    type Root = arith::TruncF;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::TruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(f) = rw.def::<arith::SIToFP>(r.input) else { return false };
        if !default_rounding(r.roundingmode) {
            return false;
        }
        let in_ty = ty_of(rw, f.input);
        replace_with(
            rw,
            op,
            &arith::SIToFP {
                input: f.input,
                in_ty,
                out: r.out.clone(),
                ..Default::default()
            },
        )
    }
}

/// truncf(uitofp(x)) → uitofp(x)：默认舍入
struct TruncFUIToFPToUIToFP;

impl<'a> Rule<'a> for TruncFUIToFPToUIToFP {
    type Root = arith::TruncF;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::TruncF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(f) = rw.def::<arith::UIToFP>(r.input) else { return false };
        if !default_rounding(r.roundingmode) {
            return false;
        }
        let in_ty = ty_of(rw, f.input);
        replace_with(
            rw,
            op,
            &arith::UIToFP {
                input: f.input,
                non_neg: f.non_neg,
                in_ty,
                out: r.out.clone(),
                ..Default::default()
            },
        )
    }
}

/// sitofp(extsi(x)) → sitofp(x)
struct SIToFPOfExtSI;

impl<'a> Rule<'a> for SIToFPOfExtSI {
    type Root = arith::SIToFP;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::SIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(e) = rw.def::<arith::ExtSI>(r.input) else { return false };
        let in_ty = ty_of(rw, e.input);
        replace_with(
            rw,
            op,
            &arith::SIToFP {
                input: e.input,
                in_ty,
                out: r.out.clone(),
                ..Default::default()
            },
        )
    }
}

/// sitofp(extui(x)) → uitofp(x)
struct SIToFPOfExtUI;

impl<'a> Rule<'a> for SIToFPOfExtUI {
    type Root = arith::SIToFP;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::SIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(e) = rw.def::<arith::ExtUI>(r.input) else { return false };
        let in_ty = ty_of(rw, e.input);
        replace_with(
            rw,
            op,
            &arith::UIToFP {
                input: e.input,
                non_neg: e.non_neg,
                in_ty,
                out: r.out.clone(),
                ..Default::default()
            },
        )
    }
}

/// uitofp(extui(x)) → uitofp(x)（nneg 取 extui 的）
struct UIToFPOfExtUI;

impl<'a> Rule<'a> for UIToFPOfExtUI {
    type Root = arith::UIToFP;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::UIToFP, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(e) = rw.def::<arith::ExtUI>(r.input) else { return false };
        let in_ty = ty_of(rw, e.input);
        replace_with(
            rw,
            op,
            &arith::UIToFP {
                input: e.input,
                non_neg: e.non_neg,
                in_ty,
                out: r.out.clone(),
                ..Default::default()
            },
        )
    }
}

/// index_cast(extsi(x)) → index_cast(x)
struct IndexCastOfExtSI;

impl<'a> Rule<'a> for IndexCastOfExtSI {
    type Root = arith::IndexCast;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::IndexCast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(e) = rw.def::<arith::ExtSI>(r.input) else { return false };
        let in_ty = ty_of(rw, e.input);
        replace_with(
            rw,
            op,
            &arith::IndexCast {
                input: e.input,
                in_ty,
                out: r.out.clone(),
                ..Default::default()
            },
        )
    }
}

/// index_castui(extui(x)) → index_castui(x)（nneg 取 extui 的）
struct IndexCastUIOfExtUI;

impl<'a> Rule<'a> for IndexCastUIOfExtUI {
    type Root = arith::IndexCastUI;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::IndexCastUI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(e) = rw.def::<arith::ExtUI>(r.input) else { return false };
        let in_ty = ty_of(rw, e.input);
        replace_with(
            rw,
            op,
            &arith::IndexCastUI {
                input: e.input,
                non_neg: e.non_neg,
                in_ty,
                out: r.out.clone(),
                ..Default::default()
            },
        )
    }
}

/// bitcast(bitcast(x)) → bitcast(x)
struct BitcastOfBitcast;

impl<'a> Rule<'a> for BitcastOfBitcast {
    type Root = arith::Bitcast;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::Bitcast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(b) = rw.def::<arith::Bitcast>(r.input) else { return false };
        let in_ty = ty_of(rw, b.input);
        replace_with(
            rw,
            op,
            &arith::Bitcast {
                input: b.input,
                in_ty,
                out: r.out.clone(),
                ..Default::default()
            },
        )
    }
}

// ---- 比较 ----

/// cmpi(eq / ne, ext a, ext b) → cmpi(eq / ne, a, b)（同种扩展、a 与 b 同类型）
fn cmpi_of_ext(rw: &mut Rewriter<'_, '_>, r: &arith::CmpI, op: OpId, ab: Option<(ValueId, ValueId)>) -> bool {
    let Some((a, b)) = ab else { return false };
    if !matches!(r.predicate, CmpIPredicate::eq | CmpIPredicate::ne) || !same_type(rw, a, b) {
        return false;
    }
    let ty = ty_of(rw, a);
    replace_with(
        rw,
        op,
        &arith::CmpI {
            predicate: r.predicate,
            lhs: a,
            rhs: b,
            ty,
            result: r.result.clone(),
            ..Default::default()
        },
    )
}

struct CmpIExtSI;

impl<'a> Rule<'a> for CmpIExtSI {
    type Root = arith::CmpI;
    const BENEFIT: u16 = 3;

    fn rewrite(&self, r: &arith::CmpI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ab = rw.def::<arith::ExtSI>(r.lhs).zip(rw.def::<arith::ExtSI>(r.rhs)).map(|(a, b)| (a.input, b.input));
        cmpi_of_ext(rw, r, op, ab)
    }
}

struct CmpIExtUI;

impl<'a> Rule<'a> for CmpIExtUI {
    type Root = arith::CmpI;
    const BENEFIT: u16 = 3;

    fn rewrite(&self, r: &arith::CmpI, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ab = rw.def::<arith::ExtUI>(r.lhs).zip(rw.def::<arith::ExtUI>(r.rhs)).map(|(a, b)| (a.input, b.input));
        cmpi_of_ext(rw, r, op, ab)
    }
}

// ---- 浮点取负 ----

/// subf(-0.0, x) → negf(x)：默认舍入
struct SubFOfNegZero;

impl<'a> Rule<'a> for SubFOfNegZero {
    type Root = arith::SubF;

    fn rewrite(&self, r: &arith::SubF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let neg_zero = splat_of(rw, r.lhs).and_then(Scalar::float).is_some_and(|f| f.is_zero() && f.is_negative());
        if !neg_zero || !default_rounding(r.roundingmode) {
            return false;
        }
        replace_with(
            rw,
            op,
            &arith::NegF {
                operand: r.rhs,
                fastmath: r.fastmath.clone(),
                result: r.result.clone(),
                ..Default::default()
            },
        )
    }
}

/// mulf(negf(x), negf(y)) → mulf(x, y)：默认舍入
struct MulFOfNegF;

impl<'a> Rule<'a> for MulFOfNegF {
    type Root = arith::MulF;
    const BENEFIT: u16 = 3;

    fn rewrite(&self, r: &arith::MulF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(a), Some(b)) = (rw.def::<arith::NegF>(r.lhs), rw.def::<arith::NegF>(r.rhs)) else {
            return false;
        };
        if !same_type(rw, a.operand, b.operand) || !default_rounding(r.roundingmode) {
            return false;
        }
        replace_with(
            rw,
            op,
            &arith::MulF {
                lhs: a.operand,
                rhs: b.operand,
                fastmath: r.fastmath.clone(),
                roundingmode: r.roundingmode,
                result: r.result.clone(),
                ..Default::default()
            },
        )
    }
}

/// divf(negf(x), negf(y)) → divf(x, y)：默认舍入
struct DivFOfNegF;

impl<'a> Rule<'a> for DivFOfNegF {
    type Root = arith::DivF;
    const BENEFIT: u16 = 3;

    fn rewrite(&self, r: &arith::DivF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let (Some(a), Some(b)) = (rw.def::<arith::NegF>(r.lhs), rw.def::<arith::NegF>(r.rhs)) else {
            return false;
        };
        if !same_type(rw, a.operand, b.operand) || !default_rounding(r.roundingmode) {
            return false;
        }
        replace_with(
            rw,
            op,
            &arith::DivF {
                lhs: a.operand,
                rhs: b.operand,
                fastmath: r.fastmath.clone(),
                roundingmode: r.roundingmode,
                result: r.result.clone(),
                ..Default::default()
            },
        )
    }
}

// ---- select ----

/// 新建 select（条件类型取条件值的）并替换根
fn replace_with_select(rw: &mut Rewriter<'_, '_>, root: OpId, condition: ValueId, t: ValueId, f: ValueId, result: &Type<'static>) -> bool {
    let condition_ty = ty_of(rw, condition);
    replace_with(
        rw,
        root,
        &arith::Select {
            condition,
            true_value: t,
            false_value: f,
            condition_ty,
            result: result.clone(),
            ..Default::default()
        },
    )
}

/// select(p, a, select(p, b, c)) → select(p, a, c)
struct RedundantSelectFalse;

impl<'a> Rule<'a> for RedundantSelectFalse {
    type Root = arith::Select;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::Select>(r.false_value) else { return false };
        if inner.condition != r.condition {
            return false;
        }
        replace_with_select(rw, op, r.condition, r.true_value, inner.false_value, &r.result)
    }
}

/// select(p, select(p, a, b), c) → select(p, a, c)
struct RedundantSelectTrue;

impl<'a> Rule<'a> for RedundantSelectTrue {
    type Root = arith::Select;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(inner) = rw.def::<arith::Select>(r.true_value) else { return false };
        if inner.condition != r.condition {
            return false;
        }
        replace_with_select(rw, op, r.condition, inner.true_value, r.false_value, &r.result)
    }
}

/// select(xori(p, -1), a, b) → select(p, b, a)
struct SelectNotCond;

impl<'a> Rule<'a> for SelectNotCond {
    type Root = arith::Select;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(x) = rw.def::<arith::XOrI>(r.condition) else { return false };
        // DRR 先要求是整数标量常量，再要求全 1
        if int_const(rw, x.rhs).is_none() || !is_all_ones(rw, x.rhs) {
            return false;
        }
        replace_with_select(rw, op, x.lhs, r.false_value, r.true_value, &r.result)
    }
}

/// select(p, false, true) → xori(p, true)
struct SelectI1ToNot;

impl<'a> Rule<'a> for SelectI1ToNot {
    type Root = arith::Select;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let i1 = Type::I1;
        let (Some(t), Some(f)) = (int_const_of(rw, r.true_value, &i1), int_const_of(rw, r.false_value, &i1)) else {
            return false;
        };
        if !(t.is_zero() && f.is_one()) {
            return false;
        }
        let one = int_constant(rw, ApInt::new(1, 1), &i1, op);
        let result = ty_of(rw, r.condition);
        replace_with(
            rw,
            op,
            &arith::XOrI {
                lhs: r.condition,
                rhs: one,
                result,
                ..Default::default()
            },
        )
    }
}

/// 整数最大最小 op 的种类
#[derive(Clone, Copy)]
enum MinMax {
    MaxSI,
    MinSI,
    MaxUI,
    MinUI,
}

/// select(cmpi p, a, b), a, b → max/min(a, b)；`swapped`：两支是 (b, a)
struct SelectCmpIToMinMax {
    pred: CmpIPredicate,
    swapped: bool,
    op: MinMax,
}

impl<'a> Rule<'a> for SelectCmpIToMinMax {
    type Root = arith::Select;
    const BENEFIT: u16 = 2;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(cmp) = rw.def::<arith::CmpI>(r.condition) else { return false };
        let (a, b) = (cmp.lhs, cmp.rhs);
        let branches = if self.swapped { (b, a) } else { (a, b) };
        if cmp.predicate != self.pred || (r.true_value, r.false_value) != branches {
            return false;
        }
        let result = r.result.clone();
        match self.op {
            MinMax::MaxSI => replace_with(
                rw,
                op,
                &arith::MaxSI {
                    lhs: a,
                    rhs: b,
                    result,
                    ..Default::default()
                },
            ),
            MinMax::MinSI => replace_with(
                rw,
                op,
                &arith::MinSI {
                    lhs: a,
                    rhs: b,
                    result,
                    ..Default::default()
                },
            ),
            MinMax::MaxUI => replace_with(
                rw,
                op,
                &arith::MaxUI {
                    lhs: a,
                    rhs: b,
                    result,
                    ..Default::default()
                },
            ),
            MinMax::MinUI => replace_with(
                rw,
                op,
                &arith::MinUI {
                    lhs: a,
                    rhs: b,
                    result,
                    ..Default::default()
                },
            ),
        }
    }
}

/// select(p, 1, 0) → extui(p)；select(p, 0, 1) → extui(xori(p, true))：结果是 i1 以外的整数标量
struct SelectToExtUI;

impl<'a> Rule<'a> for SelectToExtUI {
    type Root = arith::Select;

    fn rewrite(&self, r: &arith::Select, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !matches!(r.result, Type::Integer { width, .. } if width != 1) {
            return false;
        }
        let int = |rw: &Rewriter<'_, '_>, v| splat_of(rw, v).and_then(Scalar::int);
        let (t, f) = (int(rw, r.true_value), int(rw, r.false_value));
        let cond_ty = ty_of(rw, r.condition);
        if t.is_some_and(ApInt::is_one) && f.is_some_and(ApInt::is_zero) {
            return replace_with(
                rw,
                op,
                &arith::ExtUI {
                    input: r.condition,
                    in_ty: cond_ty,
                    out: r.result.clone(),
                    ..Default::default()
                },
            );
        }
        if t.is_some_and(ApInt::is_zero) && f.is_some_and(ApInt::is_one) {
            let one = int_constant(rw, ApInt::new(1, 1), &cond_ty, op);
            let not = make(
                rw,
                op,
                &arith::XOrI {
                    lhs: r.condition,
                    rhs: one,
                    result: cond_ty.clone(),
                    ..Default::default()
                },
            );
            return replace_with(
                rw,
                op,
                &arith::ExtUI {
                    input: not,
                    in_ty: cond_ty,
                    out: r.result.clone(),
                    ..Default::default()
                },
            );
        }
        false
    }
}

// ---- cmpf(int → fp, 常量) ----

/// `ilogb`：以 2 为底的指数
enum Logb {
    Zero,
    Inf,
    Exp(i32),
}

fn ilogb(x: mlircontext::ApFloat) -> Logb {
    let v = x.to_f64().abs();
    if v == 0.0 {
        return Logb::Zero;
    }
    if v.is_infinite() {
        return Logb::Inf;
    }
    let bits = v.to_bits();
    match ((bits >> 52) & 0x7ff) as i32 {
        // f64 的次正规数
        0 => Logb::Exp(63 - (bits & ((1 << 52) - 1)).leading_zeros() as i32 - 1074),
        e => Logb::Exp(e - 1023),
    }
}

/// 浮点格式的尾数位数（含隐含位）与最大有限值的指数；只列常用格式，其余不处理
fn mantissa(kind: mlircontext::FloatKind) -> Option<(u32, i32)> {
    use mlircontext::FloatKind::*;
    Some(match kind {
        F16 => (11, 15),
        BF16 => (8, 127),
        TF32 => (11, 127),
        F32 => (24, 127),
        F64 => (53, 1023),
        _ => return None,
    })
}

/// 浮点比较谓词对应的整数谓词（有序、无序同样对待）；ord / uno / false / true 没有
fn int_predicate(p: arith::CmpFPredicate, unsigned: bool) -> Option<CmpIPredicate> {
    use CmpIPredicate::*;
    use arith::CmpFPredicate as F;
    Some(match p {
        F::ueq | F::oeq => eq,
        F::ugt | F::ogt => {
            if unsigned {
                ugt
            } else {
                sgt
            }
        }
        F::uge | F::oge => {
            if unsigned {
                uge
            } else {
                sge
            }
        }
        F::ult | F::olt => {
            if unsigned {
                ult
            } else {
                slt
            }
        }
        F::ule | F::ole => {
            if unsigned {
                ule
            } else {
                sle
            }
        }
        F::une | F::one => ne,
        _ => return None,
    })
}

/// cmpf(p, sitofp / uitofp(x), c) → cmpi(p', x, c')，或直接得出真假（MLIR 的 `CmpFIntToFPConst`）
struct CmpFIntToFPConst;

impl CmpFIntToFPConst {
    fn constant_bool(rw: &mut Rewriter<'_, '_>, op: OpId, b: bool) -> bool {
        let c = int_constant(rw, ApInt::new(1, i128::from(b)), &Type::I1, op);
        rw.replace(op, &[c]);
        true
    }
}

impl<'a> Rule<'a> for CmpFIntToFPConst {
    type Root = arith::CmpF;

    fn rewrite(&self, r: &arith::CmpF, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        use CmpIPredicate::*;
        let Some(k) = rw.constant(r.rhs).and_then(|a| Const::try_from(&a).ok()) else { return false };
        if k.elements {
            return false;
        }
        let Some(rhs) = k.values[0].float() else { return false };
        if rhs.is_nan() {
            return false;
        }
        let Some((mant, max_exp)) = mantissa(rhs.kind) else { return false };
        let (unsigned, x) = if let Some(s) = rw.def::<arith::SIToFP>(r.lhs) {
            (false, s.input)
        } else if let Some(u) = rw.def::<arith::UIToFP>(r.lhs) {
            (true, u.input)
        } else {
            return false;
        };
        let int_ty = ty_of(rw, x);
        let Type::Integer { width: w, .. } = int_ty else { return false };
        let value_bits = if unsigned { w } else { w - 1 } as i32;
        // 整数比尾数宽：转换会丢精度，丢的精度可能影响比较时不做
        if w > mant {
            match ilogb(rhs) {
                Logb::Inf if max_exp < value_bits => return false,
                Logb::Exp(e) if mant as i32 <= e && e <= value_bits => return false,
                _ => {}
            }
        }
        let mut pred = match r.predicate {
            // 整数转来的浮点不会是 NaN
            arith::CmpFPredicate::ord => return Self::constant_bool(rw, op, true),
            arith::CmpFPredicate::uno => return Self::constant_bool(rw, op, false),
            p => match int_predicate(p, unsigned) {
                Some(p) => p,
                None => return false,
            },
        };
        let to_float = |v: ApInt| {
            if unsigned {
                int_to_float(false, v.unsigned(), rhs.kind)
            } else {
                int_to_float(v.signed() < 0, v.signed().unsigned_abs(), rhs.kind)
            }
        };
        let less = |a: mlircontext::ApFloat, b: mlircontext::ApFloat| a.compare(b) == Some(core::cmp::Ordering::Less);
        // 常量超出整数的范围：结果是定的
        let (max, min) = if unsigned {
            (ApInt::all_ones(w), ApInt::zero(w))
        } else {
            (ApInt::signed_max(w), ApInt::signed_min(w))
        };
        let Some(max_f) = to_float(max) else { return false };
        if less(max_f, rhs) {
            return Self::constant_bool(rw, op, matches!(pred, ne | slt | sle | ult | ule));
        }
        let Some(min_f) = to_float(min) else { return false };
        if less(rhs, min_f) {
            return Self::constant_bool(rw, op, matches!(pred, ne | sgt | sge | ugt | uge));
        }
        // 向零取整成整数；转不了（无效）不做
        let Some(n) = float_to_int(rhs, w, !unsigned) else { return false };
        // 常量带小数：调整谓词（n 是向零取整的结果）。0 不算（-0.0 不是小数）
        if !rhs.is_zero() && to_float(n).is_none_or(|f| f.compare(rhs) != Some(core::cmp::Ordering::Equal)) {
            let neg = rhs.is_negative();
            match pred {
                ne => return Self::constant_bool(rw, op, true),
                eq => return Self::constant_bool(rw, op, false),
                ule if neg => return Self::constant_bool(rw, op, false),
                sle if neg => pred = slt,
                ult if neg => return Self::constant_bool(rw, op, false),
                ult => pred = ule,
                slt if !neg => pred = sle,
                ugt if neg => return Self::constant_bool(rw, op, true),
                sgt if neg => pred = sge,
                uge if neg => return Self::constant_bool(rw, op, true),
                uge => pred = ugt,
                sge if !neg => pred = sgt,
                _ => {}
            }
        }
        let c = int_constant(rw, n, &int_ty, op);
        replace_with(
            rw,
            op,
            &arith::CmpI {
                predicate: pred,
                lhs: x,
                rhs: c,
                ty: int_ty.clone(),
                result: Type::I1,
                ..Default::default()
            },
        )
    }
}
