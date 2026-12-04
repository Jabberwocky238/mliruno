use crate::{is_composite, splat};
use alloc::vec::Vec;
use mlirformat::{Attribute, Error};
use crate::{Body, OpId};
use mlirformat::spirv;

#[crate::pass("spirv-promote-to-replicated-constants", on = "spirv.module")]
pub fn spirv_promote_to_replicated_constants<'a>(body: &mut Body<'a>, module: OpId) -> Result<(), Error> {
    let mut ops = Vec::new();
    body.walk_post(module, &mut |o| ops.push(o));
    for o in ops {
        let replacement = if body[o].is::<spirv::ConstantOp>() {
                let ty = body[body[o].results[0]].ty.clone();
                let Some((value, n)) = body[o].get("value").and_then(|v| splat(&v, Some(&ty))) else { continue };
                if n == 1 {
                    continue;
                }
                let c = body.emit(spirv::EXTConstantCompositeReplicateOp { value, replicated_constant: ty, ..Default::default() });
                body.insert_before(c, o);
                let (from, to) = (body[o].results[0], body[c].results[0]);
                body.replace_all_uses(from, to);
                c
            } else if body[o].is::<spirv::SpecConstantCompositeOp>() {
                let Some(Attribute::Type(ty)) = body[o].get("type") else { continue };
                if !is_composite(&ty) {
                    continue;
                }
                let Some(Attribute::Array(parts)) = body[o].get("constituents") else { continue };
                if parts.len() == 1 || !parts.iter().all(|p| *p == parts[0]) || !matches!(&parts[0], Attribute::SymbolRef(s) if s.len() == 1) {
                    continue;
                }
                let Some(name) = body[o].get("sym_name") else { continue };
                let c = body.emit(spirv::EXTSpecConstantCompositeReplicateOp { type_: Attribute::Type(ty), sym_name: name, constituent: parts[0].clone(), ..Default::default() });
                body.insert_before(c, o);
                c
            } else { continue };
        let l = body[o].loc();
        body[replacement].set_loc(l);
        body.erase(o);
    }
    Ok(())
}
