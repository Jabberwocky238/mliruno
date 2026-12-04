#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op("llvm.intr.masked.gather", format = "$ptrs `,` $mask (`,` $pass_thru^)? attr-dict `:` functional-type($ptrs $mask $pass_thru, $res)", results(res), ods("alignment" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }), kinds(results = [K::Vector]))]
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
    }
}
