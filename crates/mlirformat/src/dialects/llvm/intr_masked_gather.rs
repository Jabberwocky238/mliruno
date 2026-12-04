#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.masked.gather",
    format = "$ptrs `,` $mask (`,` $pass_thru^)? attr-dict `:` functional-type($ptrs $mask $pass_thru, $res)",
    results(res),
    ods("alignment" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(results = [K::Vector]),
    types(
        "ptrs" = Tp::Elem(&Tp::Dialect("llvm.ptr")),
        "mask" = Tp::Elem(&Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ))
    )
)]
pub struct masked_gather<'a> {
    #[slot(ptrs_ty)]
    pub ptrs: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(pass_thru_ty)]
    pub pass_thru: Vec<ValueId>,
    #[attr(int = "i32")]
    pub alignment: Attribute<'a>,
    pub ptrs_ty: Type<'a>,
    pub mask_ty: Type<'a>,
    pub pass_thru_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_masked_gather_upstream {
            input: r#"llvm.func @opaque_ptr_gather(%M: vector<7x!llvm.ptr>, %mask: vector<7xi1>) -> vector<7xf32> {
  %a = llvm.intr.masked.gather %M, %mask { alignment = 1: i32} :
      (vector<7x!llvm.ptr>, vector<7xi1>) -> vector<7xf32>
  llvm.return %a : vector<7xf32>
}
"#,
            custom: r#"module {
  llvm.func @opaque_ptr_gather(%arg0: vector<7x!llvm.ptr>, %arg1: vector<7xi1>) -> vector<7xf32> {
    %0 = llvm.intr.masked.gather %arg0, %arg1 {alignment = 1 : i32} : (vector<7x!llvm.ptr>, vector<7xi1>) -> vector<7xf32>
    llvm.return %0 : vector<7xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<7xf32> (vector<7x!llvm.ptr>, vector<7xi1>)>, linkage = #llvm.linkage<external>, sym_name = "opaque_ptr_gather", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<7x!llvm.ptr>, %arg1: vector<7xi1>):
    %0 = "llvm.intr.masked.gather"(%arg0, %arg1) <{alignment = 1 : i32}> : (vector<7x!llvm.ptr>, vector<7xi1>) -> vector<7xf32>
    "llvm.return"(%0) : (vector<7xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept intr_masked_gather_cover_0 {
            input: r#"llvm.func @masked_gather_scatter_intrinsics(%M: vector<7 x !llvm.ptr>, %mask: vector<7xi1>) {
  %a = llvm.intr.masked.gather %M, %mask { alignment = 1: i32} :
      (vector<7 x !llvm.ptr>, vector<7xi1>) -> vector<7xf32>
  %b = llvm.intr.masked.gather %M, %mask, %a { alignment = 1: i32} :
      (vector<7 x !llvm.ptr>, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
  llvm.intr.masked.scatter %b, %M, %mask { alignment = 1: i32} :
      vector<7xf32>, vector<7xi1> into vector<7 x !llvm.ptr>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @masked_gather_scatter_intrinsics(%arg0: vector<7x!llvm.ptr>, %arg1: vector<7xi1>) {
    %0 = llvm.intr.masked.gather %arg0, %arg1 {alignment = 1 : i32} : (vector<7x!llvm.ptr>, vector<7xi1>) -> vector<7xf32>
    %1 = llvm.intr.masked.gather %arg0, %arg1, %0 {alignment = 1 : i32} : (vector<7x!llvm.ptr>, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
    llvm.intr.masked.scatter %1, %arg0, %arg1 {alignment = 1 : i32} : vector<7xf32>, vector<7xi1> into vector<7x!llvm.ptr>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<7x!llvm.ptr>, vector<7xi1>)>, linkage = #llvm.linkage<external>, sym_name = "masked_gather_scatter_intrinsics", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<7x!llvm.ptr>, %arg1: vector<7xi1>):
    %0 = "llvm.intr.masked.gather"(%arg0, %arg1) <{alignment = 1 : i32}> : (vector<7x!llvm.ptr>, vector<7xi1>) -> vector<7xf32>
    %1 = "llvm.intr.masked.gather"(%arg0, %arg1, %0) <{alignment = 1 : i32}> : (vector<7x!llvm.ptr>, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
    "llvm.intr.masked.scatter"(%1, %arg0, %arg1) <{alignment = 1 : i32}> : (vector<7xf32>, vector<7x!llvm.ptr>, vector<7xi1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
