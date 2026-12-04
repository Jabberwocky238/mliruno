use crate::{insertion_chain};
use alloc::vec::Vec;
use mlirformat::Error;
use crate::{Body, OpId, ValueId};
use mlirformat::spirv;

#[crate::pass("spirv-rewrite-inserts", on = "spirv.module")]
pub fn spirv_rewrite_inserts<'a>(body: &mut Body<'a>, module: OpId) -> Result<(), Error> {
    let mut chains = Vec::new();
    body.walk_post(module, &mut |o| {
        if body[o].is::<spirv::CompositeInsertOp>()
            && let Some(c) = insertion_chain(body, o)
        {
            chains.push(c);
        }
    });
    for chain in chains {
        let last = *chain.last().expect("a chain");
        let parts: Vec<ValueId> = chain.iter().map(|o| body[*o].operands()[0]).collect();
        let ty = body[body[last].results[0]].ty.clone();
        let types = body.types(&parts);
        let c = body.emit(mlirformat::spirv::CompositeConstructOp { constituents: parts, constituents_ty: types, result: ty, ..Default::default() });
        let loc = body[last].loc();
        body[c].set_loc(loc);
        body.insert_before(c, last);
        let (from, to) = (body[last].results[0], body[c].results[0]);
        body.replace_all_uses(from, to);
        for o in chain.into_iter().rev() {
            if body[body[o].results[0]].uses.is_empty() {
                body.erase(o);
            }
        }
    }
    Ok(())
}
