#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Transfer control flow to address in `$addr`. A list of possible target
/// blocks in `$successors` can be provided and maybe used as a hint in LLVM:
///
/// ```mlir
/// ...
/// llvm.func @g(...
///   %dest = llvm.blockaddress <function = @g, tag = <id = 0>> : !llvm.ptr
///   llvm.indirectbr %dest : !llvm.ptr, [
///     ^head
///   ]
/// ^head:
///   llvm.blocktag <id = 0>
///   llvm.return %arg0 : i32
///   ...
/// ```
///
/// It also supports a list of operands that can be passed to a target block:
///
/// ```mlir
///   llvm.indirectbr %dest : !llvm.ptr, [
///     ^head(%arg0 : i32),
///     ^tail(%arg1, %arg0 : i32, i32)
///   ]
/// ^head(%r0 : i32):
///   llvm.return %r0 : i32
/// ^tail(%r1 : i32, %r2 : i32):
///   ...
/// ```
#[mlir::op(
    "llvm.indirectbr",
    format = "$addr `:` type($addr) `,` custom<IndirectBrOpSucessors>(ref(type($addr)), $successors, $succOperands, type($succOperands)) attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    ods("indbr_operand_segments" = C::DenseArray {
        elem: Elem::Int(32),
        order: None,
        min: None
    }),
    types(
        "addr" = Tp::Dialect("llvm.ptr"),
        "succOperands" = Tp::Not(&Tp::Token)
    )
)]
pub struct IndirectBrOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(succ_operands_ty, name = "succOperands", groups = "indbr_operand_segments")]
    pub succ_operands: Vec<ValueId>,
    #[attr(dense = "i32")]
    pub indbr_operand_segments: Attribute<'a>,
    #[successor]
    pub successors: Vec<BlockId>,
    pub addr_ty: Type<'a>,
    pub succ_operands_ty: Vec<Type<'a>>,
}

