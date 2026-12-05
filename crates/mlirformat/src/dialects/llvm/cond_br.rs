#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.cond_br",
    format = "$condition (`weights` `(` $branch_weights^ `)`)? `,` $trueDest (`(` $trueDestOperands^ `:` type($trueDestOperands) `)`)? `,` $falseDest (`(` $falseDestOperands^ `:` type($falseDestOperands) `)`)? attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    ods("branch_weights" = C::DenseArray {
        elem: Elem::Int(32),
        order: None,
        min: None
    }),
    types("condition" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct CondBrOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(true_dest_operands_ty, name = "trueDestOperands")]
    pub true_dest_operands: Vec<ValueId>,
    #[slot(false_dest_operands_ty, name = "falseDestOperands")]
    pub false_dest_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'a>>,
    #[attr(dialect = "llvm.loop_annotation")]
    pub loop_annotation: Option<Attribute<'a>>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[dtype(is = i1)]
    pub condition_ty: Type<'a>,
    pub true_dest_operands_ty: Vec<Type<'a>>,
    pub false_dest_operands_ty: Vec<Type<'a>>,
}

impl<'a> crate::BranchOpInterface<'a> for CondBrOp<'a> {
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
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cond_br_accept_0 {
            input: r#"func.func @return() {
  llvm.return
}

func.func @control_flow(%cond : i1) {
  llvm.br ^bb1
^bb1:
  llvm.cond_br %cond, ^bb2, ^bb1
^bb2:
   llvm.return
}
"#,
            custom: r#"module {
  func.func @return() {
    llvm.return
  }
  func.func @control_flow(%arg0: i1) {
    llvm.br ^bb1
  ^bb1:  // 2 preds: ^bb0, ^bb1
    llvm.cond_br %arg0, ^bb2, ^bb1
  ^bb2:  // pred: ^bb1
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "return"}> ({
    "llvm.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> (), sym_name = "control_flow"}> ({
  ^bb0(%arg0: i1):
    "llvm.br"()[^bb1] : () -> ()
  ^bb1:  // 2 preds: ^bb0, ^bb1
    "llvm.cond_br"(%arg0)[^bb2, ^bb1] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb2:  // pred: ^bb1
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cond_br_accept_1 {
            input: r#"llvm.func @cond_br_weights(%cond : i1, %arg0 : i32,  %arg1 : i32) -> i32 {
  llvm.cond_br %cond weights([5, 10]), ^bb1, ^bb2
^bb1:  // pred: ^bb0
  llvm.return %arg0 : i32
^bb2:  // pred: ^bb0
  llvm.return %arg1 : i32
}
"#,
            custom: r#"module {
  llvm.func @cond_br_weights(%arg0: i1, %arg1: i32, %arg2: i32) -> i32 {
    llvm.cond_br %arg0 weights([5, 10]), ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    llvm.return %arg1 : i32
  ^bb2:  // pred: ^bb0
    llvm.return %arg2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i1, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "cond_br_weights", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1, %arg1: i32, %arg2: i32):
    "llvm.cond_br"(%arg0)[^bb1, ^bb2] <{branch_weights = array<i32: 5, 10>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "llvm.return"(%arg1) : (i32) -> ()
  ^bb2:  // pred: ^bb0
    "llvm.return"(%arg2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cond_br_accept_2 {
            input: r#"llvm.func @addressof_blocks(%arg: i1) -> !llvm.ptr {
  llvm.cond_br %arg, ^bb1, ^bb2
^bb1:
  %0 = llvm.mlir.addressof @foo : !llvm.ptr
  llvm.return %0 : !llvm.ptr
^bb2:
  %1 = llvm.mlir.addressof @foo : !llvm.ptr
  llvm.return %1 : !llvm.ptr
}

llvm.mlir.global constant @foo() : i32
"#,
            custom: r#"module {
  llvm.func @addressof_blocks(%arg0: i1) -> !llvm.ptr {
    llvm.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    %0 = llvm.mlir.addressof @foo : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  ^bb2:  // pred: ^bb0
    %1 = llvm.mlir.addressof @foo : !llvm.ptr
    llvm.return %1 : !llvm.ptr
  }
  llvm.mlir.global external constant @foo() {addr_space = 0 : i32} : i32
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (i1)>, linkage = #llvm.linkage<external>, sym_name = "addressof_blocks", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1):
    "llvm.cond_br"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    %0 = "llvm.mlir.addressof"() <{global_name = @foo}> : () -> !llvm.ptr
    "llvm.return"(%0) : (!llvm.ptr) -> ()
  ^bb2:  // pred: ^bb0
    %1 = "llvm.mlir.addressof"() <{global_name = @foo}> : () -> !llvm.ptr
    "llvm.return"(%1) : (!llvm.ptr) -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, constant, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cond_br_hand_cover_0 {
            input: r#"#loop = #llvm.loop_annotation<disableNonforced = true>
llvm.func @f(%c: i1, %x: i32) -> i32 {
  llvm.cond_br %c, ^bb1(%x : i32), ^bb2(%x : i32) {loop_annotation = #loop}
^bb1(%a: i32):
  llvm.return %a : i32
^bb2(%b: i32):
  llvm.return %b : i32
}
"#,
            custom: r#"#loop_annotation = #llvm.loop_annotation<disableNonforced = true>
module {
  llvm.func @f(%arg0: i1, %arg1: i32) -> i32 {
    llvm.cond_br %arg0, ^bb1(%arg1 : i32), ^bb2(%arg1 : i32) {loop_annotation = #loop_annotation}
  ^bb1(%0: i32):  // pred: ^bb0
    llvm.return %0 : i32
  ^bb2(%1: i32):  // pred: ^bb0
    llvm.return %1 : i32
  }
}

"#,
            generic: r#"#loop_annotation = #llvm.loop_annotation<disableNonforced = true>
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i1, i32)>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1, %arg1: i32):
    "llvm.cond_br"(%arg0, %arg1, %arg1)[^bb1, ^bb2] <{loop_annotation = #loop_annotation, operandSegmentSizes = array<i32: 1, 1, 1>}> : (i1, i32, i32) -> ()
  ^bb1(%0: i32):  // pred: ^bb0
    "llvm.return"(%0) : (i32) -> ()
  ^bb2(%1: i32):  // pred: ^bb0
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
