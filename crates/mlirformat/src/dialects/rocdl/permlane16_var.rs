#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Performs a `permlane16.var` operation: a per-lane variable-selector
/// intra-row permutation (within each 16-lane row). Maps to
/// `llvm.amdgcn.permlane16.var`.
///
/// Each destination lane within a 16-lane row reads its value from the
/// source lane whose index is given by the corresponding per-lane entry
/// in `$src1` (a VGPR). `$fi` and `$boundControl` are immediate i1 attrs
/// matching the underlying intrinsic's modifiers.
///
/// Example:
/// ```mlir
/// %res = rocdl.permlane16.var %old, %src, %selector, false, true : (i32, i32, i32) -> i32
/// ```
#[mlir::op(
    "rocdl.permlane16.var",
    format = "attr-dict $old `,` $src0 `,` $src1 `,` $fi `,` $boundControl `:` functional-type($old $src0 $src1, $res)",
    results(res),
    ods(
        "fi" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "boundControl" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        }
    ),
    kinds(
        operands = [
            K::Integer,
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    ),
    types(
        "old" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "src0" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "src1" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct Permlane16VarOp<'a> {
    #[slot(old_ty)]
    pub old: ValueId,
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[attr(int = "i1")]
    pub fi: Attribute<'a>,
    #[attr(name = "boundControl", int = "i1")]
    pub bound_control: Attribute<'a>,
    #[dtype(is = i32)]
    pub old_ty: Type<'a>,
    #[dtype(is = i32)]
    pub src0_ty: Type<'a>,
    #[dtype(is = i32)]
    pub src1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept permlane16_var_accept_0 {
            input: r#"llvm.func @rocdl.permlane16.var(%src : i32) -> i32 {
  %sel = llvm.mlir.constant(-1 : i32) : i32
  %ret = rocdl.permlane16.var %src, %src, %sel, false, true : (i32, i32, i32) -> i32
  llvm.return %ret : i32
}
"#,
            custom: r#"module {
  llvm.func @rocdl.permlane16.var(%arg0: i32) -> i32 {
    %0 = llvm.mlir.constant(-1 : i32) : i32
    %1 = rocdl.permlane16.var %arg0, %arg0, %0, false, true : (i32, i32, i32) -> i32
    llvm.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "rocdl.permlane16.var", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.mlir.constant"() <{value = -1 : i32}> : () -> i32
    %1 = "rocdl.permlane16.var"(%arg0, %arg0, %0) <{boundControl = true, fi = false}> : (i32, i32, i32) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
