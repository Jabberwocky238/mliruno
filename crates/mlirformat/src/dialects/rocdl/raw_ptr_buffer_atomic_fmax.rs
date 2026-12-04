#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.raw.ptr.buffer.atomic.fmax",
    format = "$vdata `,` $rsrc `,` $offset `,` $soffset `,` custom<CachePolicy>($aux) attr-dict `:` type($vdata)",
    results(res),
    effects(
        read(operand = 1),
        write(operand = 1)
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
    matches("all of {res, vdata} have same type" = Same(
        What::Type,
        &[
            "res",
            "vdata"
        ]
    ))
)]
pub struct RawPtrBufferAtomicFmaxOp<'a> {
    #[slot(res)]
    pub vdata: ValueId,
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
        accept raw_ptr_buffer_atomic_fmax_upstream {
            input: r#"llvm.func @rocdl.raw.ptr.buffer.atomic.f32(%rsrc : !llvm.ptr<8>,
                        %offset : i32, %soffset : i32,
                        %vdata1 : f32) -> f32 {
  %aux = llvm.mlir.constant(0 : i32) : i32

  %fadd = rocdl.raw.ptr.buffer.atomic.fadd %vdata1, %rsrc, %offset, %soffset, 0 : f32
  %fmax = rocdl.raw.ptr.buffer.atomic.fmax %vdata1, %rsrc, %offset, %soffset, 0 : f32

  llvm.return %fmax : f32
}
"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer.atomic.f32(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: f32) -> f32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.ptr.buffer.atomic.fadd %arg3, %arg0, %arg1, %arg2, 0 : f32
    %2 = rocdl.raw.ptr.buffer.atomic.fmax %arg3, %arg0, %arg1, %arg2, 0 : f32
    llvm.return %2 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (ptr<8>, i32, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: f32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.fadd"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    %2 = "rocdl.raw.ptr.buffer.atomic.fmax"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_atomic_fmax_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (ptr<8>, i32, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: f32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.fadd"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    %2 = "rocdl.raw.ptr.buffer.atomic.fmax"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32, alias_scopes = []}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer.atomic.f32(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: f32) -> f32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.ptr.buffer.atomic.fadd %arg3, %arg0, %arg1, %arg2, 0 : f32
    %2 = rocdl.raw.ptr.buffer.atomic.fmax %arg3, %arg0, %arg1, %arg2, 0 {alias_scopes = []} : f32
    llvm.return %2 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (ptr<8>, i32, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: f32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.fadd"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    %2 = "rocdl.raw.ptr.buffer.atomic.fmax"(%arg3, %arg0, %arg1, %arg2) <{alias_scopes = [], aux = 0 : i32}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_atomic_fmax_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (ptr<8>, i32, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: f32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.fadd"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    %2 = "rocdl.raw.ptr.buffer.atomic.fmax"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32, noalias_scopes = []}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer.atomic.f32(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: f32) -> f32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.ptr.buffer.atomic.fadd %arg3, %arg0, %arg1, %arg2, 0 : f32
    %2 = rocdl.raw.ptr.buffer.atomic.fmax %arg3, %arg0, %arg1, %arg2, 0 {noalias_scopes = []} : f32
    llvm.return %2 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (ptr<8>, i32, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: f32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.fadd"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    %2 = "rocdl.raw.ptr.buffer.atomic.fmax"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32, noalias_scopes = []}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_atomic_fmax_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (ptr<8>, i32, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: f32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.fadd"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    %2 = "rocdl.raw.ptr.buffer.atomic.fmax"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32, tbaa = []}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer.atomic.f32(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: f32) -> f32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.ptr.buffer.atomic.fadd %arg3, %arg0, %arg1, %arg2, 0 : f32
    %2 = rocdl.raw.ptr.buffer.atomic.fmax %arg3, %arg0, %arg1, %arg2, 0 {tbaa = []} : f32
    llvm.return %2 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<f32 (ptr<8>, i32, i32, f32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer.atomic.f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: f32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.atomic.fadd"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    %2 = "rocdl.raw.ptr.buffer.atomic.fmax"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32, tbaa = []}> : (f32, !llvm.ptr<8>, i32, i32) -> f32
    "llvm.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