impl<'a> crate::BranchOpInterface<'a> for IndirectBrOp<'a> {
    // operand groups: address (0), the successors' (1, sliced by indbr_operand_segments)
    fn get_successor_operands<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, index: u32) -> crate::SuccessorOperands<'a> {
        crate::case_successor(ssa, op, 1, &self.indbr_operand_segments, "indbr_operand_segments", index as usize)
    }

    fn get_successor_block_argument<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId, operand_index: u32) -> Option<ValueId> {
        crate::successor_block_argument(self, ssa, op, operand_index)
    }

    fn get_successor_for_operands<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        None
    }

    fn are_types_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept indirectbr_accept_0 {
            input: r#"llvm.func @ib1(%dest : !llvm.ptr) {
  llvm.indirectbr %dest : !llvm.ptr, []
}
"#,
            custom: r#"module {
  llvm.func @ib1(%arg0: !llvm.ptr) {
    llvm.indirectbr %arg0 : !llvm.ptr, []
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "ib1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "llvm.indirectbr"(%arg0) <{indbr_operand_segments = array<i32>}> : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept indirectbr_accept_1 {
            input: r#"llvm.func @ib0(%dest : !llvm.ptr, %arg0 : i32, %arg1 : i32) -> i32 {
  llvm.indirectbr %dest : !llvm.ptr, [
  ^head(%arg0 : i32),
  ^tail(%arg1, %arg0 : i32, i32)
  ]
^head(%r0 : i32):
  llvm.return %r0 : i32
^tail(%r1 : i32, %r2 : i32):
  %r = llvm.add %r1, %r2 : i32
  llvm.return %r : i32
}
"#,
            custom: r#"module {
  llvm.func @ib0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32) -> i32 {
    llvm.indirectbr %arg0 : !llvm.ptr, [
    ^bb1(%arg1 : i32),
    ^bb2(%arg2, %arg1 : i32, i32)
    ]
  ^bb1(%0: i32):  // pred: ^bb0
    llvm.return %0 : i32
  ^bb2(%1: i32, %2: i32):  // pred: ^bb0
    %3 = llvm.add %1, %2 : i32
    llvm.return %3 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "ib0", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32):
    "llvm.indirectbr"(%arg0, %arg1, %arg2, %arg1)[^bb1, ^bb2] <{indbr_operand_segments = array<i32: 1, 2>}> : (!llvm.ptr, i32, i32, i32) -> ()
  ^bb1(%0: i32):  // pred: ^bb0
    "llvm.return"(%0) : (i32) -> ()
  ^bb2(%1: i32, %2: i32):  // pred: ^bb0
    %3 = "llvm.add"(%1, %2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "llvm.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept indirectbr_accept_2 {
            input: r#"llvm.func @callee(!llvm.ptr, i32, i32) -> i32

llvm.func @test_indirectbr_phi(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg3: i32) -> i32 {
  %0 = llvm.mlir.undef : i1
  %2 = llvm.blockaddress <function = @test_indirectbr_phi, tag = <id = 1>> : !llvm.ptr
  %3 = llvm.mlir.constant(1 : i32) : i32
  %4 = llvm.mlir.constant(2 : i32) : i32
  %5 = llvm.select %0, %2, %arg0 : i1, !llvm.ptr
  llvm.indirectbr %5 : !llvm.ptr, [
  ^bb1,
  ^bb2(%3 : i32)
  ]
^bb1:
  %6 = llvm.select %0, %2, %arg0 : i1, !llvm.ptr
  llvm.indirectbr %6 : !llvm.ptr, [
  ^bb2(%4 : i32),
  ^bb3
  ]
^bb2(%7: i32):
  %8 = llvm.call @callee(%arg1, %arg3, %7) : (!llvm.ptr, i32, i32) -> i32
  llvm.return %8 : i32
^bb3:
  llvm.blocktag <id = 1>
  llvm.return %arg3 : i32
}
"#,
            custom: r#"module {
  llvm.func @callee(!llvm.ptr, i32, i32) -> i32
  llvm.func @test_indirectbr_phi(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i32) -> i32 {
    %0 = llvm.mlir.undef : i1
    %1 = llvm.blockaddress <function = @test_indirectbr_phi, tag = <id = 1>> : !llvm.ptr
    %2 = llvm.mlir.constant(1 : i32) : i32
    %3 = llvm.mlir.constant(2 : i32) : i32
    %4 = llvm.select %0, %1, %arg0 : i1, !llvm.ptr
    llvm.indirectbr %4 : !llvm.ptr, [
    ^bb1,
    ^bb2(%2 : i32)
    ]
  ^bb1:  // pred: ^bb0
    %5 = llvm.select %0, %1, %arg0 : i1, !llvm.ptr
    llvm.indirectbr %5 : !llvm.ptr, [
    ^bb2(%3 : i32),
    ^bb3
    ]
  ^bb2(%6: i32):  // 2 preds: ^bb0, ^bb1
    %7 = llvm.call @callee(%arg1, %arg2, %6) : (!llvm.ptr, i32, i32) -> i32
    llvm.return %7 : i32
  ^bb3:  // pred: ^bb1
    llvm.blocktag <id = 1>
    llvm.return %arg2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "callee", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr, ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_indirectbr_phi", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i32):
    %0 = "llvm.mlir.undef"() : () -> i1
    %1 = "llvm.blockaddress"() <{block_addr = #llvm.blockaddress<function = @test_indirectbr_phi, tag = <id = 1>>}> : () -> !llvm.ptr
    %2 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %3 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    %4 = "llvm.select"(%0, %1, %arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, !llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "llvm.indirectbr"(%4, %2)[^bb1, ^bb2] <{indbr_operand_segments = array<i32: 0, 1>}> : (!llvm.ptr, i32) -> ()
  ^bb1:  // pred: ^bb0
    %5 = "llvm.select"(%0, %1, %arg0) <{fastmathFlags = #llvm.fastmath<none>}> : (i1, !llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "llvm.indirectbr"(%5, %3)[^bb2, ^bb3] <{indbr_operand_segments = array<i32: 1, 0>}> : (!llvm.ptr, i32) -> ()
  ^bb2(%6: i32):  // 2 preds: ^bb0, ^bb1
    %7 = "llvm.call"(%arg1, %arg2, %6) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @callee, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 3, 0>}> : (!llvm.ptr, i32, i32) -> i32
    "llvm.return"(%7) : (i32) -> ()
  ^bb3:  // pred: ^bb1
    "llvm.blocktag"() <{tag = #llvm.blocktag<id = 1>}> : () -> ()
    "llvm.return"(%arg2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
