#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.switch",
    format = "$value `:` type($value) `,` $defaultDestination (`(` $defaultOperands^ `:` type($defaultOperands) `)`)? custom<SwitchOpCases>(ref(type($value)), $case_values, $caseDestinations, $caseOperands, type($caseOperands)) attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        AttrSizedOperandSegments,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    ods(
        "case_operand_segments" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "branch_weights" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        }
    ),
    types(
        "value" = Tp::Int(
            None,
            Some(Sign::Signless)
        ),
        "defaultOperands" = Tp::Not(&Tp::Token),
        "caseOperands" = Tp::Not(&Tp::Token)
    )
)]
pub struct SwitchOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(default_operands_ty, name = "defaultOperands")]
    pub default_operands: Vec<ValueId>,
    #[slot(case_operands_ty, name = "caseOperands", groups = "case_operand_segments")]
    pub case_operands: Vec<ValueId>,
    pub case_values: Option<Attribute<'a>>,
    #[attr(dense = "i32")]
    pub case_operand_segments: Attribute<'a>,
    #[attr(dense = "i32")]
    pub branch_weights: Option<Attribute<'a>>,
    #[successor(name = "defaultDestination")]
    pub default_destination: BlockId,
    #[successor(name = "caseDestinations")]
    pub case_destinations: Vec<BlockId>,
    pub value_ty: Type<'a>,
    pub default_operands_ty: Vec<Type<'a>>,
    pub case_operands_ty: Vec<Type<'a>>,
}

