//! vector 方言的规范化规则（MLIR `VectorOps.cpp` 的各 `getCanonicalizationPatterns`）。

use alloc::vec::Vec;

use mlircontext::{Attribute, Const, Dim, OpId};
use mlirformat::dialects::vector;

use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(CreateMaskFolder);
}

/// 值 `v` 是整数常量（标量）时的值
fn int_constant(rw: &Rewriter<'_, '_>, v: mlircontext::ValueId) -> Option<i64> {
    let a = rw.constant(v)?;
    let k = Const::try_from(&a).ok()?;
    if k.elements {
        return None;
    }
    i64::try_from(k.values.first()?.int()?.signed()).ok()
}

/// `create_mask` 的各维大小都是常量 → `constant_mask`（截到 `[0, 维长]`，有一维为 0 则全为 0）。
/// 可伸缩维只接受 ≤ 0 的常量（全假）。MLIR `CreateMaskFolder`（vscale 倍数的情形未做）
struct CreateMaskFolder;

impl<'a> Rule<'a> for CreateMaskFolder {
    type Root = vector::CreateMaskOp;

    fn rewrite(&self, r: &vector::CreateMaskOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let shape: Vec<Dim> = match r.result.shape() {
            Some([]) | None => alloc::vec![Dim::Static(1)],
            Some(s) => s.to_vec(),
        };
        let mut dims = Vec::with_capacity(r.mask_dim_sizes.len());
        for (i, &v) in r.mask_dim_sizes.iter().enumerate() {
            let Some(n) = int_constant(rw, v) else { return false };
            let (size, scalable) = match shape.get(i) {
                Some(Dim::Static(k)) => (*k, false),
                Some(Dim::Scalable(k)) => (*k, true),
                _ => return false,
            };
            if scalable && n >= 0 {
                return false;
            }
            dims.push(n.clamp(0, size));
        }
        if dims.contains(&0) {
            dims.iter_mut().for_each(|d| *d = 0);
        }
        let m = rw.create(
            &vector::ConstantMaskOp {
                mask_dim_sizes: Attribute::dense_i64(&dims),
                result: r.result.clone(),
                ..Default::default()
            },
            op,
        );
        let v = rw.ssa().result(m, 0);
        rw.replace(op, &[v]);
        true
    }
}
