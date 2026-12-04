use alloc::vec;
use alloc::vec::Vec;

use mlirformat::affine::AffineYieldOp;
use mlirformat::affine_ops::For;
use mlirformat::interfaces::control_flow_interfaces::{RegionBranchOpInterface, RegionBranchTerminatorOpInterface};
use mlirformat::interfaces::side_effect_interfaces::ConditionallySpeculatable;
use mlirformat::interfaces::types::{Point, Speculatability, Succ};
use mlirformat::interfaces::Implementations;
use mlirformat::Attribute;

use crate::{forward_all_terminator, region_branch_defaults};
use crate::{Body, BodyCx, Dialect, OpId, ValueId};

pub struct AffineDialect;

impl Dialect for AffineDialect {
    fn namespace(&self) -> &str {
        "affine"
    }

    fn materialize<'a>(&self, value: &mlirformat::Attribute<'a>, ty: &mlirformat::Type<'a>) -> Option<alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a>> {
        crate::AffineCanon::materialize(value, ty)
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, For: RegionBranchOpInterface, ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, AffineYieldOp: RegionBranchTerminatorOpInterface);
    }
}

/// `affine.for`'s step, a literal
fn step(f: &For<'_>) -> Option<i64> {
    if let Attribute::Int { lit, .. } = &f.step { lit.parse::<i64>().ok() } else { None }
}

/// How many times `affine.for` `op` runs its body, when its bounds are constants
fn trip_count(b: &Body<'_>, op: OpId) -> Option<i64> {
    let step = b.for_step(op);
    let (lb, ub) = (b.for_constant_bound(op, true)?, b.for_constant_bound(op, false)?);
    (step > 0).then(|| if ub - lb <= 0 { 0 } else { (ub - lb + step - 1) / step })
}

impl<'a> ConditionallySpeculatable<'a, BodyCx> for For<'a> {
    fn get_speculatability(&self, _: &Body<'a>, _: OpId) -> Speculatability {
        if step(self) == Some(1) { Speculatability::RecursivelySpeculatable } else { Speculatability::NotSpeculatable }
    }
}

impl<'a> RegionBranchOpInterface<'a, BodyCx> for For<'a> {
    fn get_entry_successor_operands(&self, _: &Body<'a>, _: OpId, _: Succ) -> Vec<ValueId> {
        self.inits.clone()
    }

    fn get_successor_regions(&self, b: &Body<'a>, op: OpId, point: Point) -> Vec<Succ> {
        match (trip_count(b, op), point) {
            (Some(1), Point::Terminator(_)) | (Some(0), Point::Parent) => vec![Succ::Parent],
            (Some(0), Point::Terminator(_)) => Vec::new(),
            (Some(_), Point::Parent) => vec![Succ::Region(0)],
            _ => vec![Succ::Region(0), Succ::Parent],
        }
    }

    fn get_successor_inputs(&self, b: &Body<'a>, op: OpId, successor: Succ) -> Vec<ValueId> {
        match successor {
            Succ::Region(_) => b.region_args(op, 0, 1),
            Succ::Parent => b[op].results.to_vec(),
        }
    }

    region_branch_defaults!();
}

forward_all_terminator!(AffineYieldOp);
