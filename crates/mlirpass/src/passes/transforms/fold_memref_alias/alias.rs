//! 认出 memref 来自哪种别名 op，判断折过去是否改变访问语义，并把下标折到源上。

use alloc::vec::Vec;

use mlircontext::{OpId, ValueId, Attr, Context};
use mlirformat::Shaped;
use mlirformat::dialects::memref;

use crate::RuleRewriter;
use crate::passes::affine_apply::Ofr;
use crate::passes::memref_view::{AliasFolder, Reassociation, SubViewParts};

/// 产生 memref 的别名 op
pub(super) enum AliasOf {
    SubView(memref::SubViewOp),
    Expand(memref::ExpandShapeOp),
    Collapse(memref::CollapseShapeOp),
}

/// 折完的源与下标
pub(super) struct Folded {
    pub(super) source: ValueId,
    pub(super) indices: Vec<ValueId>,
}

/// memref 的秩
pub(super) fn rank(rw: &RuleRewriter<'_, '_>, v: ValueId) -> Option<usize> {
    let ctx = rw.ctx();
    let t = rw.ssa().value(v).ty();
    Some(Shaped::memref(t, ctx)?.shape?.len())
}

/// 末尾 `n` 组都只有一维（上游 `hasTrivialReassociationSuffix`）
fn trivial_suffix(ctx: &Context, reassociation: Attr, n: usize) -> bool {
    let Some(g) = Reassociation::parse(ctx, reassociation) else { return false };
    let g = g.groups();
    n == 0 || (n <= g.len() && g[g.len() - n..].iter().all(|x| x.len() == 1))
}

impl AliasOf {
    /// `m` 由 subview / expand_shape / collapse_shape 产生时给出那个 op
    pub(super) fn find(rw: &RuleRewriter<'_, '_>, m: ValueId) -> Option<Self> {
        let d = rw.ssa().value(m).defining_op()?;
        let op = rw.ssa().op(d);
        if let Some(x) = op.get::<memref::SubViewOp>() {
            return Some(Self::SubView(x));
        }
        if let Some(x) = op.get::<memref::ExpandShapeOp>() {
            return Some(Self::Expand(x));
        }
        op.get::<memref::CollapseShapeOp>().map(Self::Collapse)
    }

    /// 访问形状的秩为 `accessed` 时折过去不改变末尾各维的步长（上游 `AccessOpOf*Folder` 的前置检查）
    pub(super) fn keeps_trailing(&self, rw: &RuleRewriter<'_, '_>, accessed: usize) -> bool {
        let ctx = rw.ctx();
        match self {
            Self::SubView(x) => {
                let Some(p) = SubViewParts::of(rw.ssa(), x) else { return false };
                let n = p.strides.len();
                if accessed > n || !p.strides[n - accessed..].iter().all(|s| *s == Ofr::C(1)) {
                    return false;
                }
                // 第二个访问维往后不能有被降掉的维
                accessed <= 1 || !p.dropped_dims().iter().any(|&d| d > n - accessed)
            }
            Self::Expand(x) => rank(rw, x.src).is_some_and(|n| n >= accessed) && trivial_suffix(ctx, x.reassociation, accessed.saturating_sub(1)),
            Self::Collapse(x) => rank(rw, x.src).is_some_and(|n| n >= accessed) && trivial_suffix(ctx, x.reassociation, accessed.saturating_sub(1)),
        }
    }

    /// 在 `before` 之前算出源上的下标；`inbounds`：已知下标在界内
    pub(super) fn fold(&self, rw: &mut RuleRewriter<'_, '_>, before: OpId, indices: &[ValueId], inbounds: bool) -> Option<Folded> {
        let ctx = rw.ctx();
        let mut f = AliasFolder::new(rw, before);
        Some(match self {
            Self::SubView(x) => Folded { source: x.source, indices: f.through_subview(ctx, x, indices)? },
            Self::Expand(x) => Folded { source: x.src, indices: f.through_expand(ctx, x, indices, inbounds)? },
            Self::Collapse(x) => Folded { source: x.src, indices: f.through_collapse(ctx, x, indices, inbounds)? },
        })
    }
}
