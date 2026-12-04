#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.fadd",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods("fastmathFlags" = C::Dialect("llvm.fastmath"))
)]
pub struct FAddOp<'a> {
    #[slot(res)]
    pub lhs: ValueId,
    #[slot(res)]
    pub rhs: ValueId,
    #[attr(name = "fastmathFlags", dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fadd_accept_0 {
            input: r#"llvm.func @atomic_update_float_multi_step(%x: !llvm.ptr, %a: f32, %b: f32) {
  omp.atomic.update %x : !llvm.ptr {
  ^bb0(%xval: f32):
    %t = llvm.fmul %xval, %a : f32
    %r = llvm.fadd %t, %b : f32
    omp.yield(%r : f32)
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @atomic_update_float_multi_step(%arg0: !llvm.ptr, %arg1: f32, %arg2: f32) {
    omp.atomic.update %arg0 : !llvm.ptr {
    ^bb0(%arg3: f32):
      %0 = llvm.fmul %arg3, %arg1 : f32
      %1 = llvm.fadd %0, %arg2 : f32
      omp.yield(%1 : f32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, f32, f32)>, linkage = #llvm.linkage<external>, sym_name = "atomic_update_float_multi_step", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: f32, %arg2: f32):
    "omp.atomic.update"(%arg0) ({
    ^bb0(%arg3: f32):
      %0 = "llvm.fmul"(%arg3, %arg1) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
      %1 = "llvm.fadd"(%0, %arg2) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
      "omp.yield"(%1) : (f32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fadd_accept_1 {
            input: r#"llvm.func @fold_extract_sparse() -> f32 {
  %0 = llvm.mlir.constant(sparse<[0], [4.2e+01]> : tensor<4xf32>) : !llvm.array<4 x f32>
  %1 = llvm.extractvalue %0[0] : !llvm.array<4 x f32>
  %2 = llvm.extractvalue %0[1] : !llvm.array<4 x f32>
  %3 = llvm.fadd %1, %2 : f32
  llvm.return %3 : f32
}
"#,
            custom: r#"module {
  llvm.func @fold_extract_sparse() -> f32 {
    %0 = llvm.mlir.constant(sparse<0, 4.200000e+01> : tensor<4xf32>) : !llvm.array<4 x f32>
    %1 = llvm.extractvalue %0[0] : !llvm.array<4 x f32> 
    %2 = llvm.extractvalue %0[1] : !llvm.array<4 x f32> 
    %3 = llvm.fadd %1, %2 : f32
    llvm.return %3 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 ()>, linkage = #llvm.linkage<external>, sym_name = "fold_extract_sparse", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = sparse<0, 4.200000e+01> : tensor<4xf32>}> : () -> !llvm.array<4 x f32>
    %1 = "llvm.extractvalue"(%0) <{position = array<i64: 0>}> : (!llvm.array<4 x f32>) -> f32
    %2 = "llvm.extractvalue"(%0) <{position = array<i64: 1>}> : (!llvm.array<4 x f32>) -> f32
    %3 = "llvm.fadd"(%1, %2) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    "llvm.return"(%3) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fadd_accept_2 {
            input: r#"llvm.func @atomic_update_cmpxchg(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
  %0 = llvm.load %arg1 : !llvm.ptr -> f32
  omp.atomic.update %arg0 : !llvm.ptr {
  ^bb0(%arg2: i32):
    %1 = llvm.sitofp %arg2 : i32 to f32
    %2 = llvm.fadd %1, %0 : f32
    %3 = llvm.fptosi %2 : f32 to i32
    omp.yield(%3 : i32)
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @atomic_update_cmpxchg(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = llvm.load %arg1 : !llvm.ptr -> f32
    omp.atomic.update %arg0 : !llvm.ptr {
    ^bb0(%arg2: i32):
      %1 = llvm.sitofp %arg2 : i32 to f32
      %2 = llvm.fadd %1, %0 : f32
      %3 = llvm.fptosi %2 : f32 to i32
      omp.yield(%3 : i32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "atomic_update_cmpxchg", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "llvm.load"(%arg1) <{ordering = 0 : i64}> : (!llvm.ptr) -> f32
    "omp.atomic.update"(%arg0) ({
    ^bb0(%arg2: i32):
      %1 = "llvm.sitofp"(%arg2) : (i32) -> f32
      %2 = "llvm.fadd"(%1, %0) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
      %3 = "llvm.fptosi"(%2) : (f32) -> i32
      "omp.yield"(%3) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
