#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.raw.buffer.atomic.umin",
    format = "$vdata `,` $rsrc `,` $offset `,` $soffset `,` custom<CachePolicy>($aux) attr-dict `:` type($vdata)",
    results(res),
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
        K::Vector,
        K::Integer,
        K::Integer
    ]),
    types(
        "rsrc" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )),
            Tp::NumElements(
                Cmp::Eq,
                4
            )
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
pub struct RawBufferAtomicUMinOp<'a> {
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
    #[dtype(is = "vector<4xi32>")]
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
        accept raw_buffer_atomic_umin_upstream {
            input: r#"llvm.func @rocdl.raw.buffer.atomic.i32(%rsrc : vector<4xi32>,
                        %offset : i32, %soffset : i32,
                        %vdata1 : i32) -> i32 {
  %aux = llvm.mlir.constant(0 : i32) : i32

  %smax = rocdl.raw.buffer.atomic.smax %vdata1, %rsrc, %offset, %soffset, 0 : i32
  %umin = rocdl.raw.buffer.atomic.umin %vdata1, %rsrc, %offset, %soffset, 0 : i32

  llvm.return %umin : i32
}
"#,
            custom: r#"module {
  llvm.func @rocdl.raw.buffer.atomic.i32(%arg0: vector<4xi32>, %arg1: i32, %arg2: i32, %arg3: i32) -> i32 {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = rocdl.raw.buffer.atomic.smax %arg3, %arg0, %arg1, %arg2, 0 : i32
    %2 = rocdl.raw.buffer.atomic.umin %arg3, %arg0, %arg1, %arg2, 0 : i32
    llvm.return %2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (vector<4xi32>, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.raw.buffer.atomic.i32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: i32, %arg2: i32, %arg3: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "rocdl.raw.buffer.atomic.smax"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (i32, vector<4xi32>, i32, i32) -> i32
    %2 = "rocdl.raw.buffer.atomic.umin"(%arg3, %arg0, %arg1, %arg2) <{aux = 0 : i32}> : (i32, vector<4xi32>, i32, i32) -> i32
    "llvm.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
