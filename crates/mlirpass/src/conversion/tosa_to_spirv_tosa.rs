//! `tosa-to-spirv-tosa-mark-graph-constants` (upstream `TosaToSPIRVTosaConstants.cpp`): the used
//! `tosa.const` of more than 16 elements and `tosa.const_shape` of more than 32 marked
//! `grapharm.graph_constant_id` (in order from 0), for the TOSA-to-SPIR-V Graph conversion to make
//! them `spirv.ARM.GraphConstant`

use alloc::format;
use alloc::string::String;
use mlircontext::{Attribute, Contains, Error, NamedAttr, OpId, Type, SSA};
use mlirformat::tosa;
use moremath::Executor;

use crate::pass::{Options, Pass};

/// upstream's `graphARMGraphConstantIdAttrName`
const GRAPH_CONSTANT_ID: &str = "grapharm.graph_constant_id";

/// The ops the pass looks at
pub(crate) trait TosaGraphConstRegistry<'a>: mlirformat::Registry<'a> + Contains<tosa::ConstOp<'a>> + Contains<tosa::ConstShapeOp<'a>> {}

impl<'a, O> TosaGraphConstRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<tosa::ConstOp<'a>> + Contains<tosa::ConstShapeOp<'a>> {}

/// The number of elements of a constant's values
fn elements(values: &Attribute<'_>) -> Option<usize> {
    match values {
        Attribute::Builtin { ty: Some(t), .. } => t.element_count(),
        Attribute::DenseArray { values, .. } => Some(values.len()),
        _ => None,
    }
}

/// `tosa-to-spirv-tosa-mark-graph-constants`, on a func.func
pub struct TosaToSpirvTosaMarkGraphConstants;

impl<'a, O: TosaGraphConstRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for TosaToSpirvTosaMarkGraphConstants {
    const NAME: &'static str = "tosa-to-spirv-tosa-mark-graph-constants";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let consts: alloc::vec::Vec<(OpId, Option<usize>, bool)> = ssa
            .preorder(op)
            .filter_map(|o| {
                if let Some(c) = ssa.get::<tosa::ConstOp<'a>>(o) {
                    Some((o, elements(&c.values), false))
                } else {
                    ssa.get::<tosa::ConstShapeOp<'a>>(o).map(|c| (o, elements(&c.values), true))
                }
            })
            .collect();
        let mut next = 0i128;
        for (o, n, shape) in consts {
            if ssa.attrs(o).iter().any(|a| &*a.name == GRAPH_CONSTANT_ID) {
                return Err(Error(format!("'{}' op already has `{GRAPH_CONSTANT_ID}`; this pass assigns graph constant IDs automatically and does not support pre-marked constants", ssa.name(o))));
            }
            let limit = if shape { 32 } else { 16 };
            let used = ssa.results(o).iter().any(|r| ssa.has_uses(*r));
            if used && n.is_some_and(|n| n > limit) {
                ssa.attrs_mut(o).push(NamedAttr { name: String::from(GRAPH_CONSTANT_ID).into(), value: Some(Attribute::integer(next, Type::int(32))) });
                next += 1;
            }
        }
        Ok(())
    }
}
