//! complex 方言的规范化规则（MLIR `ComplexOps.cpp`）。

use mlircontext::{OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::{arith, complex};

use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(FoldComponentNegRe);
    t.add(FoldComponentNegIm);
    t.add(MergeComplexBitcast);
    t.add(MergeArithBitcast);
}

/// `v` 由 neg(create(a, b)) 定义时取出 (a, b)
fn neg_of_create(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<(ValueId, ValueId)> {
    let ssa = rw.ssa();
    let neg = ssa.op(ssa.value(v).defining_op()?).get::<complex::NegOp>()?;
    let create = ssa.op(ssa.value(neg.complex).defining_op()?).get::<complex::CreateOp>()?;
    Some((create.real, create.imaginary))
}

/// 用 `arith.negf(x)` 替换 `op`
fn replace_with_negf(rw: &mut Rewriter<'_, '_>, op: OpId, x: ValueId, ty: Ty) -> bool {
    let n = rw.create(
        &arith::NegF {
            operand: x,
            result: rw.ssa().cfg().interners().legacy_ty(&ty),
            ..Default::default()
        },
        op,
    );
    let v = rw.ssa().op(n).result(0);
    rw.replace(op, &[v]);
    true
}

/// re(neg(create(a, b))) → negf(a)（`FoldComponentNeg<ReOp, 0>`）
struct FoldComponentNegRe;

impl<'a> Rule<'a> for FoldComponentNegRe {
    type Root = complex::ReOp;

    fn rewrite(&self, r: &complex::ReOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((a, _)) = neg_of_create(rw, r.complex) else { return false };
        let ty = rw.ssa().cfg().interners().legacy_type(r.real).clone();
        replace_with_negf(rw, op, a, &ty)
    }
}

/// im(neg(create(a, b))) → negf(b)（`FoldComponentNeg<ImOp, 1>`）
struct FoldComponentNegIm;

impl<'a> Rule<'a> for FoldComponentNegIm {
    type Root = complex::ImOp;

    fn rewrite(&self, r: &complex::ImOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((_, b)) = neg_of_create(rw, r.complex) else { return false };
        let ty = rw.ssa().cfg().interners().legacy_type(r.imaginary).clone();
        replace_with_negf(rw, op, b, &ty)
    }
}

/// complex.bitcast(complex.bitcast(x)) → 两头有一个是复数时用 complex.bitcast，否则 arith.bitcast；
/// complex.bitcast(arith.bitcast(x)) → complex.bitcast(x)
struct MergeComplexBitcast;

impl<'a> Rule<'a> for MergeComplexBitcast {
    type Root = complex::BitcastOp;

    fn rewrite(&self, r: &complex::BitcastOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(d) = ssa.value(r.operand).defining_op() else { return false };
        let n = if let Some(inner) = ssa.op(d).get::<complex::BitcastOp>() {
            let result = ssa.cfg().interners().legacy_type(r.result).clone();
            if matches!(result, TypeData::Complex(_)) || matches!(ssa.value(inner.operand).ty(), TypeData::Complex(_)) {
                rw.create(
                    &complex::BitcastOp {
                        operand: inner.operand,
                        result: r.result,
                        ..Default::default()
                    },
                    op,
                )
            } else {
                rw.create(
                    &arith::Bitcast {
                        input: inner.operand,
                        out: rw.ssa().cfg().interners().legacy_ty(&result),
                        ..Default::default()
                    },
                    op,
                )
            }
        } else if let Some(inner) = ssa.op(d).get::<arith::Bitcast>() {
            rw.create(
                &complex::BitcastOp {
                    operand: inner.input,
                    result: r.result,
                    ..Default::default()
                },
                op,
            )
        } else {
            return false;
        };
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}

/// arith.bitcast(complex.bitcast(x)) → complex.bitcast(x)
struct MergeArithBitcast;

impl<'a> Rule<'a> for MergeArithBitcast {
    type Root = arith::Bitcast;

    fn rewrite(&self, r: &arith::Bitcast, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(inner) = ssa.value(r.input).defining_op().and_then(|d| ssa.op(d).get::<complex::BitcastOp>()) else {
            return false;
        };
        let result = r.out;
        let n = rw.create(
            &complex::BitcastOp {
                operand: inner.operand,
                result,
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().op(n).result(0);
        rw.replace(op, &[v]);
        true
    }
}
