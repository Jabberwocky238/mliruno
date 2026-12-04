#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.fptosi",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("res" = Tp::Or(&[
        Tp::Int(
            None,
            Some(Sign::Signless)
        ),
        Tp::Elem(&Tp::Int(
            None,
            Some(Sign::Signless)
        ))
    ]))
)]
pub struct FPToSIOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fptosi_accept_0 {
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
