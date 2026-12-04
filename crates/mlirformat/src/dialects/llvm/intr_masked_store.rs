#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.intr.masked.store",
    format = "$value `,` $data `,` $mask attr-dict `:` type($value) `,` type($mask) `into` qualified(type($data))",
    ods(
        "alignment" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "nontemporal" = C::Unit
    ),
    kinds(operands = [
        K::Vector,
        K::Any,
        K::Vector
    ]),
    types(
        "data" = Tp::Dialect("llvm.ptr"),
        "mask" = Tp::Elem(&Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ))
    )
)]
pub struct MaskedStoreOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(data_ty)]
    pub data: ValueId,
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attribute<'a>,
    pub nontemporal: bool,
    pub value_ty: Type<'a>,
    pub data_ty: Type<'a>,
    pub mask_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept intr_masked_store_upstream {
            input: r#"llvm.func @masked_load_store_intrinsics(%A: !llvm.ptr, %mask: vector<7xi1>) {
  %a = llvm.intr.masked.load %A, %mask { alignment = 1: i32} :
    (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
  %b = llvm.intr.masked.load %A, %mask { alignment = 1: i32, nontemporal} :
    (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
  %c = llvm.intr.masked.load %A, %mask, %a { alignment = 1: i32} :
    (!llvm.ptr, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
  llvm.intr.masked.store %b, %A, %mask { alignment = 1: i32} :
    vector<7xf32>, vector<7xi1> into !llvm.ptr
  llvm.intr.masked.store %b, %A, %mask { alignment = 1: i32, nontemporal} :
    vector<7xf32>, vector<7xi1> into !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @masked_load_store_intrinsics(%arg0: !llvm.ptr, %arg1: vector<7xi1>) {
    %0 = llvm.intr.masked.load %arg0, %arg1 {alignment = 1 : i32} : (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
    %1 = llvm.intr.masked.load %arg0, %arg1 {alignment = 1 : i32, nontemporal} : (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
    %2 = llvm.intr.masked.load %arg0, %arg1, %0 {alignment = 1 : i32} : (!llvm.ptr, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
    llvm.intr.masked.store %1, %arg0, %arg1 {alignment = 1 : i32} : vector<7xf32>, vector<7xi1> into !llvm.ptr
    llvm.intr.masked.store %1, %arg0, %arg1 {alignment = 1 : i32, nontemporal} : vector<7xf32>, vector<7xi1> into !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, vector<7xi1>)>, linkage = #llvm.linkage<external>, sym_name = "masked_load_store_intrinsics", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: vector<7xi1>):
    %0 = "llvm.intr.masked.load"(%arg0, %arg1) <{alignment = 1 : i32}> : (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
    %1 = "llvm.intr.masked.load"(%arg0, %arg1) <{alignment = 1 : i32, nontemporal}> : (!llvm.ptr, vector<7xi1>) -> vector<7xf32>
    %2 = "llvm.intr.masked.load"(%arg0, %arg1, %0) <{alignment = 1 : i32}> : (!llvm.ptr, vector<7xi1>, vector<7xf32>) -> vector<7xf32>
    "llvm.intr.masked.store"(%1, %arg0, %arg1) <{alignment = 1 : i32}> : (vector<7xf32>, !llvm.ptr, vector<7xi1>) -> ()
    "llvm.intr.masked.store"(%1, %arg0, %arg1) <{alignment = 1 : i32, nontemporal}> : (vector<7xf32>, !llvm.ptr, vector<7xi1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
