//! affine 方言的规范化规则（MLIR `AffineOps.cpp` 的 `getCanonicalizationPatterns`）。
//!
//! - `linearize_index`：最前面的下标是常量 0 时去掉它（有外界时连同最外层的基）；只剩一个下标时就是它
//!   （`DropLinearizeLeadingZero`）。

use mlircontext::{Attribute, Dim, OpId};
use mlirformat::dialects::{affine, arith};

use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(DropLinearizeLeadingZero);
}

/// MLIR `DropLinearizeLeadingZero`
struct DropLinearizeLeadingZero;

impl<'a> Rule<'a> for DropLinearizeLeadingZero {
    type Root = affine::LinearizeIndexOp;

    fn rewrite(&self, l: &affine::LinearizeIndexOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(&lead) = l.multi_index.first() else { return false };
        let zero = rw.ssa().value(lead).defining::<arith::Constant>().is_some_and(|c| c.value.int().is_ok_and(|v| v == 0));
        if !zero {
            return false;
        }
        if l.multi_index.len() == 1 {
            rw.replace(op, &[lead]);
            return true;
        }
        let Some(mut basis) = l.static_basis.dense_values() else { return false };
        let mut dynamic = l.dynamic_basis.clone();
        // 有外界（基与下标一样多）时最外层的基随下标一起去掉
        if basis.len() == l.multi_index.len() {
            if basis.remove(0) == Dim::DYNAMIC && !dynamic.is_empty() {
                dynamic.remove(0);
            }
        }
        let new = affine::LinearizeIndexOp {
            multi_index: l.multi_index[1..].to_vec(),
            dynamic_basis: dynamic,
            static_basis: Attribute::dense_i64(&basis),
            ..l.clone()
        };
        rw.replace_with(op, &new)
    }
}
