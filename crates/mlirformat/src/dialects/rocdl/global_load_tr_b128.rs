#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.global.load.tr.b128`: Loads and transposes a matrix from global memory to registers (available in gfx1250+).
///
/// Load a matrix of 16-bit data from the global memory,
/// transpose data between row-major and column-major order,
/// and store the result into a 128-bit vector register.
///
/// Available in gfx1250+.
///
/// Example (concrete mnemonics depend on address space and element size):
/// ```mlir
/// // 64-bit transpose load from global memory.
/// %0 = rocdl.global.load.tr4.b64 %ptr : !llvm.ptr<1> -> vector<2xi32>
///
/// // 128-bit transpose load from global memory with f16 result.
/// %1 = rocdl.global.load.tr.b128 %ptr : !llvm.ptr<1> -> vector<8xf16>
///
/// // 64-bit transpose load from LDS.
/// %2 = rocdl.ds.load.tr4.b64 %ptr : !llvm.ptr<3> -> vector<2xi32>
///
/// // 128-bit transpose load from LDS with bf16 result.
/// %3 = rocdl.ds.load.tr16.b128 %ptr : !llvm.ptr<3> -> vector<8xbf16>
/// ```
#[mlir::op(
    "rocdl.global.load.tr.b128",
    format = "$ptr attr-dict `:` qualified(type($ptr)) `->` type($res)",
    results(res),
    effects(read(operand = 0)),
    types("ptr" = Tp::And(&[
        Tp::Dialect("llvm.ptr"),
        Tp::AddressSpace(1)
    ]))
)]
pub struct GlobalLoadTr8_B128<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<1>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_load_tr_b128_written {
            input: r#"func.func @f(%a0: !llvm.ptr<1>) {
  %r = "rocdl.global.load.tr.b128"(%a0) : (!llvm.ptr<1>) -> !llvm.ptr<1>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<1>) {
    %0 = rocdl.global.load.tr.b128 %arg0 : !llvm.ptr<1> -> !llvm.ptr<1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    %0 = "rocdl.global.load.tr.b128"(%arg0) : (!llvm.ptr<1>) -> !llvm.ptr<1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_load_tr_b128_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    %0 = "rocdl.global.load.tr.b128"(%arg0) <{alias_scopes = []}> : (!llvm.ptr<1>) -> !llvm.ptr<1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<1>) {
    %0 = rocdl.global.load.tr.b128 %arg0 {alias_scopes = []} : !llvm.ptr<1> -> !llvm.ptr<1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    %0 = "rocdl.global.load.tr.b128"(%arg0) <{alias_scopes = []}> : (!llvm.ptr<1>) -> !llvm.ptr<1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_load_tr_b128_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    %0 = "rocdl.global.load.tr.b128"(%arg0) <{noalias_scopes = []}> : (!llvm.ptr<1>) -> !llvm.ptr<1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<1>) {
    %0 = rocdl.global.load.tr.b128 %arg0 {noalias_scopes = []} : !llvm.ptr<1> -> !llvm.ptr<1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    %0 = "rocdl.global.load.tr.b128"(%arg0) <{noalias_scopes = []}> : (!llvm.ptr<1>) -> !llvm.ptr<1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_load_tr_b128_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    %0 = "rocdl.global.load.tr.b128"(%arg0) <{tbaa = []}> : (!llvm.ptr<1>) -> !llvm.ptr<1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<1>) {
    %0 = rocdl.global.load.tr.b128 %arg0 {tbaa = []} : !llvm.ptr<1> -> !llvm.ptr<1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    %0 = "rocdl.global.load.tr.b128"(%arg0) <{tbaa = []}> : (!llvm.ptr<1>) -> !llvm.ptr<1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
