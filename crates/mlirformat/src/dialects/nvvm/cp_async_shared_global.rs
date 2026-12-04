#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "nvvm.cp.async.shared.global",
    format = "$dst `,` $src `,` $size `,` `cache` `=` $modifier (`,` $cpSize^)? attr-dict `:` type($dst, $src, $cpSize)",
    ods(
        "size" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "modifier" = C::DialectCases(
            "nvvm.load_cache_modifier",
            Pick::OneOf(&[
                "ca",
                "cg",
                "cs",
                "lu",
                "cv"
            ])
        )
    ),
    types(
        "dst" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ]),
        "src" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(1)
        ]),
        "cpSize" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct CpAsyncOp<'a> {
    #[slot(dst_ty)]
    pub dst: ValueId,
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(cp_size_ty, name = "cpSize")]
    pub cp_size: Vec<ValueId>,
    #[attr(int = "i32")]
    pub size: Attribute<'a>,
    #[attr(dialect = "nvvm<load_cache_modifier")]
    pub modifier: Attribute<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub dst_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<1>", strip = "llvm.ptr")]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub cp_size_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cp_async_shared_global_upstream {
            input: r#"func.func @async_cp(%dst: !llvm.ptr<3>, %src: !llvm.ptr<1>) {
  nvvm.cp.async.shared.global %dst, %src, 16, cache = ca : !llvm.ptr<3>, !llvm.ptr<1>
  nvvm.cp.async.shared.global %dst, %src, 16, cache = cg : !llvm.ptr<3>, !llvm.ptr<1>
  return
}
"#,
            custom: r#"module {
  func.func @async_cp(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<1>) {
    nvvm.cp.async.shared.global %arg0, %arg1, 16, cache = ca : !llvm.ptr<3>, !llvm.ptr<1>
    nvvm.cp.async.shared.global %arg0, %arg1, 16, cache = cg : !llvm.ptr<3>, !llvm.ptr<1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, !llvm.ptr<1>) -> (), sym_name = "async_cp"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<1>):
    "nvvm.cp.async.shared.global"(%arg0, %arg1) <{modifier = #nvvm<load_cache_modifier ca>, size = 16 : i32}> : (!llvm.ptr<3>, !llvm.ptr<1>) -> ()
    "nvvm.cp.async.shared.global"(%arg0, %arg1) <{modifier = #nvvm<load_cache_modifier cg>, size = 16 : i32}> : (!llvm.ptr<3>, !llvm.ptr<1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cp_async_shared_global_cover_0 {
            input: r#"func.func @async_cp_zfill(%dst: !llvm.ptr<3>, %src: !llvm.ptr<1>, %cpSize: i32) {
  nvvm.cp.async.shared.global %dst, %src, 16, cache = cg, %cpSize : !llvm.ptr<3>, !llvm.ptr<1>, i32
  nvvm.cp.async.shared.global %dst, %src, 4, cache = ca, %cpSize : !llvm.ptr<3>, !llvm.ptr<1>, i32
  return
}
"#,
            custom: r#"module {
  func.func @async_cp_zfill(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<1>, %arg2: i32) {
    nvvm.cp.async.shared.global %arg0, %arg1, 16, cache = cg, %arg2 : !llvm.ptr<3>, !llvm.ptr<1>, i32
    nvvm.cp.async.shared.global %arg0, %arg1, 4, cache = ca, %arg2 : !llvm.ptr<3>, !llvm.ptr<1>, i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, !llvm.ptr<1>, i32) -> (), sym_name = "async_cp_zfill"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<1>, %arg2: i32):
    "nvvm.cp.async.shared.global"(%arg0, %arg1, %arg2) <{modifier = #nvvm<load_cache_modifier cg>, size = 16 : i32}> : (!llvm.ptr<3>, !llvm.ptr<1>, i32) -> ()
    "nvvm.cp.async.shared.global"(%arg0, %arg1, %arg2) <{modifier = #nvvm<load_cache_modifier ca>, size = 4 : i32}> : (!llvm.ptr<3>, !llvm.ptr<1>, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
