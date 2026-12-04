#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.raw.ptr.buffer.load.async.lds`: Async variant of raw.ptr.buffer.load.lds
///
/// Load from a buffer resource `rsrc` to `ldsPtr`, which must be uniform.
///
/// See `rocdl.load.async.to.lds` for overall semantics of such loads, noting that
/// here `voffset` can be lane-varying and that `rsrc` (which holds the base addres)
/// must, as always, be uniform.
///
/// Available on gfx9 and gfx10.
///
/// Example:
/// ```mlir
/// // Async buffer load to LDS via buffer resource pointer.
/// rocdl.raw.ptr.buffer.load.async.lds %rsrc, %ldsPtr, %size, %voffset, %soffset, %offset, 0
/// ```
#[mlir::op(
    "rocdl.raw.ptr.buffer.load.async.lds",
    format = "$rsrc `,` $ldsPtr `,` $size `,` $voffset `,` $soffset `,` $offset `,` custom<CachePolicy>($aux) attr-dict",
    effects(
        read(operand = 0),
        write(operand = 1)
    ),
    ods("aux" = C::AnyOf(&[
        C::Dialect("rocdl.pre_gfx12_cache_policy"),
        C::Dialect("rocdl.gfx942_cache_policy"),
        C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ])),
    kinds(operands = [
        K::Any,
        K::Any,
        K::Integer,
        K::Integer,
        K::Integer,
        K::Integer
    ]),
    types(
        "rsrc" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(8)
        ]),
        "ldsPtr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ]),
        "size" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "voffset" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "soffset" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "offset" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct RawPtrBufferLoadAsyncLdsOp<'a> {
    #[slot(rsrc_ty)]
    pub rsrc: ValueId,
    #[slot(lds_ptr_ty, name = "ldsPtr")]
    pub lds_ptr: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    #[slot(voffset_ty)]
    pub voffset: ValueId,
    #[slot(soffset_ty)]
    pub soffset: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[attr(int = "i32", default = "0")]
    pub aux: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<8>", strip = "llvm.ptr")]
    pub rsrc_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub lds_ptr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub size_ty: Type<'a>,
    #[dtype(is = i32)]
    pub voffset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub soffset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept raw_ptr_buffer_load_async_lds_doc {
            input: r#"func.func @f(%rsrc: !llvm.ptr<8>, %ldsPtr: !llvm.ptr<3>, %size: i32, %voffset: i32, %soffset: i32, %offset: i32) {
  // Async buffer load to LDS via buffer resource pointer.
  rocdl.raw.ptr.buffer.load.async.lds %rsrc, %ldsPtr, %size, %voffset, %soffset, %offset, 0
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) {
    rocdl.raw.ptr.buffer.load.async.lds %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, 0
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    "rocdl.raw.ptr.buffer.load.async.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{aux = 0 : i32}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_load_async_lds_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    "rocdl.raw.ptr.buffer.load.async.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{aux = 0 : i32, alias_scopes = []}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) {
    rocdl.raw.ptr.buffer.load.async.lds %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, 0 {alias_scopes = []}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    "rocdl.raw.ptr.buffer.load.async.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{alias_scopes = [], aux = 0 : i32}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_load_async_lds_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    "rocdl.raw.ptr.buffer.load.async.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{aux = 0 : i32, noalias_scopes = []}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) {
    rocdl.raw.ptr.buffer.load.async.lds %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, 0 {noalias_scopes = []}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    "rocdl.raw.ptr.buffer.load.async.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{aux = 0 : i32, noalias_scopes = []}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_load_async_lds_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    "rocdl.raw.ptr.buffer.load.async.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{aux = 0 : i32, tbaa = []}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) {
    rocdl.raw.ptr.buffer.load.async.lds %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, 0 {tbaa = []}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    "rocdl.raw.ptr.buffer.load.async.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{aux = 0 : i32, tbaa = []}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
