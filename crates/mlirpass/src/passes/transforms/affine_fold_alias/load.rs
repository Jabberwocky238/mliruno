//! `affine.load` 的源是 subview / expand_shape / collapse_shape 时改读源（上游 `AffineLoadOpOf*Folder`）。

use mlircontext::{Attr, AttrData, OpId};
use mlirformat::AffineMap;
use mlirformat::dialects::affine;

use crate::passes::memref_view::AliasFolder;
use crate::{Rewriter, Rule};

pub(super) struct LoadOfAlias;

impl<'a> Rule<'a> for LoadOfAlias {
    type Root = affine::LoadOp;

    fn rewrite(&self, x: &affine::LoadOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let mut f = AliasFolder::new(rw, op);
        let Some((source, indices)) = f.resolve(x.memref, &x.map, &x.indices) else { return false };
        let map = Attribute::from(&AffineMap::identity(indices.len() as u32));
        let new = affine::LoadOp { memref: source, indices, map, result: x.result, ..Default::default() };
        f.rw().replace_with(op, &new)
    }
}
