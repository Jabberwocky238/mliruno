use alloc::vec::Vec;
use mlirformat::ub;

use crate::patterns;
use mlirformat::Attribute;

use crate::{ConversionRewriter, OpId, ValueId};
use mlirformat::llvm;

pub struct UbToLlvm;

#[patterns(converter)]
impl UbToLlvm {
    #[convert(ub::PoisonOp)]
    fn poison<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], poison: ub::PoisonOp<'a>) -> bool {
        if !poison.value.as_ref().is_some_and(Attribute::is_poison) {
            return false;
        }
        let Some(tc) = cr.type_converter() else { return false };
        let Some(ty) = tc.convert(&cr.rw.body[cr.rw.body[op].results[0]].ty.clone()) else { return false };
        cr.replace_by(op, llvm::PoisonOp { res: ty, ..Default::default() });
        true
    }

    #[convert(ub::UnreachableOp)]
    fn unreachable<'a>(cr: &mut ConversionRewriter<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: ub::UnreachableOp) -> bool {
        cr.replace_by(op, llvm::UnreachableOp { ..Default::default() });
        true
    }
}
