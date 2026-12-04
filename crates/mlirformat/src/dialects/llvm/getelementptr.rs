#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This operation mirrors LLVM IRs 'getelementptr' operation that is used to
/// perform pointer arithmetic.
///
/// Like in LLVM IR, it is possible to use both constants as well as SSA values
/// as indices. In the case of indexing within a structure, it is required to
/// either use constant indices directly, or supply a constant SSA value.
///
/// The no-wrap flags can be used to specify the low-level pointer arithmetic
/// overflow behavior that LLVM uses after lowering the operation to LLVM IR.
/// Valid options include 'inbounds' (pointer arithmetic must be within object
/// bounds), 'nusw' (no unsigned signed wrap), and 'nuw' (no unsigned wrap).
/// Note that 'inbounds' implies 'nusw' which is ensured by the enum
/// definition. The flags can be set individually or in combination.
///
/// Examples:
///
/// ```mlir
/// // GEP with an SSA value offset
/// %0 = llvm.getelementptr %1[%2] : (!llvm.ptr, i64) -> !llvm.ptr, f32
///
/// // GEP with a constant offset and the inbounds attribute set
/// %0 = llvm.getelementptr inbounds %1[3] : (!llvm.ptr) -> !llvm.ptr, f32
///
/// // GEP with constant offsets into a structure
/// %0 = llvm.getelementptr %1[0, 1]
///    : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(i32, f32)>
/// ```
///
/// Generic form only (directive `custom<GEPIndices>`).
#[mlir::op(
    "llvm.getelementptr",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "rawConstantIndices" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "elem_type" = C::Type(None)
    ),
    types(
        "base" = Tp::Or(&[
            Tp::Dialect("llvm.ptr"),
            Tp::Elem(&Tp::Dialect("llvm.ptr"))
        ]),
        "dynamicIndices" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ]),
        "res" = Tp::Or(&[
            Tp::Dialect("llvm.ptr"),
            Tp::Elem(&Tp::Dialect("llvm.ptr"))
        ])
    )
)]
pub struct GEPOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(dynamic_indices_ty, name = "dynamicIndices")]
    pub dynamic_indices: Vec<ValueId>,
    #[attr(name = "rawConstantIndices", dense = "i32")]
    pub raw_constant_indices: Attribute<'a>,
    pub elem_type: Attribute<'a>,
    #[attr(name = "noWrapFlags", int = "i32", default = "0", bits = "/|/none=0;inbounds_flag=1;nusw=2;nuw=4;inbounds=3")]
    pub no_wrap_flags: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    pub dynamic_indices_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept getelementptr_accept_0 {
            input: r#"llvm.func @fold_gep(%x : !llvm.ptr) -> !llvm.ptr {
  %c0 = arith.constant 0 : i32
  %c = llvm.getelementptr %x[%c0] : (!llvm.ptr, i32) -> !llvm.ptr, i8
  llvm.return %c : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.func @fold_gep(%arg0: !llvm.ptr) -> !llvm.ptr {
    %c0_i32 = arith.constant 0 : i32
    %0 = llvm.getelementptr %arg0[%c0_i32] : (!llvm.ptr, i32) -> !llvm.ptr, i8
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr)>, linkage = #llvm.linkage<external>, sym_name = "fold_gep", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "llvm.getelementptr"(%arg0, %0) <{elem_type = i8, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
    "llvm.return"(%1) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getelementptr_accept_1 {
            input: r#"llvm.func @fold_gep_canon(%x : !llvm.ptr) -> !llvm.ptr {
  %c2 = arith.constant 2 : i32
  %c = llvm.getelementptr %x[%c2] : (!llvm.ptr, i32) -> !llvm.ptr, i8
  llvm.return %c : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.func @fold_gep_canon(%arg0: !llvm.ptr) -> !llvm.ptr {
    %c2_i32 = arith.constant 2 : i32
    %0 = llvm.getelementptr %arg0[%c2_i32] : (!llvm.ptr, i32) -> !llvm.ptr, i8
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr)>, linkage = #llvm.linkage<external>, sym_name = "fold_gep_canon", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %1 = "llvm.getelementptr"(%arg0, %0) <{elem_type = i8, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
    "llvm.return"(%1) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getelementptr_accept_2 {
            input: r#"llvm.func @fold_gep_neg(%x : !llvm.ptr) -> !llvm.ptr {
  %c0 = arith.constant 0 : i32
  %0 = llvm.getelementptr inbounds %x[%c0, 1] : (!llvm.ptr, i32) -> !llvm.ptr, !llvm.struct<(i32, i32)>
  llvm.return %0 : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.func @fold_gep_neg(%arg0: !llvm.ptr) -> !llvm.ptr {
    %c0_i32 = arith.constant 0 : i32
    %0 = llvm.getelementptr inbounds %arg0[%c0_i32, 1] : (!llvm.ptr, i32) -> !llvm.ptr, !llvm.struct<(i32, i32)>
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr)>, linkage = #llvm.linkage<external>, sym_name = "fold_gep_neg", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "llvm.getelementptr"(%arg0, %0) <{elem_type = !llvm.struct<(i32, i32)>, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648, 1>}> : (!llvm.ptr, i32) -> !llvm.ptr
    "llvm.return"(%1) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getelementptr_cover_0 {
            input: r#"llvm.func @index_in_padding(%arg: i16) {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.alloca %0 x !llvm.struct<"foo", (i16, i32)> : (i32) -> !llvm.ptr
  %2 = llvm.getelementptr %1[2] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %arg, %2 : i16, !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @index_in_padding(%arg0: i16) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<"foo", (i16, i32)> : (i32) -> !llvm.ptr
    %2 = llvm.getelementptr %1[2] : (!llvm.ptr) -> !llvm.ptr, i8
    llvm.store %arg0, %2 : i16, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i16)>, linkage = #llvm.linkage<external>, sym_name = "index_in_padding", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i16):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.alloca"(%0) <{elem_type = !llvm.struct<"foo", (i16, i32)>}> : (i32) -> !llvm.ptr
    %2 = "llvm.getelementptr"(%1) <{elem_type = i8, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 2>}> : (!llvm.ptr) -> !llvm.ptr
    "llvm.store"(%arg0, %2) <{ordering = 0 : i64}> : (i16, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
