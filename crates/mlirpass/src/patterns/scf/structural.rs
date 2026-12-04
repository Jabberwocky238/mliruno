use alloc::vec::Vec;
use mlirformat::scf_hand;

use mlirformat::Type;

use crate::patterns;
use crate::{ConversionRewriter, ConversionTarget, OpId, RegionId, TypeConverter, ValueId};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

pub struct ScfStructural;

#[patterns(converter)]
impl ScfStructural {
    #[convert(scf_hand::For)]
    fn for_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], f: scf_hand::For<'a>) -> bool {
        let ([lb], [ub], [step]) = (o[0].as_slice(), o[1].as_slice(), o[2].as_slice()) else { return false };
        let (lb, ub, step, inits) = (*lb, *ub, *step, o[3..].concat());
        let lbt = cr.ty(lb);
        Self::structural(cr, op, true, move |results, r| {
            alloc::boxed::Box::new(scf_hand::For { lower_bound: lb, upper_bound: ub, step, init_args: inits, region: r[0], lower_bound_ty: lbt, results, ..f })
        })
    }

    #[convert(scf_hand::If)]
    fn if_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], f: scf_hand::If<'a>) -> bool {
        let [c] = o[0].as_slice() else { return false };
        let c = *c;
        Self::structural(cr, op, false, move |results, r| alloc::boxed::Box::new(scf_hand::If { condition: c, then_region: r[0], else_region: r[1], results, ..f }))
    }

    #[convert(scf_hand::While)]
    fn while_op<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, o: &[Vec<ValueId>], f: scf_hand::While<'a>) -> bool {
        let inits = o.concat();
        let it = cr.rw.body.types(&inits);
        Self::structural(cr, op, true, move |results, r| alloc::boxed::Box::new(scf_hand::While { inits, before: r[0], after: r[1], inits_ty: it, results, ..f }))
    }

    #[convert(scf_hand::IndexSwitch)]
    fn index_switch<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _o: &[Vec<ValueId>], f: scf_hand::IndexSwitch<'a>) -> bool {
        Self::structural(cr, op, false, move |results, r| alloc::boxed::Box::new(scf_hand::IndexSwitch { default_region: r[0], case_regions: r[1..].to_vec(), results, ..f }))
    }
}

impl ScfStructural {
    /// `op` made again by `make` (given the converted result types and new regions, in `op`'s
    /// order), its regions moved into the new ones
    fn structural<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, convert_regions: bool, make: impl FnOnce(Vec<Type<'a>>, Vec<RegionId>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>) -> bool {
        let Some(tc) = cr.type_converter() else { return false };
        let Some(current) = cr.current else { return false };
        let mut groups = Vec::new();
        for r in cr.rw.body[op].results.clone() {
            let Some(ts) = tc.convert_types(&cr.rw.body[r].ty) else { return false };
            groups.push(ts);
        }
        let regions = cr.rw.body[op].regions().to_vec();
        if convert_regions {
            for r in &regions {
                if cr.convert_region_types(*r, current, None).is_none() {
                    return false;
                }
            }
        }
        let flat: Vec<Type<'a>> = groups.concat();
        cr.rw.set_before(op);
        let fresh: Vec<RegionId> = regions.iter().map(|_| cr.rw.new_region()).collect();
        let n = fresh.len();
        let new = cr.rw.emit_with(make(flat, fresh), |b, k| {
            for _ in 0..n {
                b.add_region(k);
            }
        });
        for (i, r) in regions.iter().enumerate() {
            let into = cr.rw.body[new].regions()[i];
            cr.inline_region(*r, into, None);
        }
        let mut results = cr.rw.body[new].results.iter().copied();
        let grouped = groups.iter().map(|g| results.by_ref().take(g.len()).collect()).collect();
        cr.replace(op, grouped);
        true
    }

    pub fn target<'c>(target: &mut ConversionTarget<'c>, tc: &'c TypeConverter<'c>) {
        for name in [crate::op_key!(mlirformat::scf_hand::For), crate::op_key!(mlirformat::scf_hand::If), crate::op_key!(mlirformat::scf_hand::IndexSwitch), crate::op_key!(mlirformat::scf::YieldOp), crate::op_key!(mlirformat::scf_hand::While), crate::op_key!(mlirformat::scf::ConditionOp)] {
            target.dynamic_op(name, move |b, o| Some(tc.scf_structural_legal(b, o)));
        }
    }
}
