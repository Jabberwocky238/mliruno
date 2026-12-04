#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Waits on a given DS barrier and decrements its pending count by a given value. Note, the barrier state
/// is given as a 64-bit structure containing pending count, phase and init count. The op returns the old
/// barrier state. The op is executed as an ordinary LDS operations and it is ordered with other LDS operations.
/// Thus, check DSCNT to determine when this instruction has executed.
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Atomic barrier arrive with return of old barrier state.
/// %res = rocdl.ds.atomic.barrier.arrive.rtn.b64 %ptr, %val : !llvm.ptr<3>, i64 -> i64
/// ```
#[mlir::op(
    "rocdl.ds.atomic.barrier.arrive.rtn.b64",
    format = "$barrierPtr `,` $val attr-dict `:` qualified(type($barrierPtr)) `,` type($val) `->` type($res)",
    results(res),
    effects(
        read(operand = 0),
        write(operand = 0)
    ),
    kinds(
        operands = [
            K::Any,
            K::Integer
        ],
        results = [K::Integer]
    ),
    types(
        "barrierPtr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ]),
        "val" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct DsAtomicBarrierArriveRtnOp<'a> {
    #[slot(barrier_ptr_ty, name = "barrierPtr")]
    pub barrier_ptr: ValueId,
    #[slot(val_ty)]
    pub val: ValueId,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub barrier_ptr_ty: Type<'a>,
    #[dtype(is = i64)]
    pub val_ty: Type<'a>,
    #[dtype(is = i64)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ds_atomic_barrier_arrive_rtn_b64_doc {
            input: r#"func.func @f(%ptr: !llvm.ptr<3>, %val: i64) {
  // Atomic barrier arrive with return of old barrier state.
  %res = rocdl.ds.atomic.barrier.arrive.rtn.b64 %ptr, %val : !llvm.ptr<3>, i64 -> i64
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>, %arg1: i64) {
    %0 = rocdl.ds.atomic.barrier.arrive.rtn.b64 %arg0, %arg1 : !llvm.ptr<3>, i64 -> i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, i64) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i64):
    %0 = "rocdl.ds.atomic.barrier.arrive.rtn.b64"(%arg0, %arg1) : (!llvm.ptr<3>, i64) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ds_atomic_barrier_arrive_rtn_b64_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, i64) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i64):
    %0 = "rocdl.ds.atomic.barrier.arrive.rtn.b64"(%arg0, %arg1) <{alias_scopes = []}> : (!llvm.ptr<3>, i64) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>, %arg1: i64) {
    %0 = rocdl.ds.atomic.barrier.arrive.rtn.b64 %arg0, %arg1 {alias_scopes = []} : !llvm.ptr<3>, i64 -> i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, i64) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i64):
    %0 = "rocdl.ds.atomic.barrier.arrive.rtn.b64"(%arg0, %arg1) <{alias_scopes = []}> : (!llvm.ptr<3>, i64) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ds_atomic_barrier_arrive_rtn_b64_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, i64) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i64):
    %0 = "rocdl.ds.atomic.barrier.arrive.rtn.b64"(%arg0, %arg1) <{noalias_scopes = []}> : (!llvm.ptr<3>, i64) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>, %arg1: i64) {
    %0 = rocdl.ds.atomic.barrier.arrive.rtn.b64 %arg0, %arg1 {noalias_scopes = []} : !llvm.ptr<3>, i64 -> i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, i64) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i64):
    %0 = "rocdl.ds.atomic.barrier.arrive.rtn.b64"(%arg0, %arg1) <{noalias_scopes = []}> : (!llvm.ptr<3>, i64) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ds_atomic_barrier_arrive_rtn_b64_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, i64) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i64):
    %0 = "rocdl.ds.atomic.barrier.arrive.rtn.b64"(%arg0, %arg1) <{tbaa = []}> : (!llvm.ptr<3>, i64) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>, %arg1: i64) {
    %0 = rocdl.ds.atomic.barrier.arrive.rtn.b64 %arg0, %arg1 {tbaa = []} : !llvm.ptr<3>, i64 -> i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, i64) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i64):
    %0 = "rocdl.ds.atomic.barrier.arrive.rtn.b64"(%arg0, %arg1) <{tbaa = []}> : (!llvm.ptr<3>, i64) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
