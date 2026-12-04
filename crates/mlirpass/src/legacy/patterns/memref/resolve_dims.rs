use mlirformat::{scf, tensor};
use mlirformat::memref;

use crate::{Def, OpId, Rewriter};

pub struct ResolveDims;

#[crate::patterns]
impl ResolveDims {
    #[rewrite(memref::DimOp)]
    fn dim_of_reify_memref<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: memref::DimOp<'a>) -> bool {
        Self::reified(rw, op)
    }

    #[rewrite(tensor::DimOp)]
    fn dim_of_reify_tensor<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, _: tensor::DimOp<'a>) -> bool {
        Self::reified(rw, op)
    }

    #[rewrite(tensor::DimOp)]
    fn iter_args_to_init_args<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, dim: tensor::DimOp<'a>) -> bool {
        let b = &*rw.body;
        let Def::Arg(block, i) = b[dim.source].def else { return false };
        let Some(region) = b[block].parent else { return false };
        let Some(forall) = b[b[region].parent].typed::<scf::ForallOp>() else { return false };
        let ivs = crate::view_like::statics(&forall.static_lower_bound).len();
        let Some(&init) = (i as usize).checked_sub(ivs).and_then(|k| forall.outputs.get(k)) else { return false };
        rw.update::<tensor::DimOp>(op, |d| d.source = init)
    }
}

impl ResolveDims {
    fn reified(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let (src, index) = (rw.body[op].operands()[0], rw.body[op].operands()[1]);
        let Def::Result(owner, k) = rw.body[src].def else { return false };
        let Some(dim) = rw.body.const_index(index) else { return false };
        let Ok(dim) = usize::try_from(dim) else { return false };
        rw.set_before(op);
        let Some(size) = rw.reify_dim(owner, k as usize, dim) else { return false };
        let v = rw.value_of(size);
        rw.replace_op(op, &[v]);
        true
    }
}
