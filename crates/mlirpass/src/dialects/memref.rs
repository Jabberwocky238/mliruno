use alloc::vec;
use alloc::vec::Vec;

use mlirformat::interfaces::control_flow_interfaces::{RegionBranchOpInterface, RegionBranchTerminatorOpInterface};
use mlirformat::interfaces::infer_type_op_interface::ReifyRankedShapedTypeOpInterface;
use mlirformat::interfaces::op_asm_interface::OpAsmOpInterface;
use mlirformat::interfaces::side_effect_interfaces::ConditionallySpeculatable;
use mlirformat::interfaces::types::{Point, Speculatability, Succ};
use mlirformat::interfaces::Implementations;
use mlirformat::memref::{AllocOp, AllocaOp, AllocaScopeOp, AllocaScopeReturnOp, AssumeAlignmentOp, CastOp, CollapseShapeOp, DimOp, ExpandShapeOp, ExtractAlignedPointerAsIndexOp, ExtractStridedMetadataOp, MemorySpaceCastOp, ReinterpretCastOp, ReshapeOp, SubViewOp, TransposeOp, ViewOp};

use super::{dim_speculatability, reify_one};
use crate::asm_names::fixed_result_name;
use crate::control_flow::{forward_all_terminator, region_branch_defaults};
use crate::patterns::slice::ofr_mixed;
use crate::{asm_result_names_only, Body, BodyCx, Dialect, DialectInliner, InlineAll, OpId, ValueId};

pub struct MemrefDialect;

impl Dialect for MemrefDialect {
    fn namespace(&self) -> &str {
        "memref"
    }

    fn implement(&self, i: &mut Implementations) {
        crate::view_like::implement_memref(i);
        mlirformat::implement!(i, BodyCx, AllocOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, AllocaOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, AssumeAlignmentOp: OpAsmOpInterface, ReifyRankedShapedTypeOpInterface);
        mlirformat::implement!(i, BodyCx, CastOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, DimOp: OpAsmOpInterface, ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, ExtractAlignedPointerAsIndexOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, MemorySpaceCastOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ReinterpretCastOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, CollapseShapeOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ExpandShapeOp: OpAsmOpInterface, ReifyRankedShapedTypeOpInterface);
        mlirformat::implement!(i, BodyCx, ReshapeOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, SubViewOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, TransposeOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ViewOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, ExtractStridedMetadataOp: OpAsmOpInterface);
        mlirformat::implement!(i, BodyCx, AllocaScopeOp: RegionBranchOpInterface);
        mlirformat::implement!(i, BodyCx, AllocaScopeReturnOp: RegionBranchTerminatorOpInterface);
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(&InlineAll { calls: false, regions: true })
    }
}

fixed_result_name! {
    AllocOp => "alloc", AllocaOp => "alloca", AssumeAlignmentOp => "assume_align", CastOp => "cast", DimOp => "dim",
    ExtractAlignedPointerAsIndexOp => "intptr", MemorySpaceCastOp => "memspacecast", ReinterpretCastOp => "reinterpret_cast",
    CollapseShapeOp => "collapse_shape", ExpandShapeOp => "expand_shape", ReshapeOp => "reshape", SubViewOp => "subview",
    TransposeOp => "transpose", ViewOp => "view",
}

impl<'a> OpAsmOpInterface<'a, BodyCx> for ExtractStridedMetadataOp<'a> {
    fn get_asm_result_names(&self, b: &Body<'a>, op: OpId, set_name_fn: &mut dyn FnMut(ValueId, &str)) {
        let r = &b[op].results;
        let rank = (r.len() - 2) / 2;
        set_name_fn(r[0], "base_buffer");
        set_name_fn(r[1], "offset");
        if rank > 0 {
            set_name_fn(r[2], "sizes");
            set_name_fn(r[2 + rank], "strides");
        }
    }

    asm_result_names_only!();
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for DimOp<'a> {
    fn get_speculatability(&self, b: &Body<'a>, _: OpId) -> Speculatability {
        dim_speculatability(b, self.index, &self.source_ty)
    }
}

reify_one! {
    ExpandShapeOp => |o, _, _| ofr_mixed(&o.static_output_shape.dense_values().unwrap_or_default(), &o.output_shape),
    AssumeAlignmentOp => |o, rw, dims| (0..dims.len()).map(|d| rw.mixed_size(o.memref, d)).collect(),
}

impl<'a> RegionBranchOpInterface<'a, BodyCx> for AllocaScopeOp<'a> {
    fn get_entry_successor_operands(&self, _: &Body<'a>, _: OpId, _: Succ) -> Vec<ValueId> {
        Vec::new()
    }

    fn get_successor_regions(&self, _: &Body<'a>, _: OpId, point: Point) -> Vec<Succ> {
        match point {
            Point::Parent => vec![Succ::Region(0)],
            Point::Terminator(_) => vec![Succ::Parent],
        }
    }

    fn get_successor_inputs(&self, b: &Body<'a>, op: OpId, successor: Succ) -> Vec<ValueId> {
        match successor {
            Succ::Region(_) => Vec::new(),
            Succ::Parent => b[op].results.to_vec(),
        }
    }

    region_branch_defaults!();
}

forward_all_terminator!(AllocaScopeReturnOp);
