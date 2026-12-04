#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.shufflevector`: Construct a permutation of two vectors.
///
/// Generic form only (directive `custom<ShuffleType>`).
#[mlir::op(
    "llvm.shufflevector",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("mask" = C::DenseArray {
        elem: Elem::Int(32),
        order: None,
        min: None
    }),
    kinds(
        operands = [
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    matches("all of {v1, v2} have same type" = Same(
        What::Type,
        &[
            "v1",
            "v2"
        ]
    ))
)]
pub struct ShuffleVectorOp<'a> {
    #[slot(v1_ty)]
    pub v1: ValueId,
    #[slot(v1_ty)]
    pub v2: ValueId,
    #[attr(dense = "i32")]
    pub mask: Attribute<'a>,
    pub v1_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept shufflevector_accept_0 {
            input: r#"llvm.func @fold_shufflevector(%v1 : vector<1xf32>, %v2 : vector<1xf32>) -> vector<1xf32> {
  %c = llvm.shufflevector %v1, %v2 [0] : vector<1xf32>
  llvm.return %c : vector<1xf32>
}
"#,
            custom: r#"module {
  llvm.func @fold_shufflevector(%arg0: vector<1xf32>, %arg1: vector<1xf32>) -> vector<1xf32> {
    %0 = llvm.shufflevector %arg0, %arg1 [0] : vector<1xf32> 
    llvm.return %0 : vector<1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<1xf32> (vector<1xf32>, vector<1xf32>)>, linkage = #llvm.linkage<external>, sym_name = "fold_shufflevector", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<1xf32>, %arg1: vector<1xf32>):
    %0 = "llvm.shufflevector"(%arg0, %arg1) <{mask = array<i32: 0>}> : (vector<1xf32>, vector<1xf32>) -> vector<1xf32>
    "llvm.return"(%0) : (vector<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shufflevector_accept_1 {
            input: r#"module @test_non_private_addrspace {
  llvm.func @test_non_private_addrspace(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<1>, %arg2: !llvm.ptr<1>) {
    %0 = llvm.load %arg0 : !llvm.ptr<1> -> vector<8xi16>
    %1 = llvm.shufflevector %0, %0 [0, 1, 2, 3] : vector<8xi16>
    %2 = llvm.shufflevector %0, %0 [4, 5, 6, 7] : vector<8xi16>
    llvm.store %1, %arg1 : vector<4xi16>, !llvm.ptr<1>
    llvm.store %2, %arg2 : vector<4xi16>, !llvm.ptr<1>
    llvm.return
  }
}
"#,
            custom: r#"module @test_non_private_addrspace {
  llvm.func @test_non_private_addrspace(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<1>, %arg2: !llvm.ptr<1>) {
    %0 = llvm.load %arg0 : !llvm.ptr<1> -> vector<8xi16>
    %1 = llvm.shufflevector %0, %0 [0, 1, 2, 3] : vector<8xi16> 
    %2 = llvm.shufflevector %0, %0 [4, 5, 6, 7] : vector<8xi16> 
    llvm.store %1, %arg1 : vector<4xi16>, !llvm.ptr<1>
    llvm.store %2, %arg2 : vector<4xi16>, !llvm.ptr<1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "test_non_private_addrspace"}> ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<1>, ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "test_non_private_addrspace", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<1>, %arg2: !llvm.ptr<1>):
    %0 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr<1>) -> vector<8xi16>
    %1 = "llvm.shufflevector"(%0, %0) <{mask = array<i32: 0, 1, 2, 3>}> : (vector<8xi16>, vector<8xi16>) -> vector<4xi16>
    %2 = "llvm.shufflevector"(%0, %0) <{mask = array<i32: 4, 5, 6, 7>}> : (vector<8xi16>, vector<8xi16>) -> vector<4xi16>
    "llvm.store"(%1, %arg1) <{ordering = 0 : i64}> : (vector<4xi16>, !llvm.ptr<1>) -> ()
    "llvm.store"(%2, %arg2) <{ordering = 0 : i64}> : (vector<4xi16>, !llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept shufflevector_accept_2 {
            input: r#"module @test_match_fail {
  llvm.func @test_match_fail(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: !llvm.ptr) {
    %0 = llvm.load %arg0 : !llvm.ptr -> vector<4xi16>
    %1 = llvm.load %arg1 : !llvm.ptr -> vector<4xi16>
    %2 = llvm.shufflevector %0, %1 [0, 1, 2, 3, 4, 5, 6, 7] : vector<4xi16>
    %3 = llvm.shufflevector %0, %0 [0, 1, 2, 3, 4, 5, 6, 7] : vector<4xi16>
    %4 = llvm.shufflevector %2, %2 [0, 1, 2, 3, 4, 5] : vector<8xi16>
    %5 = llvm.shufflevector %3, %3 [0, 1, 2, 3, 4, 5] : vector<8xi16>
    llvm.store %4, %arg2 : vector<6xi16>, !llvm.ptr
    llvm.store %5, %arg3 : vector<6xi16>, !llvm.ptr
    llvm.return
  }
}
"#,
            custom: r#"module @test_match_fail {
  llvm.func @test_match_fail(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: !llvm.ptr) {
    %0 = llvm.load %arg0 : !llvm.ptr -> vector<4xi16>
    %1 = llvm.load %arg1 : !llvm.ptr -> vector<4xi16>
    %2 = llvm.shufflevector %0, %1 [0, 1, 2, 3, 4, 5, 6, 7] : vector<4xi16> 
    %3 = llvm.shufflevector %0, %0 [0, 1, 2, 3, 4, 5, 6, 7] : vector<4xi16> 
    %4 = llvm.shufflevector %2, %2 [0, 1, 2, 3, 4, 5] : vector<8xi16> 
    %5 = llvm.shufflevector %3, %3 [0, 1, 2, 3, 4, 5] : vector<8xi16> 
    llvm.store %4, %arg2 : vector<6xi16>, !llvm.ptr
    llvm.store %5, %arg3 : vector<6xi16>, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "test_match_fail"}> ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "test_match_fail", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: !llvm.ptr, %arg3: !llvm.ptr):
    %0 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> vector<4xi16>
    %1 = "llvm.load"(%arg1) <{ordering = 0 : i64}> : (!llvm.ptr) -> vector<4xi16>
    %2 = "llvm.shufflevector"(%0, %1) <{mask = array<i32: 0, 1, 2, 3, 4, 5, 6, 7>}> : (vector<4xi16>, vector<4xi16>) -> vector<8xi16>
    %3 = "llvm.shufflevector"(%0, %0) <{mask = array<i32: 0, 1, 2, 3, 4, 5, 6, 7>}> : (vector<4xi16>, vector<4xi16>) -> vector<8xi16>
    %4 = "llvm.shufflevector"(%2, %2) <{mask = array<i32: 0, 1, 2, 3, 4, 5>}> : (vector<8xi16>, vector<8xi16>) -> vector<6xi16>
    %5 = "llvm.shufflevector"(%3, %3) <{mask = array<i32: 0, 1, 2, 3, 4, 5>}> : (vector<8xi16>, vector<8xi16>) -> vector<6xi16>
    "llvm.store"(%4, %arg2) <{ordering = 0 : i64}> : (vector<6xi16>, !llvm.ptr) -> ()
    "llvm.store"(%5, %arg3) <{ordering = 0 : i64}> : (vector<6xi16>, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
