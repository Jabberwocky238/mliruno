#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.make.buffer.rsrc",
    format = "$base `,` $stride `,` $numRecords `,` $flags attr-dict `:` type($base) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [
        K::Any,
        K::Integer,
        K::Integer,
        K::Integer
    ]),
    types(
        "base" = Tp::Dialect("llvm.ptr"),
        "stride" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        ),
        "numRecords" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "flags" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Dialect("llvm.ptr")
    )
)]
pub struct MakeBufferRsrcOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(stride_ty)]
    pub stride: ValueId,
    #[slot(num_records_ty, name = "numRecords")]
    pub num_records: ValueId,
    #[slot(flags_ty)]
    pub flags: ValueId,
    #[dtype(strip = "llvm.ptr")]
    pub base_ty: Type<'a>,
    #[dtype(is = i16)]
    pub stride_ty: Type<'a>,
    #[dtype(is = i64)]
    pub num_records_ty: Type<'a>,
    #[dtype(is = i32)]
    pub flags_ty: Type<'a>,
    #[dtype(strip = "llvm.ptr")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept make_buffer_rsrc_upstream {
            input: r#"llvm.func @rocdl.make.buffer.rsrc.p7.p1(%ptr : !llvm.ptr<1>,
                                  %stride : i16,
                                  %numRecords : i64,
                                  %flags : i32) -> !llvm.ptr<7> {
  %rsrc = rocdl.make.buffer.rsrc %ptr, %stride, %numRecords, %flags : <1> to <7>
  llvm.return %rsrc : !llvm.ptr<7>
}
"#,
            custom: r#"module {
  llvm.func @rocdl.make.buffer.rsrc.p7.p1(%arg0: !llvm.ptr<1>, %arg1: i16, %arg2: i64, %arg3: i32) -> !llvm.ptr<7> {
    %0 = rocdl.make.buffer.rsrc %arg0, %arg1, %arg2, %arg3 : <1> to <7>
    llvm.return %0 : !llvm.ptr<7>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr<7> (ptr<1>, i16, i64, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.make.buffer.rsrc.p7.p1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i16, %arg2: i64, %arg3: i32):
    %0 = "rocdl.make.buffer.rsrc"(%arg0, %arg1, %arg2, %arg3) : (!llvm.ptr<1>, i16, i64, i32) -> !llvm.ptr<7>
    "llvm.return"(%0) : (!llvm.ptr<7>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
