//! `LowerVectorMask`：`vector.mask` 包着的有副作用的 op 改成它自己带掩码的形式（MLIR 的 `-lower-vector-mask`，
//! `LowerVectorMask.cpp`），在贪心驱动里跑，另带 `vector.mask` 的规范化（空的、全真掩码的去掉）。
//!
//! - `vector.transfer_read`（`vector.mask` 不带 passthru 时）、`vector.transfer_write`：掩码移进 op 自己的掩码操作数；
//! - `vector.gather`：掩码换成外层的，passthru 取外层的（没有就是全 0 常量）。

use alloc::vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Sym, Ty, TypeData};
use mlirformat::dialects::{arith, vector};
use StaticSingleAssignment;

use crate::behaviors::register_mask_folds;
use crate::{Canonicalize, Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// lower-vector-mask
pub struct LowerVectorMask {
    driver: Canonicalize,
}

impl Default for LowerVectorMask {
    fn default() -> Self {
        let mut rules = RuleTable::new();
        rules.add(MaskedTransferRead).add(MaskedTransferWrite).add(MaskedGather);
        register_mask_folds(&mut rules);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl LowerVectorMask {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for LowerVectorMask {
    fn name(&self) -> &str {
        "lower-vector-mask"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

/// `vector.mask` 里包着的那个 op
fn inner(rw: &Rewriter<'_, '_>, m: &vector::MaskOp) -> Option<OpId> {
    let b = *rw.ssa().region(m.mask_region).blocks().first()?;
    let o = rw.ssa().block(b).first_op()?;
    (!rw.ssa().op(o).is::<vector::YieldOp>()).then_some(o)
}

/// `vector.mask { transfer_read }` → 带掩码的 `transfer_read`（MLIR `MaskedTransferReadOpPattern`）
struct MaskedTransferRead;

impl<'a> Rule<'a> for MaskedTransferRead {
    type Root = vector::MaskOp;

    fn rewrite(&self, m: &vector::MaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(i) = inner(rw, m) else { return false };
        let Some(r) = rw.ssa().op(i).get::<vector::TransferReadOp>() else { return false };
        if !m.passthru.is_empty() {
            return false;
        }
        let v = rw.create_value(&vector::TransferReadOp { mask: vec![m.mask], ..r }, op);
        rw.replace(op, &[v]);
        true
    }
}

/// `vector.mask { transfer_write }` → 带掩码的 `transfer_write`（MLIR `MaskedTransferWriteOpPattern`）
struct MaskedTransferWrite;

impl<'a> Rule<'a> for MaskedTransferWrite {
    type Root = vector::MaskOp;

    fn rewrite(&self, m: &vector::MaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(i) = inner(rw, m) else { return false };
        let Some(w) = rw.ssa().op(i).get::<vector::TransferWriteOp>() else { return false };
        let tensor = !w.result.is_empty();
        let n = rw.create(&vector::TransferWriteOp { mask: vec![m.mask], ..w }, op);
        if tensor {
            let v = rw.ssa().op(n).result(0);
            rw.replace(op, &[v]);
        } else {
            rw.erase(op);
        }
        true
    }
}

/// `vector.mask { gather }` → 掩码与 passthru 换成外层的 `gather`（MLIR `MaskedGatherOpPattern`）
struct MaskedGather;

impl<'a> Rule<'a> for MaskedGather {
    type Root = vector::MaskOp;

    fn rewrite(&self, m: &vector::MaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(i) = inner(rw, m) else { return false };
        let Some(g) = rw.ssa().op(i).get::<vector::GatherOp>() else { return false };
        let pass_thru = match m.passthru.first() {
            Some(&p) => p,
            None => {
                let ty = rw.ssa().cfg().interners().legacy_type(g.result).clone();
                let zero = if matches!(ty.element_type(), TypeData::Float(_)) { "0.000000e+00" } else { "0" };
                let value = AttrData::Builtin { name: Str::from("dense"), body: Str::Owned(alloc::format!("<{zero}>")), ty: Some(ty.clone()) };
                rw.create_value(&arith::Constant { value, result: rw.ssa().cfg().interners().legacy_ty(&ty), ..Default::default() }, op)
            }
        };
        let v = rw.create_value(&vector::GatherOp { mask: m.mask, pass_thru, ..g }, op);
        rw.replace(op, &[v]);
        true
    }
}
