use alloc::vec;
use alloc::vec::Vec;

use mlirformat::cf::{Assert, Br, CondBr, Switch};
use mlirformat::{Attribute, Const, EffectKind, Type};

use mlirformat::interfaces::Implementations;
use crate::BodyCx;
use crate::control_flow::{case_successor, group_successor, successor_block_argument};
use mlirformat::interfaces::control_flow_interfaces::{BranchOpInterface, WeightedBranchOpInterface};
use mlirformat::interfaces::side_effect_interfaces::MemoryEffectOpInterface;
use crate::{BlockId, Body, Dialect, DialectInliner, InlineAll, OpId, ValueId};
use mlirformat::interfaces::types::{EffectInstance, SuccessorOperands};

pub struct CfDialect;

impl Dialect for CfDialect {
    fn namespace(&self) -> &str {
        "cf"
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, Br: BranchOpInterface);
        mlirformat::implement!(i, BodyCx, CondBr: BranchOpInterface, WeightedBranchOpInterface);
        mlirformat::implement!(i, BodyCx, Switch: BranchOpInterface);
        mlirformat::implement!(i, BodyCx, Assert: MemoryEffectOpInterface);
    }

    #[cfg(feature = "dialect.bufferization")]
    fn bufferizable(&self, name: &str) -> Option<&dyn crate::Bufferizable> {
        matches!(name, "cf.br" | "cf.cond_br").then_some(&bufferizable::Branch as &dyn crate::Bufferizable)
    }

    fn inliner(&self) -> Option<&dyn DialectInliner> {
        Some(&InlineAll { calls: true, regions: false })
    }
}

impl<'a> MemoryEffectOpInterface<'a, BodyCx> for Assert<'a> {
    fn get_effects(&self, _: &Body<'a>, _: OpId) -> Vec<EffectInstance> {
        vec![EffectInstance::on(EffectKind::Write, None)]
    }
}

impl<'a> BranchOpInterface<'a, BodyCx> for Br<'a> {
    fn get_successor_operands(&self, _: &Body<'a>, _: OpId, _: u32) -> SuccessorOperands<'a> {
        group_successor(self, 0)
    }

    fn get_successor_block_argument(&self, b: &Body<'a>, op: OpId, operand_index: u32) -> Option<ValueId> {
        successor_block_argument(self, b, op, operand_index)
    }

    fn get_successor_for_operands(&self, _: &Body<'a>, _: OpId, _: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        Some(self.dest)
    }

    fn are_types_compatible(&self, _: &Body<'a>, _: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

impl<'a> BranchOpInterface<'a, BodyCx> for CondBr<'a> {
    fn get_successor_operands(&self, _: &Body<'a>, _: OpId, index: u32) -> SuccessorOperands<'a> {
        group_successor(self, 1 + index as usize)
    }

    fn get_successor_block_argument(&self, b: &Body<'a>, op: OpId, operand_index: u32) -> Option<ValueId> {
        successor_block_argument(self, b, op, operand_index)
    }

    fn get_successor_for_operands(&self, _: &Body<'a>, _: OpId, operands: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        Body::selector_of(&operands[0]).map(|v| if v & 1 == 1 { self.true_dest } else { self.false_dest })
    }

    fn are_types_compatible(&self, _: &Body<'a>, _: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

impl<'a> WeightedBranchOpInterface<'a, BodyCx> for CondBr<'a> {
    fn get_weights(&self, _: &Body<'a>, _: OpId) -> Vec<i32> {
        self.branch_weights.clone().unwrap_or_default()
    }

    fn set_weights(&mut self, weights: &[i32]) {
        self.branch_weights = (!weights.is_empty()).then(|| weights.to_vec());
    }
}

impl<'a> BranchOpInterface<'a, BodyCx> for Switch<'a> {
    fn get_successor_operands(&self, _: &Body<'a>, _: OpId, index: u32) -> SuccessorOperands<'a> {
        if index == 0 {
            return group_successor(self, 1);
        }
        case_successor(self, 2, &self.case_operand_segments, "case_operand_segments", index as usize - 1)
    }

    fn get_successor_block_argument(&self, b: &Body<'a>, op: OpId, operand_index: u32) -> Option<ValueId> {
        successor_block_argument(self, b, op, operand_index)
    }

    fn get_successor_for_operands(&self, _: &Body<'a>, _: OpId, operands: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        let Some(cases) = self.case_values.as_ref().and_then(|a| Const::try_from(a).ok()) else { return Some(self.default_destination) };
        let v = Body::selector_of(&operands[0])?;
        let n = cases.ty.element_count().unwrap_or(0);
        Some((0..n).find(|i| cases.at(*i).int().is_some_and(|x| x.signed() == v)).map_or(self.default_destination, |i| self.case_destinations[i]))
    }

    fn are_types_compatible(&self, _: &Body<'a>, _: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

#[cfg(feature = "dialect.bufferization")]
mod bufferizable {
    use alloc::vec::Vec;

    use mlirformat::Error;

    use crate::{AliasingValue, AnalysisState, Body, BufferRelation, Bufferizable, BufferizationOptions, OpId, Rewriter};
use mlirformat::interfaces::types::{Operand};

    pub(super) struct Branch;

    impl Bufferizable for Branch {
        fn reads(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn writes(&self, _: &AnalysisState<'_>, _: &Body<'_>, _: Operand) -> bool {
            false
        }

        fn aliasing_values(&self, _: &AnalysisState<'_>, b: &Body<'_>, (op, i): Operand) -> Vec<AliasingValue> {
            b[op]
                .successors()
                .iter()
                .enumerate()
                .filter_map(|(k, blk)| {
                    let r = b.successor_operands(op, k)?;
                    r.contains(&i).then(|| AliasingValue { value: b[*blk].args[i - r.start], relation: BufferRelation::Equivalent, definite: false })
                })
                .collect()
        }

        fn bufferize(&self, _: &mut Rewriter<'_, '_>, _: &BufferizationOptions, _: OpId) -> Result<(), Error> {
            Ok(())
        }
    }
}
