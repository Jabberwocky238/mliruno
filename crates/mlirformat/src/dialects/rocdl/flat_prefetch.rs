#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Prefetches 1 byte of data per lane using flat-memory addresses into the WGP-cache or L2-cache.
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Prefetch from flat memory into cache.
/// rocdl.flat.prefetch %ptr, 0 : !llvm.ptr
/// ```
#[mlir::op(
    "rocdl.flat.prefetch",
    format = "$ptr `,` custom<CachePolicy>($cachePolicy) attr-dict `:` qualified(type($ptr))",
    effects(
        write(operand = 0),
        read(operand = 0)
    ),
    ods("cachePolicy" = C::AnyOf(&[
        C::Dialect("rocdl.gfx12_cache_policy"),
        C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ])),
    types("ptr" = Tp::And(&[
        Tp::Dialect("llvm.ptr"),
        Tp::AddressSpace(0)
    ]))
)]
pub struct FlatPrefetchOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(name = "cachePolicy", int = "i32", default = "0")]
    pub cache_policy: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept flat_prefetch_written {
            input: r#"func.func @f(%a0: !llvm.ptr) {
  "rocdl.flat.prefetch"(%a0) : (!llvm.ptr) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr) {
    rocdl.flat.prefetch %arg0, 0 : !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    "rocdl.flat.prefetch"(%arg0) <{cachePolicy = 0 : i32}> : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept flat_prefetch_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    "rocdl.flat.prefetch"(%arg0) <{cachePolicy = 0 : i32, alias_scopes = []}> : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr) {
    rocdl.flat.prefetch %arg0, 0 {alias_scopes = []} : !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    "rocdl.flat.prefetch"(%arg0) <{alias_scopes = [], cachePolicy = 0 : i32}> : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept flat_prefetch_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    "rocdl.flat.prefetch"(%arg0) <{cachePolicy = 0 : i32, noalias_scopes = []}> : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr) {
    rocdl.flat.prefetch %arg0, 0 {noalias_scopes = []} : !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    "rocdl.flat.prefetch"(%arg0) <{cachePolicy = 0 : i32, noalias_scopes = []}> : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept flat_prefetch_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    "rocdl.flat.prefetch"(%arg0) <{cachePolicy = 0 : i32, tbaa = []}> : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr) {
    rocdl.flat.prefetch %arg0, 0 {tbaa = []} : !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    "rocdl.flat.prefetch"(%arg0) <{cachePolicy = 0 : i32, tbaa = []}> : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
