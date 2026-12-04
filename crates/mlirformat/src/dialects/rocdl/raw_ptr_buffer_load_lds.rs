#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.raw.ptr.buffer.load.lds",
    format = "$rsrc `,` $ldsPtr `,` $size `,` $voffset `,` $soffset `,` $offset `,` custom<CachePolicy>($aux) attr-dict",
    effects(
        read(operand = 0),
        write(operand = 1)
    ),
    ods("aux" = C::AnyOf(&[
        C::Dialect("rocdl.pre_gfx12_cache_policy"),
        C::Dialect("rocdl.gfx942_cache_policy"),
        C::Dialect("rocdl.gfx12_cache_policy"),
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
pub struct RawPtrBufferLoadLdsOp<'a> {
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
        accept raw_ptr_buffer_load_lds_upstream {
            input: r#"llvm.func @rocdl.raw.ptr.buffer.load.lds(%rsrc : !llvm.ptr<8>, %dstLds : !llvm.ptr<3>,
                       %size: i32, %voffset : i32, %soffset : i32, %offset : i32,
                       %aux : i32) {
  rocdl.raw.ptr.buffer.load.lds %rsrc, %dstLds, %size, %voffset, %soffset, %offset, 0

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer.load.lds(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) {
    rocdl.raw.ptr.buffer.load.lds %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, 0
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, ptr<3>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.load.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32):
    "rocdl.raw.ptr.buffer.load.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{aux = 0 : i32}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_load_lds_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, ptr<3>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.load.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32):
    "rocdl.raw.ptr.buffer.load.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{aux = 0 : i32, alias_scopes = []}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer.load.lds(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) {
    rocdl.raw.ptr.buffer.load.lds %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, 0 {alias_scopes = []}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, ptr<3>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.load.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32):
    "rocdl.raw.ptr.buffer.load.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{alias_scopes = [], aux = 0 : i32}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_load_lds_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, ptr<3>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.load.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32):
    "rocdl.raw.ptr.buffer.load.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{aux = 0 : i32, noalias_scopes = []}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer.load.lds(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) {
    rocdl.raw.ptr.buffer.load.lds %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, 0 {noalias_scopes = []}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, ptr<3>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.load.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32):
    "rocdl.raw.ptr.buffer.load.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{aux = 0 : i32, noalias_scopes = []}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_load_lds_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, ptr<3>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.load.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32):
    "rocdl.raw.ptr.buffer.load.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{aux = 0 : i32, tbaa = []}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer.load.lds(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32) {
    rocdl.raw.ptr.buffer.load.lds %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, 0 {tbaa = []}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, ptr<3>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.load.lds", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: !llvm.ptr<3>, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32):
    "rocdl.raw.ptr.buffer.load.lds"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{aux = 0 : i32, tbaa = []}> : (!llvm.ptr<8>, !llvm.ptr<3>, i32, i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
