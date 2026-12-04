use alloc::vec::Vec;
use mlirformat::ub;

use crate::patterns;

use crate::{ConversionRewriter, OpId, ValueId};
use mlirformat::spirv;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct UbToSpirv;

#[patterns(converter)]
impl UbToSpirv {
    #[convert(ub::PoisonOp)]
    fn poison<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: ub::PoisonOp<'a>) -> bool {
        let r = cr.rw.body[op].results[0];
        let Some(ty) = cr.converted(&cr.rw.body[r].ty.clone()) else { return false };
        cr.replace_by(op, spirv::UndefOp { result: ty, ..Default::default() });
        true
    }

    #[convert(ub::UnreachableOp)]
    fn unreachable<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: ub::UnreachableOp) -> bool {
        cr.replace_by(op, spirv::UnreachableOp { ..Default::default() });
        true
    }
}
