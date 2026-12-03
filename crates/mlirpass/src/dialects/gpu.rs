use alloc::format;

use mlirformat::gpu::{BlockDimOp, BlockIdOp, ClusterBlockIdOp, ClusterDimBlocksOp, ClusterDimOp, ClusterIdOp, GlobalIdOp, GridDimOp, SubgroupBroadcastOp, ThreadIdOp};
use mlirformat::interfaces::op_asm_interface::OpAsmOpInterface;
use mlirformat::interfaces::side_effect_interfaces::ConditionallySpeculatable;
use mlirformat::interfaces::types::Speculatability;
use mlirformat::interfaces::Implementations;
use mlirformat::{Attribute, Op};

use crate::{asm_result_names_only, Body, BodyCx, Dialect, DialectInliner, InlineAll, OpId, ValueId};

pub struct GpuDialect;

impl Dialect for GpuDialect {
    fn namespace(&self) -> &str {
        "gpu"
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, BlockDimOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, BlockIdOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ClusterBlockIdOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ClusterDimOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ClusterDimBlocksOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ClusterIdOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, GlobalIdOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, GridDimOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ThreadIdOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, SubgroupBroadcastOp: ConditionallySpeculatable);
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(&InlineAll { calls: false, regions: false })
    }
}

/// Names the result of an index op `gpu.<op> <dim>` `<op>_<dim>` (`thread_id_x`)
fn dim_name(o: &dyn Op<'_>, dimension: &Attribute<'_>, result: ValueId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
    let dim = format!("{dimension}");
    let dim = dim.trim_end_matches('>').rsplit([' ', '<']).next().unwrap_or_default();
    let name = o.name();
    let op = name.strip_prefix("gpu.").unwrap_or(&name);
    set_name_fn(result, &format!("{op}_{dim}"));
}

macro_rules! dim_ops {
    ($($op:ident),+) => {$(
        impl<'a> OpAsmOpInterface<'a, BodyCx> for $op<'a> {
            fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
                dim_name(self, &self.dimension, b[op].results[0], set_name_fn);
            }

            asm_result_names_only!();
        }
    )+};
}

dim_ops!(BlockDimOp, BlockIdOp, ClusterBlockIdOp, ClusterDimOp, ClusterDimBlocksOp, ClusterIdOp, GlobalIdOp, GridDimOp, ThreadIdOp);

impl<'a> ConditionallySpeculatable<'a, BodyCx> for SubgroupBroadcastOp<'a> {
    fn get_speculatability(&self, _: &Body<'a>, _: OpId) -> Speculatability {
        let specific_lane = matches!(&self.broadcast_type, Attribute::Extended { ext, .. } if ext.body.as_deref().is_some_and(|s| s.contains("specific_lane")));
        if specific_lane { Speculatability::Speculatable } else { Speculatability::NotSpeculatable }
    }
}
