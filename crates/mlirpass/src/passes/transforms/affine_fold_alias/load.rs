//! `affine.load` 的源是 subview / expand_shape / collapse_shape 时改读源（上游 `AffineLoadOpOf*Folder`）。

use mlircontext::{Attr, AttrData, OpId, AttrTrait};
use mlirformat::AffineMap;
use mlirformat::dialects::affine;

use crate::passes::memref_view::AliasFolder;
use crate::{Rewriter, Rule};

pub(super) struct LoadOfAlias;

impl<'a> Rule<'a> for LoadOfAlias {
    type Root = affine::LoadOp;

    fn rewrite(&self, x: &affine::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let mut f = AliasFolder::new(rw, op);
        let Some((source, indices)) = f.resolve(ctx, x.memref, x.map, &x.indices) else { return false };
        let map = AffineMap::identity(indices.len() as u32).attr(ctx);
        let new = affine::LoadOp { memref: source, indices, map, result: x.result, ..Default::default() };
        f.rw().replace_with(op, &new)
    }
}
