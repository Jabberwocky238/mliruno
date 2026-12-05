use super::*;

#[mlir::op(
    "cf.cond_br",
    format = "$condition (`weights` `(` $branch_weights^ `)`)? `,` $trueDest (`(` $trueDestOperands^ `:` type($trueDestOperands) `)`)? `,` $falseDest (`(` $falseDestOperands^ `:` type($falseDestOperands) `)`)? attr-dict",
    traits(IsTerminator),
    types(
        "condition" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "trueDestOperands" = Tp::Not(&Tp::Token),
        "falseDestOperands" = Tp::Not(&Tp::Token)
    )
)]
pub struct CondBr<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    pub branch_weights: Option<Vec<i32>>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[slot(true_types, name = "trueDestOperands")]
    pub true_dest_operands: Vec<ValueId>,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[slot(false_types, name = "falseDestOperands")]
    pub false_dest_operands: Vec<ValueId>,
    #[dtype(i1)]
    pub condition_ty: Type<'a>,
    pub true_types: Vec<Type<'a>>,
    pub false_types: Vec<Type<'a>>,
}


impl<'a> crate::BranchOpInterface<'a> for CondBr<'a> {
    // operand groups: condition (0), true destination's (1), false destination's (2)
    fn get_successor_operands<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, index: u32) -> crate::SuccessorOperands<'a> {
        crate::group_successor(ssa, op, 1 + index as usize)
    }

    fn get_successor_block_argument<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, operand_index: u32) -> Option<ValueId> {
        crate::successor_block_argument(self, ssa, op, operand_index)
    }

    fn get_successor_for_operands<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, operands: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        let v = crate::selector_of(operands.first()?)?;
        ssa.successors(op).get(if v & 1 == 1 { 0 } else { 1 }).copied()
    }

    fn are_types_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cond_br_hand {
            input: r#"func.func @f(%c: i1, %x: i32) -> i32 {
  cf.cond_br %c, ^bb1(%x : i32), ^bb2
^bb1(%a: i32):
  return %a : i32
^bb2:
  return %x : i32
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i1, %arg1: i32) -> i32 {
    cf.cond_br %arg0, ^bb1(%arg1 : i32), ^bb2
  ^bb1(%0: i32):  // pred: ^bb0
    return %0 : i32
  ^bb2:  // pred: ^bb0
    return %arg1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, i32) -> i32, sym_name = "f"}> ({
  ^bb0(%arg0: i1, %arg1: i32):
    "cf.cond_br"(%arg0, %arg1)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (i1, i32) -> ()
  ^bb1(%0: i32):  // pred: ^bb0
    "func.return"(%0) : (i32) -> ()
  ^bb2:  // pred: ^bb0
    "func.return"(%arg1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
