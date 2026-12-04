#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.raw.buffer.load",
    format = "$rsrc `,` $offset `,` $soffset `,` custom<CachePolicy>($aux) attr-dict `:` type($res)",
    results(res),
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
    )
)]
pub struct RawBufferLoadOp<'a> {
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
        accept raw_buffer_load_upstream {
            input: r#"llvm.func @rocdl.cachepolicy.enums(%rsrc : vector<4xi32>, %offset : i32,
                                   %soffset : i32, %vdata : i32,
                                   %ptr : !llvm.ptr<1>) {
  %r = rocdl.raw.buffer.load %rsrc, %offset, %soffset, pre_gfx12<glc|slc> : i32
  %r942 = rocdl.raw.buffer.load %rsrc, %offset, %soffset, gfx942<sc0|nt> : i32
  rocdl.global.prefetch %ptr, gfx12<nt_rt|scope_se> : !llvm.ptr<1>
  rocdl.global.prefetch %ptr, gfx12<scope_sys|scal> : !llvm.ptr<1>
  rocdl.raw.buffer.atomic.smax %vdata, %rsrc, %offset, %soffset, gfx12_atomic<nv> : i32
  rocdl.raw.buffer.atomic.smax %vdata, %rsrc, %offset, %soffset, 2 : i32
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @rocdl.cachepolicy.enums(%arg0: vector<4xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: !llvm.ptr<1>) {
    %0 = rocdl.raw.buffer.load %arg0, %arg1, %arg2, pre_gfx12<glc|slc> : i32
    %1 = rocdl.raw.buffer.load %arg0, %arg1, %arg2, gfx942<sc0|nt> : i32
    rocdl.global.prefetch %arg4, gfx12<nt_rt|scope_se> : !llvm.ptr<1>
    rocdl.global.prefetch %arg4, gfx12<scope_sys|scal> : !llvm.ptr<1>
    %2 = rocdl.raw.buffer.atomic.smax %arg3, %arg0, %arg1, %arg2, gfx12_atomic<nv> : i32
    %3 = rocdl.raw.buffer.atomic.smax %arg3, %arg0, %arg1, %arg2, 2 : i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<4xi32>, i32, i32, i32, ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.cachepolicy.enums", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: !llvm.ptr<1>):
    %0 = "rocdl.raw.buffer.load"(%arg0, %arg1, %arg2) <{aux = #rocdl<pre_gfx12_cache_policy glc|slc>}> : (vector<4xi32>, i32, i32) -> i32
    %1 = "rocdl.raw.buffer.load"(%arg0, %arg1, %arg2) <{aux = #rocdl<gfx942_cache_policy sc0|nt>}> : (vector<4xi32>, i32, i32) -> i32
    "rocdl.global.prefetch"(%arg4) <{cachePolicy = #rocdl<gfx12_cache_policy nt_rt|scope_se>}> : (!llvm.ptr<1>) -> ()
    "rocdl.global.prefetch"(%arg4) <{cachePolicy = #rocdl<gfx12_cache_policy scope_sys|scal>}> : (!llvm.ptr<1>) -> ()
    %2 = "rocdl.raw.buffer.atomic.smax"(%arg3, %arg0, %arg1, %arg2) <{aux = #rocdl<gfx12_atomic_cache_policy nv>}> : (i32, vector<4xi32>, i32, i32) -> i32
    %3 = "rocdl.raw.buffer.atomic.smax"(%arg3, %arg0, %arg1, %arg2) <{aux = 2 : i32}> : (i32, vector<4xi32>, i32, i32) -> i32
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
