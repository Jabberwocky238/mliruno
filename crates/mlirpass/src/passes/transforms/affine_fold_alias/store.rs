//! `affine.store` 的目标是 subview / expand_shape / collapse_shape 时改写源（上游 `AffineStoreOpOf*Folder`）。

use mlircontext::{Attr, AttrData, OpId, AttrTrait};
use mlirformat::AffineMap;
use mlirformat::dialects::affine;

use crate::passes::memref_view::AliasFolder;
use crate::{Rewriter, Rule};

pub(super) struct StoreOfAlias;

impl<'a> Rule<'a> for StoreOfAlias {
    type Root = affine::StoreOp;

    fn rewrite(&self, x: &affine::StoreOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mut f = AliasFolder::new(rw, op);
        let Some((source, indices)) = f.resolve(ctx, x.memref, x.map, &x.indices) else { return false };
        let map = AffineMap::identity(indices.len() as u32).attr(ctx);
        let new = affine::StoreOp { value: x.value, memref: source, indices, map, ..Default::default() };
        f.rw().create(&new, op);
        f.rw().erase(op);
        true
    }
}
