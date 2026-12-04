#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Waits on a given DS barrier and decrements pending count by -1.
/// Stays in order with ASYNC loads to LDS, and uses ASYNCcnt to track its completion.
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Async atomic barrier arrive (fire-and-forget).
/// rocdl.ds.atomic.async.barrier.arrive.b64 %ptr : !llvm.ptr<3>
/// ```
#[mlir::op(
    "rocdl.ds.atomic.async.barrier.arrive.b64",
    format = "$barrierPtr attr-dict `:` qualified(type($barrierPtr))",
    effects(write(operand = 0)),
    types("barrierPtr" = Tp::And(&[
        Tp::Dialect("llvm.ptr"),
        Tp::AddressSpace(3)
    ]))
)]
pub struct DsAtomicAsyncBarrierArriveOp<'a> {
    #[slot(barrier_ptr_ty, name = "barrierPtr")]
    pub barrier_ptr: ValueId,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub barrier_ptr_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ds_atomic_async_barrier_arrive_b64_written {
            input: r#"func.func @f(%a0: !llvm.ptr<3>) {
  "rocdl.ds.atomic.async.barrier.arrive.b64"(%a0) : (!llvm.ptr<3>) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>) {
    rocdl.ds.atomic.async.barrier.arrive.b64 %arg0 : !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    "rocdl.ds.atomic.async.barrier.arrive.b64"(%arg0) : (!llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ds_atomic_async_barrier_arrive_b64_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    "rocdl.ds.atomic.async.barrier.arrive.b64"(%arg0) <{alias_scopes = []}> : (!llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>) {
    rocdl.ds.atomic.async.barrier.arrive.b64 %arg0 {alias_scopes = []} : !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    "rocdl.ds.atomic.async.barrier.arrive.b64"(%arg0) <{alias_scopes = []}> : (!llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ds_atomic_async_barrier_arrive_b64_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    "rocdl.ds.atomic.async.barrier.arrive.b64"(%arg0) <{noalias_scopes = []}> : (!llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>) {
    rocdl.ds.atomic.async.barrier.arrive.b64 %arg0 {noalias_scopes = []} : !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    "rocdl.ds.atomic.async.barrier.arrive.b64"(%arg0) <{noalias_scopes = []}> : (!llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ds_atomic_async_barrier_arrive_b64_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    "rocdl.ds.atomic.async.barrier.arrive.b64"(%arg0) <{tbaa = []}> : (!llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>) {
    rocdl.ds.atomic.async.barrier.arrive.b64 %arg0 {tbaa = []} : !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    "rocdl.ds.atomic.async.barrier.arrive.b64"(%arg0) <{tbaa = []}> : (!llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
