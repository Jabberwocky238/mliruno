#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Broadcasts memory load of 128 bits of data for a cluster of workgroups.
///
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Cluster broadcast 128-bit load to LDS.
/// rocdl.cluster.load.async.to.lds.b128 %src, %dst, 0, 0, %mask : !llvm.ptr<1>, !llvm.ptr<3>
/// ```
#[mlir::op(
    "rocdl.cluster.load.async.to.lds.b128",
    format = "$globalPtr `,` $ldsPtr `,` $offset `,` custom<CachePolicy>($cpol) `,` $mask attr-dict `:` qualified(type($globalPtr)) `,` qualified(type($ldsPtr))",
    effects(
        read(operand = 0),
        write(operand = 1)
    ),
    ods(
        "offset" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "cpol" = C::AnyOf(&[
            C::Dialect("rocdl.gfx12_cache_policy"),
            C::Int {
                width: 32,
                sign: Sign::Signless,
                min: None,
                cases: None
            }
        ])
    ),
    kinds(operands = [
        K::Any,
        K::Any,
        K::Integer
    ]),
    types(
        "globalPtr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(1)
        ]),
        "ldsPtr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ]),
        "mask" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct ClusterLoadAsyncToLDSB128Op<'a> {
    #[slot(global_ptr_ty, name = "globalPtr")]
    pub global_ptr: ValueId,
    #[slot(lds_ptr_ty, name = "ldsPtr")]
    pub lds_ptr: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[attr(int = "i32")]
    pub offset: Attribute<'a>,
    #[attr(int = "i32", default = "0")]
    pub cpol: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<1>", strip = "llvm.ptr")]
    pub global_ptr_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub lds_ptr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub mask_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cluster_load_async_to_lds_b128_doc {
            input: r#"func.func @f(%src: !llvm.ptr<1>, %dst: !llvm.ptr<3>, %mask: i32) {
  // Cluster broadcast 128-bit load to LDS.
  rocdl.cluster.load.async.to.lds.b128 %src, %dst, 0, 0, %mask : !llvm.ptr<1>, !llvm.ptr<3>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32) {
    rocdl.cluster.load.async.to.lds.b128 %arg0, %arg1, 0, 0, %arg2 : !llvm.ptr<1>, !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32):
    "rocdl.cluster.load.async.to.lds.b128"(%arg0, %arg1, %arg2) <{cpol = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cluster_load_async_to_lds_b128_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32):
    "rocdl.cluster.load.async.to.lds.b128"(%arg0, %arg1, %arg2) <{cpol = 0 : i32, offset = 0 : i32, alias_scopes = []}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32) {
    rocdl.cluster.load.async.to.lds.b128 %arg0, %arg1, 0, 0, %arg2 {alias_scopes = []} : !llvm.ptr<1>, !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32):
    "rocdl.cluster.load.async.to.lds.b128"(%arg0, %arg1, %arg2) <{alias_scopes = [], cpol = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cluster_load_async_to_lds_b128_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32):
    "rocdl.cluster.load.async.to.lds.b128"(%arg0, %arg1, %arg2) <{cpol = 0 : i32, offset = 0 : i32, noalias_scopes = []}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32) {
    rocdl.cluster.load.async.to.lds.b128 %arg0, %arg1, 0, 0, %arg2 {noalias_scopes = []} : !llvm.ptr<1>, !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32):
    "rocdl.cluster.load.async.to.lds.b128"(%arg0, %arg1, %arg2) <{cpol = 0 : i32, noalias_scopes = [], offset = 0 : i32}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cluster_load_async_to_lds_b128_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32):
    "rocdl.cluster.load.async.to.lds.b128"(%arg0, %arg1, %arg2) <{cpol = 0 : i32, offset = 0 : i32, tbaa = []}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32) {
    rocdl.cluster.load.async.to.lds.b128 %arg0, %arg1, 0, 0, %arg2 {tbaa = []} : !llvm.ptr<1>, !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>, %arg2: i32):
    "rocdl.cluster.load.async.to.lds.b128"(%arg0, %arg1, %arg2) <{cpol = 0 : i32, offset = 0 : i32, tbaa = []}> : (!llvm.ptr<1>, !llvm.ptr<3>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
