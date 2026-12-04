use crate::{OpId, Rewriter};
use mlirformat::omp;

pub struct OmpCanon;

#[crate::patterns]
impl OmpCanon {
    #[rewrite(omp::AtomicUpdateOp, name = "OmpAtomicUpdate")]
    fn atomic_update<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, u: omp::AtomicUpdateOp<'a>) -> bool {
        let b = &*rw.body;
        let Some(&block) = b[op].regions().first().and_then(|r| b[*r].blocks.first()) else { return false };
        let Some(first) = b.first_op(block) else { return false };
        if !b[first].is::<omp::YieldOp>() {
            return false;
        }
        let (Some(&yielded), Some(&arg)) = (b[first].operands().first(), b[block].args.first()) else { return false };
        if yielded == arg {
            rw.erase_op(op);
            return true;
        }
        let yt = b[yielded].ty.clone();
        rw.replace_by(op, omp::AtomicWriteOp { x: u.x, expr: yielded, hint: u.hint, memory_order: u.memory_order, x_ty: u.x_ty, expr_ty: yt, ..Default::default() });
        true
    }
}

impl OmpCanon {
    pub fn canonicalization(set: &mut crate::PatternSet) {
        set.add(OmpAtomicUpdate);
    }
}
