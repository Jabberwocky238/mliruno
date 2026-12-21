//! `collapse_shape(expand_shape(x))` 的合成（MLIR `ReshapeOpsUtils.h` 的 `ComposeCollapseOfExpandOp`），tensor 与 memref 共用。

use alloc::vec::Vec;

use mlircontext::OpId;

use crate::behaviors::region_branch::Bound;
use super::bounds::index_constant;
use super::tensor_reshape::muli_nsw;
use super::Rewriter;

/// collapse ∘ expand 的分组合成
pub(super) struct ReshapeCompose;

impl ReshapeCompose {
    /// 低秩一侧的每组对应高秩一侧连续的若干组：返回各组在高秩分组里的序号；对不齐为 `None`
    pub(super) fn collapse_of_expand(higher: &[Vec<usize>], lower: &[Vec<usize>]) -> Option<Vec<Vec<usize>>> {
        let mut at = 0;
        let mut composed = Vec::with_capacity(lower.len());
        for l in lower {
            let &last = l.last()?;
            let mut ids = Vec::new();
            while at < higher.len() {
                let &right = higher[at].last()?;
                if right > last {
                    return None;
                }
                ids.push(at);
                at += 1;
                if right == last {
                    break;
                }
            }
            composed.push(ids);
        }
        Some(composed)
    }

    /// 合成后 expand 的输出形状：按 collapse 的分组 `cg` 把原输出形状 `orig` 组内相乘（动态的用 `arith.muli nsw`，
    /// 常量部分最后乘上）
    pub(super) fn collapsed_shape(rw: &mut Rewriter<'_, '_>, orig: &[Bound], cg: &[Vec<usize>], before: OpId) -> Option<Vec<Bound>> {
        let mut shape = Vec::with_capacity(cg.len());
        for g in cg {
            let mut stat: i64 = 1;
            let mut dynamic = Vec::new();
            for &i in g {
                match *orig.get(i)? {
                    Bound::Index(k) => stat = stat.saturating_mul(k),
                    Bound::Value(v) => match rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v).and_then(|k| k.scalar_i64()) {
                        Some(k) => stat = stat.saturating_mul(k),
                        None => dynamic.push(v),
                    },
                }
            }
            let Some((&first, rest)) = dynamic.split_first() else {
                shape.push(Bound::Index(stat));
                continue;
            };
            let mut acc = first;
            for &v in rest {
                acc = muli_nsw(rw, acc, v, before);
            }
            if stat != 1 {
                let c = index_constant(rw, stat, before);
                acc = muli_nsw(rw, acc, c, before);
            }
            shape.push(Bound::Value(acc));
        }
        Some(shape)
    }
}
