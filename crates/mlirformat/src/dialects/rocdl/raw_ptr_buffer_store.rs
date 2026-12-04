#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.raw.ptr.buffer.store",
    format = "$vdata `,` $rsrc `,` $offset `,` $soffset `,` custom<CachePolicy>($aux) attr-dict `:` type($vdata)",
    effects(write(operand = 1)),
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
    )
)]
pub struct RawPtrBufferStoreOp<'a> {
    #[slot(vdata_ty)]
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
    pub vdata_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<8>", strip = "llvm.ptr")]
    pub rsrc_ty: Type<'a>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub soffset_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept raw_ptr_buffer_store_upstream {
            input: r#"llvm.func @rocdl.raw.ptr.buffer(%rsrc : !llvm.ptr<8>,
                        %offset : i32, %soffset : i32,
                        %vdata1 : i32,
                        %vdata2 : vector<2xi32>,
                        %vdata4 : vector<4xi32>) {
  %aux = llvm.mlir.constant(0 : i32) : i32


  %r1 = rocdl.raw.ptr.buffer.load %rsrc, %offset, %soffset, 0 : i32
  %r2 = rocdl.raw.ptr.buffer.load %rsrc, %offset, %soffset, 0 : vector<2xi32>
  %r4 = rocdl.raw.ptr.buffer.load %rsrc, %offset, %soffset, 0 : vector<4xi32>

  rocdl.raw.ptr.buffer.store %vdata1, %rsrc, %offset, %soffset, 0 : i32
  rocdl.raw.ptr.buffer.store %vdata2, %rsrc, %offset, %soffset, 0 : vector<2xi32>
  rocdl.raw.ptr.buffer.store %vdata4, %rsrc, %offset, %soffset, 0 : vector<4xi32>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: vector<2xi32>, %arg5: vector<4xi32>) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : i32
    %2 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : vector<2xi32>
    %3 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : vector<4xi32>
    rocdl.raw.ptr.buffer.store %arg3, %arg0, %arg1, %arg2, 0 : i32
    rocdl.raw.ptr.buffer.store %arg4, %arg0, %arg1, %arg2, 0 : vector<2xi32>
    rocdl.raw.ptr.buffer.store %arg5, %arg0, %arg1, %arg2, 0 : vector<4xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, i32, i32, i32, vector<2xi32>, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: vector<2xi32>, %arg5: vector<4xi32>):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> i32
    %2 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<2xi32>
    %3 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<4xi32>
    "rocdl.raw.ptr.buffer.store"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (i32, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<2xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg5, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<4xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_store_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, i32, i32, i32, vector<2xi32>, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: vector<2xi32>, %arg5: vector<4xi32>):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> i32
    %2 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<2xi32>
    %3 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<4xi32>
    "rocdl.raw.ptr.buffer.store"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32, alias_scopes = []}> : (i32, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<2xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg5, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<4xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: vector<2xi32>, %arg5: vector<4xi32>) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : i32
    %2 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : vector<2xi32>
    %3 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : vector<4xi32>
    rocdl.raw.ptr.buffer.store %arg3, %arg0, %arg1, %arg2, 0 {alias_scopes = []} : i32
    rocdl.raw.ptr.buffer.store %arg4, %arg0, %arg1, %arg2, 0 : vector<2xi32>
    rocdl.raw.ptr.buffer.store %arg5, %arg0, %arg1, %arg2, 0 : vector<4xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, i32, i32, i32, vector<2xi32>, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: vector<2xi32>, %arg5: vector<4xi32>):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> i32
    %2 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<2xi32>
    %3 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<4xi32>
    "rocdl.raw.ptr.buffer.store"(%arg3, %arg0, %arg1, %arg2) <{alias_scopes = [], aux = 0 : i32}> : (i32, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<2xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg5, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<4xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_store_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, i32, i32, i32, vector<2xi32>, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: vector<2xi32>, %arg5: vector<4xi32>):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> i32
    %2 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<2xi32>
    %3 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<4xi32>
    "rocdl.raw.ptr.buffer.store"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32, noalias_scopes = []}> : (i32, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<2xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg5, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<4xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: vector<2xi32>, %arg5: vector<4xi32>) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : i32
    %2 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : vector<2xi32>
    %3 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : vector<4xi32>
    rocdl.raw.ptr.buffer.store %arg3, %arg0, %arg1, %arg2, 0 {noalias_scopes = []} : i32
    rocdl.raw.ptr.buffer.store %arg4, %arg0, %arg1, %arg2, 0 : vector<2xi32>
    rocdl.raw.ptr.buffer.store %arg5, %arg0, %arg1, %arg2, 0 : vector<4xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, i32, i32, i32, vector<2xi32>, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: vector<2xi32>, %arg5: vector<4xi32>):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> i32
    %2 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<2xi32>
    %3 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<4xi32>
    "rocdl.raw.ptr.buffer.store"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32, noalias_scopes = []}> : (i32, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<2xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg5, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<4xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept raw_ptr_buffer_store_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, i32, i32, i32, vector<2xi32>, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: vector<2xi32>, %arg5: vector<4xi32>):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> i32
    %2 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<2xi32>
    %3 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<4xi32>
    "rocdl.raw.ptr.buffer.store"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32, tbaa = []}> : (i32, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<2xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg5, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<4xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @rocdl.raw.ptr.buffer(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: vector<2xi32>, %arg5: vector<4xi32>) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : i32
    %2 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : vector<2xi32>
    %3 = rocdl.raw.ptr.buffer.load %arg0, %arg1, %arg2, 0 : vector<4xi32>
    rocdl.raw.ptr.buffer.store %arg3, %arg0, %arg1, %arg2, 0 {tbaa = []} : i32
    rocdl.raw.ptr.buffer.store %arg4, %arg0, %arg1, %arg2, 0 : vector<2xi32>
    rocdl.raw.ptr.buffer.store %arg5, %arg0, %arg1, %arg2, 0 : vector<4xi32>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<8>, i32, i32, i32, vector<2xi32>, vector<4xi32>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.ptr.buffer", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<8>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: vector<2xi32>, %arg5: vector<4xi32>):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> i32
    %2 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<2xi32>
    %3 = "rocdl.raw.ptr.buffer.load"(%arg0, %arg1, %arg2) <{aux = 0 : i32}> : (!llvm.ptr<8>, i32, i32) -> vector<4xi32>
    "rocdl.raw.ptr.buffer.store"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32, tbaa = []}> : (i32, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg4, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<2xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "rocdl.raw.ptr.buffer.store"(%arg5, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (vector<4xi32>, !llvm.ptr<8>, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
