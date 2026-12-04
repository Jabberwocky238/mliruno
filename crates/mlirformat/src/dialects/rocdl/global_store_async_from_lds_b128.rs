#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Asynchronously stores 128 bits of data from a Local Data Share (LDS)
/// pointer to a global memory pointer.
///
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Async 128-bit store from LDS to global.
/// rocdl.global.store.async.from.lds.b128 %dst, %src, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
/// ```
#[mlir::op(
    "rocdl.global.store.async.from.lds.b128",
    format = "$globalPtr `,` $ldsPtr `,` $offset `,` custom<CachePolicy>($aux) attr-dict `:` qualified(type($globalPtr)) `,` qualified(type($ldsPtr))",
    effects(
        write(operand = 0),
        read(operand = 1)
    ),
    ods(
        "offset" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "aux" = C::AnyOf(&[
            C::Dialect("rocdl.gfx12_cache_policy"),
            C::Int {
                width: 32,
                sign: Sign::Signless,
                min: None,
                cases: None
            }
        ])
    ),
    types(
        "globalPtr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(1)
        ]),
        "ldsPtr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ])
    )
)]
pub struct GlobalStoreAsyncFromLDSB128Op<'a> {
    #[slot(global_ptr_ty, name = "globalPtr")]
    pub global_ptr: ValueId,
    #[slot(lds_ptr_ty, name = "ldsPtr")]
    pub lds_ptr: ValueId,
    #[attr(int = "i32")]
    pub offset: Attribute<'a>,
    #[attr(int = "i32", default = "0")]
    pub aux: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<1>", strip = "llvm.ptr")]
    pub global_ptr_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub lds_ptr_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_store_async_from_lds_b128_doc {
            input: r#"func.func @f(%dst: !llvm.ptr<1>, %src: !llvm.ptr<3>) {
  // Async 128-bit store from LDS to global.
  rocdl.global.store.async.from.lds.b128 %dst, %src, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.global.store.async.from.lds.b128 %arg0, %arg1, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.global.store.async.from.lds.b128"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_store_async_from_lds_b128_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.global.store.async.from.lds.b128"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, alias_scopes = []}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.global.store.async.from.lds.b128 %arg0, %arg1, 0, 0 {alias_scopes = []} : !llvm.ptr<1>, !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.global.store.async.from.lds.b128"(%arg0, %arg1) <{alias_scopes = [], aux = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_store_async_from_lds_b128_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.global.store.async.from.lds.b128"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, noalias_scopes = []}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.global.store.async.from.lds.b128 %arg0, %arg1, 0, 0 {noalias_scopes = []} : !llvm.ptr<1>, !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.global.store.async.from.lds.b128"(%arg0, %arg1) <{aux = 0 : i32, noalias_scopes = [], offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_store_async_from_lds_b128_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.global.store.async.from.lds.b128"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, tbaa = []}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.global.store.async.from.lds.b128 %arg0, %arg1, 0, 0 {tbaa = []} : !llvm.ptr<1>, !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.global.store.async.from.lds.b128"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, tbaa = []}> : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
