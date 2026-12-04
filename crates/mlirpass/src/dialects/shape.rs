use mlirformat::Attribute;
use mlirformat::shape;

use alloc::format;

use mlirformat::interfaces::op_asm_interface::OpAsmOpInterface;
use mlirformat::interfaces::Implementations;
use mlirformat::shape::ConstSizeOp;
use mlirformat::Const;

use crate::{asm_result_names_only, Body, BodyCx, Dialect, OpId, ValueId};

pub struct ShapeDialect;

impl Dialect for ShapeDialect {
    fn namespace(&self) -> &str {
        "shape"
    }

    fn materialize<'a>(&self, value: &mlirformat::Attribute<'a>, ty: &mlirformat::Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        crate::ShapeCanon::materialize(value, ty)
    }

    fn implement(&self, i: &mut Implementations) {
        crate::casts::implement_shape(i);
        mlirformat::implement!(i, BodyCx, ConstSizeOp: OpAsmOpInterface);
    }

    #[cfg(feature = "dialect.bufferization")]
    fn bufferizable(&self, name: &str) -> Option<&dyn crate::Bufferizable> {
        match name {
            "shape.assuming" => Some(&bufferizable::Assuming),
            "shape.assuming_yield" => Some(&bufferizable::AssumingYield),
            _ => None,
        }
    }

    fn constant_value<'a>(&self, b: &Body<'a>, op: OpId) -> Option<Attribute<'a>> {
        let d = &b[op];
        if d.is::<shape::ConstShapeOp>() { d.get("shape") } else if d.is::<shape::ConstWitnessOp>() { d.get("passing") } else { d.get("value") }
    }
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for ConstSizeOp<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        if let Some(i) = Const::try_from(&self.value).ok().and_then(|c| c.as_int()) {
            set_name_fn(b[op].results[0], &format!("c{}", i.signed()));
        }
    }

    asm_result_names_only!();
}

#[cfg(feature = "dialect.bufferization")]
mod bufferizable {
    use mlirformat::bufferization;
    use alloc::vec;
    use alloc::vec::Vec;

    use mlirformat::Error;

    use crate::{buffer_of, is_tensor, AliasingOperand, AliasingValue, AnalysisState, Body, BufferRelation, Bufferizable, BufferizationOptions, Def, OpId, Rewriter, ValueId};
use mlirformat::interfaces::types::{Operand};

    pub(super) struct Assuming;
    pub(super) struct AssumingYield;

    fn yield_of(b: &Body<'_>, op: OpId) -> OpId {
        b.last_op(b[b[op].regions()[0]].blocks[0]).expect("a terminator")
    }

    impl Bufferizable for Assuming {
        fn aliasing_operands(&self, _: &AnalysisState<'_>, b: &Body<'_>, v: ValueId) -> Vec<AliasingOperand> {
            let Def::Result(op, k) = b[v].def else { return Vec::new() };
            vec![AliasingOperand { operand: (yield_of(b, op), k as usize), relation: BufferRelation::Equivalent, definite: true }]
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, _: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let y = yield_of(rw.body, op);
            let types: Vec<_> = rw.body[y].operands().iter().map(|v| rw.body[*v].ty.clone()).collect();
            let old = rw.body[op].clone();
            let n = rw.remake(op, &old.operands(), &types);
            let (from, to) = (rw.body[op].regions()[0], rw.body[n].regions()[0]);
            rw.inline_region_before(from, to, None);
            rw.set_after(n);
            let mut results = Vec::new();
            for (k, r) in old.results.iter().enumerate() {
                let nr = rw.body[n].results[k];
                if is_tensor(&rw.body[*r].ty) {
                    let ty = rw.body[*r].ty.clone();
                    let t = rw.emit(bufferization::ToTensorOp { buffer: nr, buffer_ty: rw.body[nr].ty.clone(), result: ty, ..Default::default() });
                    results.push(rw.body[t].results[0]);
                } else {
                    results.push(nr);
                }
            }
            rw.replace_op(op, &results);
            Ok(())
        }
    }

    impl Bufferizable for AssumingYield {
        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            b.parent_op(op).map_or_else(Vec::new, |p| vec![AliasingValue::equivalent(b[p].results[i])])
        }

        fn must_in_place(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            true
        }

        fn bufferize(&self, rw: &mut Rewriter<'_, '_>, o: &BufferizationOptions, op: OpId) -> Result<(), Error> {
            let mut new = Vec::new();
            for v in rw.body[op].operands().to_vec() {
                new.push(if is_tensor(&rw.body[v].ty) { buffer_of(rw, o, v)? } else { v });
            }
            rw.modify(op, |b| b.set_operands(op, new));
            Ok(())
        }
    }
}