impl<'a> crate::BranchOpInterface<'a> for SwitchOp<'a> {
    // operand groups: value (0), default's (1), the cases' (2, sliced by case_operand_segments);
    // successors: the default, then the cases
    fn get_successor_operands<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, index: u32) -> crate::SuccessorOperands<'a> {
        if index == 0 {
            return crate::group_successor(ssa, op, 1);
        }
        crate::case_successor(ssa, op, 2, &self.case_operand_segments, "case_operand_segments", index as usize - 1)
    }

    fn get_successor_block_argument<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, operand_index: u32) -> Option<ValueId> {
        crate::successor_block_argument(self, ssa, op, operand_index)
    }

    fn get_successor_for_operands<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, operands: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        let succs = ssa.successors(op);
        let default = *succs.first()?;
        let Some(cases) = self.case_values.as_ref().and_then(|a| mlircontext::Const::try_from(a).ok()) else { return Some(default) };
        let v = crate::selector_of(operands.first()?)?;
        let n = cases.ty.element_count().unwrap_or(0);
        Some((0..n).find(|i| cases.at(*i).int().is_some_and(|x| x.signed() == v)).map_or(default, |i| succs[1 + i]))
    }

    fn are_types_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept switch_accept_0 {
            input: r#"llvm.func @switch_empty(%arg0 : i32) -> i32 {
  llvm.switch %arg0 : i32, ^bb1 [
  ]

^bb1:
  llvm.return %arg0 : i32
}
"#,
            custom: r#"module {
  llvm.func @switch_empty(%arg0: i32) -> i32 {
    llvm.switch %arg0 : i32, ^bb1 [
    ]
  ^bb1:  // pred: ^bb0
    llvm.return %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "switch_empty", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "llvm.switch"(%arg0)[^bb1] <{case_operand_segments = array<i32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
  ^bb1:  // pred: ^bb0
    "llvm.return"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept switch_accept_1 {
            input: r#"omp.private {type = private} @_QFEi_private_i32 : i32
llvm.func @_QPprivate_alloc_with_switch() {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(30 : i32) : i32
  %2 = llvm.mlir.constant(1 : i64) : i64
  %3 = llvm.alloca %2 x i32 {bindc_name = "n"} : (i64) -> !llvm.ptr
  %4 = llvm.alloca %2 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
  llvm.store %0, %3 : i32, !llvm.ptr
  %5 = llvm.load %3 : !llvm.ptr -> i32
  llvm.switch %5 : i32, ^bb1 [
    1: ^bb1,
    2: ^bb2
  ]
^bb1:  // 2 preds: ^bb0, ^bb0
  omp.simd private(@_QFEi_private_i32 %4 -> %arg0 : !llvm.ptr) {
    omp.loop_nest (%arg1) : i32 = (%0) to (%1) inclusive step (%0) {
      llvm.store %arg1, %arg0 : i32, !llvm.ptr
      omp.yield
    }
  }
  llvm.br ^bb2
^bb2:  // 2 preds: ^bb0, ^bb1
  llvm.return
}
"#,
            custom: r#"module {
  omp.private {type = private} @_QFEi_private_i32 : i32
  llvm.func @_QPprivate_alloc_with_switch() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(30 : i32) : i32
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x i32 {bindc_name = "n"} : (i64) -> !llvm.ptr
    %4 = llvm.alloca %2 x i32 {bindc_name = "i"} : (i64) -> !llvm.ptr
    llvm.store %0, %3 : i32, !llvm.ptr
    %5 = llvm.load %3 : !llvm.ptr -> i32
    llvm.switch %5 : i32, ^bb1 [
      1: ^bb1,
      2: ^bb2
    ]
  ^bb1:  // 2 preds: ^bb0, ^bb0
    omp.simd private(@_QFEi_private_i32 %4 -> %arg0 : !llvm.ptr) {
      omp.loop_nest (%arg1) : i32 = (%0) to (%1) inclusive step (%0) {
        llvm.store %arg1, %arg0 : i32, !llvm.ptr
        omp.yield
      }
    }
    llvm.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFEi_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QPprivate_alloc_with_switch", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 30 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %3 = "llvm.alloca"(%2) <{elem_type = i32}> {bindc_name = "n"} : (i64) -> !llvm.ptr
    %4 = "llvm.alloca"(%2) <{elem_type = i32}> {bindc_name = "i"} : (i64) -> !llvm.ptr
    "llvm.store"(%0, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    %5 = "llvm.load"(%3) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
    "llvm.switch"(%5)[^bb1, ^bb1, ^bb2] <{case_operand_segments = array<i32: 0, 0>, case_values = dense<[1, 2]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 0, 0>}> : (i32) -> ()
  ^bb1:  // 2 preds: ^bb0, ^bb0
    "omp.simd"(%4) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0>, private_syms = [@_QFEi_private_i32]}> ({
    ^bb0(%arg0: !llvm.ptr):
      "omp.loop_nest"(%0, %1, %0) <{loop_inclusive}> ({
      ^bb0(%arg1: i32):
        "llvm.store"(%arg1, %arg0) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept switch_accept_2 {
            input: r#"llvm.func @duplicate_block_in_switch(%cond : i32, %arg1: f32, %arg2: f32) {
  llvm.switch %cond : i32, ^bb1(%arg1: f32) [
    105: ^bb2,
    108: ^bb3(%arg2: f32),
    106: ^bb2
  ]

^bb1(%arg3: f32):
  llvm.call @bar(%arg3): (f32) -> ()
  llvm.return

^bb2:
  llvm.call @baz() : () -> ()
  llvm.return

^bb3(%arg4: f32):
  llvm.call @qux(%arg4) : (f32) -> ()
  llvm.return
}







llvm.func @duplicate_block_with_args_in_switch(%cond : i32, %arg1: f32, %arg2: f32) {
  llvm.switch %cond : i32, ^bb1(%arg1: f32) [
    106: ^bb3(%arg1: f32),
    105: ^bb2,
    108: ^bb3(%arg2: f32)
  ]

^bb1(%arg3: f32):
  llvm.call @bar(%arg3): (f32) -> ()
  llvm.return

^bb2:
  llvm.call @baz() : () -> ()
  llvm.return

^bb3(%arg4: f32):
  llvm.call @qux(%arg4) : (f32) -> ()
  llvm.return
}

llvm.func @bar(f32)
llvm.func @baz()
llvm.func @qux(f32)
"#,
            custom: r#"module {
  llvm.func @duplicate_block_in_switch(%arg0: i32, %arg1: f32, %arg2: f32) {
    llvm.switch %arg0 : i32, ^bb1(%arg1 : f32) [
      105: ^bb2,
      108: ^bb3(%arg2 : f32),
      106: ^bb2
    ]
  ^bb1(%0: f32):  // pred: ^bb0
    llvm.call @bar(%0) : (f32) -> ()
    llvm.return
  ^bb2:  // 2 preds: ^bb0, ^bb0
    llvm.call @baz() : () -> ()
    llvm.return
  ^bb3(%1: f32):  // pred: ^bb0
    llvm.call @qux(%1) : (f32) -> ()
    llvm.return
  }
  llvm.func @duplicate_block_with_args_in_switch(%arg0: i32, %arg1: f32, %arg2: f32) {
    llvm.switch %arg0 : i32, ^bb1(%arg1 : f32) [
      106: ^bb3(%arg1 : f32),
      105: ^bb2,
      108: ^bb3(%arg2 : f32)
    ]
  ^bb1(%0: f32):  // pred: ^bb0
    llvm.call @bar(%0) : (f32) -> ()
    llvm.return
  ^bb2:  // pred: ^bb0
    llvm.call @baz() : () -> ()
    llvm.return
  ^bb3(%1: f32):  // 2 preds: ^bb0, ^bb0
    llvm.call @qux(%1) : (f32) -> ()
    llvm.return
  }
  llvm.func @bar(f32)
  llvm.func @baz()
  llvm.func @qux(f32)
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "duplicate_block_in_switch", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: i32, %arg4: f32, %arg5: f32):
    "llvm.switch"(%arg3, %arg4, %arg5)[^bb1, ^bb2, ^bb3, ^bb2] <{case_operand_segments = array<i32: 0, 1, 0>, case_values = dense<[105, 108, 106]> : vector<3xi32>, operandSegmentSizes = array<i32: 1, 1, 1>}> : (i32, f32, f32) -> ()
  ^bb1(%2: f32):  // pred: ^bb0
    "llvm.call"(%2) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @bar, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.return"() : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb0
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @baz, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  ^bb3(%3: f32):  // pred: ^bb0
    "llvm.call"(%3) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @qux, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "duplicate_block_with_args_in_switch", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: f32, %arg2: f32):
    "llvm.switch"(%arg0, %arg1, %arg1, %arg2)[^bb1, ^bb3, ^bb2, ^bb3] <{case_operand_segments = array<i32: 1, 0, 1>, case_values = dense<[106, 105, 108]> : vector<3xi32>, operandSegmentSizes = array<i32: 1, 1, 2>}> : (i32, f32, f32, f32) -> ()
  ^bb1(%0: f32):  // pred: ^bb0
    "llvm.call"(%0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @bar, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.return"() : () -> ()
  ^bb2:  // pred: ^bb0
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @baz, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  ^bb3(%1: f32):  // 2 preds: ^bb0, ^bb0
    "llvm.call"(%1) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @qux, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (f32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32)>, linkage = #llvm.linkage<external>, sym_name = "bar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "baz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (f32)>, linkage = #llvm.linkage<external>, sym_name = "qux", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept switch_cover_0 {
            input: r#"llvm.func @switch_args(%arg0: i32) -> i32 {
  %0 = llvm.mlir.constant(5 : i32) : i32
  %1 = llvm.mlir.constant(7 : i32) : i32
  %2 = llvm.mlir.constant(11 : i32) : i32
  llvm.switch %arg0 : i32, ^bb1 [
    -1: ^bb2(%0 : i32),
    1: ^bb3(%1, %2 : i32, i32)
  ]

^bb1:  // pred: ^bb0
  llvm.return %arg0 : i32

^bb2(%3: i32): // pred: ^bb0
  llvm.return %1 : i32

^bb3(%4: i32, %5: i32): // pred: ^bb0
  llvm.return %4 : i32
}

llvm.func @switch_weights(%arg0: i32) -> i32 {
  %0 = llvm.mlir.constant(19 : i32) : i32
  %1 = llvm.mlir.constant(23 : i32) : i32
  %2 = llvm.mlir.constant(29 : i32) : i32
  llvm.switch %arg0 : i32, ^bb1(%0 : i32) [
    9: ^bb2(%1, %2 : i32, i32),
    99: ^bb3
  ] {branch_weights = array<i32 : 13, 17, 19>}

^bb1(%3: i32):  // pred: ^bb0
  llvm.return %3 : i32

^bb2(%4: i32, %5: i32): // pred: ^bb0
  llvm.return %5 : i32

^bb3: // pred: ^bb0
  llvm.return %arg0 : i32
}
"#,
            custom: r#"module {
  llvm.func @switch_args(%arg0: i32) -> i32 {
    %0 = llvm.mlir.constant(5 : i32) : i32
    %1 = llvm.mlir.constant(7 : i32) : i32
    %2 = llvm.mlir.constant(11 : i32) : i32
    llvm.switch %arg0 : i32, ^bb1 [
      -1: ^bb2(%0 : i32),
      1: ^bb3(%1, %2 : i32, i32)
    ]
  ^bb1:  // pred: ^bb0
    llvm.return %arg0 : i32
  ^bb2(%3: i32):  // pred: ^bb0
    llvm.return %1 : i32
  ^bb3(%4: i32, %5: i32):  // pred: ^bb0
    llvm.return %4 : i32
  }
  llvm.func @switch_weights(%arg0: i32) -> i32 {
    %0 = llvm.mlir.constant(19 : i32) : i32
    %1 = llvm.mlir.constant(23 : i32) : i32
    %2 = llvm.mlir.constant(29 : i32) : i32
    llvm.switch %arg0 : i32, ^bb1(%0 : i32) [
      9: ^bb2(%1, %2 : i32, i32),
      99: ^bb3
    ] {branch_weights = array<i32: 13, 17, 19>}
  ^bb1(%3: i32):  // pred: ^bb0
    llvm.return %3 : i32
  ^bb2(%4: i32, %5: i32):  // pred: ^bb0
    llvm.return %5 : i32
  ^bb3:  // pred: ^bb0
    llvm.return %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "switch_args", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: i32):
    %6 = "llvm.mlir.constant"() <{value = 5 : i32}> : () -> i32
    %7 = "llvm.mlir.constant"() <{value = 7 : i32}> : () -> i32
    %8 = "llvm.mlir.constant"() <{value = 11 : i32}> : () -> i32
    "llvm.switch"(%arg1, %6, %7, %8)[^bb1, ^bb2, ^bb3] <{case_operand_segments = array<i32: 1, 2>, case_values = dense<[-1, 1]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 0, 3>}> : (i32, i32, i32, i32) -> ()
  ^bb1:  // pred: ^bb0
    "llvm.return"(%arg1) : (i32) -> ()
  ^bb2(%9: i32):  // pred: ^bb0
    "llvm.return"(%7) : (i32) -> ()
  ^bb3(%10: i32, %11: i32):  // pred: ^bb0
    "llvm.return"(%10) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "switch_weights", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.mlir.constant"() <{value = 19 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 23 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = 29 : i32}> : () -> i32
    "llvm.switch"(%arg0, %0, %1, %2)[^bb1, ^bb2, ^bb3] <{branch_weights = array<i32: 13, 17, 19>, case_operand_segments = array<i32: 2, 0>, case_values = dense<[9, 99]> : vector<2xi32>, operandSegmentSizes = array<i32: 1, 1, 2>}> : (i32, i32, i32, i32) -> ()
  ^bb1(%3: i32):  // pred: ^bb0
    "llvm.return"(%3) : (i32) -> ()
  ^bb2(%4: i32, %5: i32):  // pred: ^bb0
    "llvm.return"(%5) : (i32) -> ()
  ^bb3:  // pred: ^bb0
    "llvm.return"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
