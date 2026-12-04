#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.raw.ptr.buffer.atomic.cmpswap",
    format = "$src `,` $cmp `,` $rsrc `,` $offset `,` $soffset `,` custom<CachePolicy>($aux) attr-dict `:` type($res)",
    results(res),
    effects(
        read(operand = 2),
        write(operand = 2)
    ),
    ods("aux" = C::AnyOf(&[
        C::Dialect("rocdl.pre_gfx12_cache_policy"),
        C::Dialect("rocdl.gfx942_cache_policy"),
        C::Dialect("rocdl.gfx12_atomic_cache_policy"),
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
        K::Any,
        K::Integer,
        K::Integer
    ]),
    types(
        "rsrc" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(8)
        ]),
        "offset" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "soffset" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    ),
    matches("all of {res, src, cmp} have same type" = Same(
        What::Type,
        &[
            "res",
            "src",
            "cmp"
        ]
    ))
)]
pub struct RawPtrBufferAtomicCmpSwap<'a> {
    #[slot(res)]
    pub src: ValueId,
    #[slot(res)]
    pub cmp: ValueId,
    #[slot(rsrc_ty)]
    pub rsrc: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[slot(soffset_ty)]
    pub soffset: ValueId,
    #[attr(int = "i32", default = "0")]
    pub aux: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<8>", strip = "llvm.ptr")]
    pub rsrc_ty: Type<'a>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub soffset_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept raw_ptr_buffer_atomic_cmpswap_upstream {
            input: r#"llvm.func @rocdl.raw.ptr.buffer.atomic.cmpswap(%rsrc : !llvm.ptr<8>,
                        %offset : i32, %soffset : i32,
                        %src : i32, %cmp : i32) -> i32 {
  %aux = llvm.mlir.constant(0 : i32) : i32

  %val = rocdl.raw.ptr.buffer.atomic.cmpswap %src, %cmp, %rsrc, %offset, %soffset, 0 : i32
  llvm.return %val : i32
}
"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer.atomic.cmpswap(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) -> i32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.ptr.buffer.atomic.cmpswap %arg3, %arg4, %arg0, %arg1, %arg2, 0 : i32
    llvm.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr<8>, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.cmpswap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.cmpswap"(%arg3, %arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (i32, i32, !llvm.ptr<8>, i32, i32) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_atomic_cmpswap_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr<8>, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.cmpswap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.cmpswap"(%arg3, %arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32, alias_scopes = []}> : (i32, i32, !llvm.ptr<8>, i32, i32) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer.atomic.cmpswap(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) -> i32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.ptr.buffer.atomic.cmpswap %arg3, %arg4, %arg0, %arg1, %arg2, 0 {alias_scopes = []} : i32
    llvm.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr<8>, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.cmpswap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.cmpswap"(%arg3, %arg4, %arg0, %arg1, %arg2) <{alias_scopes = [], aux = 0 : i32}> : (i32, i32, !llvm.ptr<8>, i32, i32) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_atomic_cmpswap_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr<8>, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.cmpswap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.cmpswap"(%arg3, %arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32, noalias_scopes = []}> : (i32, i32, !llvm.ptr<8>, i32, i32) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer.atomic.cmpswap(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) -> i32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.ptr.buffer.atomic.cmpswap %arg3, %arg4, %arg0, %arg1, %arg2, 0 {noalias_scopes = []} : i32
    llvm.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr<8>, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.cmpswap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.cmpswap"(%arg3, %arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32, noalias_scopes = []}> : (i32, i32, !llvm.ptr<8>, i32, i32) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_atomic_cmpswap_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr<8>, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.cmpswap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.cmpswap"(%arg3, %arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32, tbaa = []}> : (i32, i32, !llvm.ptr<8>, i32, i32) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer.atomic.cmpswap(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32) -> i32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.ptr.buffer.atomic.cmpswap %arg3, %arg4, %arg0, %arg1, %arg2, 0 {tbaa = []} : i32
    llvm.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (ptr<8>, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.cmpswap", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.cmpswap"(%arg3, %arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32, tbaa = []}> : (i32, i32, !llvm.ptr<8>, i32, i32) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
