#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.blockstore`: subgroup block store
///
/// Writes one or more components of `val` for each invocation
/// in the subgroup to the specified `ptr` as a block operation.
/// The data is written strided, so the first value is written to:
/// ```text
///   ptr[ SubgroupLocalInvocationId ]
/// ```
/// and the second value is written to:
/// ```text
///   ptr[ SubgroupLocalInvocationId + SubgroupMaxSize ]
/// ```
/// `val` type may be a scalar or vector type of scalar element type.
///
/// The parameters are:
///   * `ptr` - the base address to store to. Must be uniform across subgroup.
///   * `val` - the value to store
///   * `cache_control` - an enumerator that sets the cache behaviour
///
/// Example:
/// ```mlir
///   xevm.blockstore %ptr, %val
///     <{cache_control=#xevm.store_cache_control<L1uc_L2uc_L3uc>}>
///     : (!llvm.ptr<1>, vector<4xi16>)
/// ```
#[mlir::op(
    "xevm.blockstore",
    format = "$ptr `,` $val prop-dict attr-dict `:` `(` qualified(type($ptr)) `,` qualified(type($val)) `)`",
    effects(write(operand = 0)),
    ods("cache_control" = C::DialectCases(
        "xevm.store_cache_control",
        Pick::OneOf(&[
            "Use_Default",
            "L1uc_L2uc_L3uc",
            "L1uc_L2uc_L3wb",
            "L1uc_L2wb_L3uc",
            "L1uc_L2wb_L3wb",
            "L1wt_L2uc_L3uc",
            "L1wt_L2uc_L3wb",
            "L1wt_L2wb_L3uc",
            "L1wt_L2wb_L3wb",
            "L1s_L2uc_L3uc",
            "L1s_L2uc_L3wb",
            "L1s_L2wb_L3uc",
            "L1s_L2wb_L3wb",
            "L1wb_L2uc_L3uc",
            "L1wb_L2wb_L3uc",
            "L1wb_L2uc_L3wb"
        ])
    )),
    types(
        "ptr" = Tp::Dialect("llvm.ptr"),
        "val" = Tp::Or(&[
            Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(16),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(16),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    )
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ])
        ])
    )
)]
pub struct BlockStoreOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(val_ty)]
    pub val: ValueId,
    #[attr(dialect = "xevm.store_cache_control")]
    pub cache_control: Option<Attribute<'a>>,
    #[dtype(strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    pub val_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept blockstore_accept_0 {
            input: r#"func.func @blockstore(%ptr: !llvm.ptr<1>, %value: vector<4xi32>) {
  xevm.blockstore %ptr, %value : (!llvm.ptr<1>, vector<4xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @blockstore(%arg0: !llvm.ptr<1>, %arg1: vector<4xi32>) {
    xevm.blockstore %arg0, %arg1  : (!llvm.ptr<1>, vector<4xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, vector<4xi32>) -> (), sym_name = "blockstore"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: vector<4xi32>):
    "xevm.blockstore"(%arg0, %arg1) : (!llvm.ptr<1>, vector<4xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blockstore_accept_1 {
            input: r#"llvm.func @blockstore_scalar(%ptr: !llvm.ptr<3>, %data: i64) {
  xevm.blockstore %ptr, %data <{cache_control=#xevm.store_cache_control<L1wt_L2uc_L3wb>}> : (!llvm.ptr<3>, i64)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @blockstore_scalar(%arg0: !llvm.ptr<3>, %arg1: i64) {
    xevm.blockstore %arg0, %arg1 <{cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>}> : (!llvm.ptr<3>, i64)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i64)>, linkage = #llvm.linkage<external>, sym_name = "blockstore_scalar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: i64):
    "xevm.blockstore"(%arg0, %arg1) <{cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>}> : (!llvm.ptr<3>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blockstore_accept_2 {
            input: r#"llvm.func @blockstore_as1(%ptr: !llvm.ptr<1>, %data: vector<8xi32>) {
  xevm.blockstore %ptr, %data <{cache_control=#xevm.store_cache_control<L1wt_L2uc_L3wb>}> : (!llvm.ptr<1>, vector<8xi32>)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @blockstore_as1(%arg0: !llvm.ptr<1>, %arg1: vector<8xi32>) {
    xevm.blockstore %arg0, %arg1 <{cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>}> : (!llvm.ptr<1>, vector<8xi32>)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "blockstore_as1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: vector<8xi32>):
    "xevm.blockstore"(%arg0, %arg1) <{cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>}> : (!llvm.ptr<1>, vector<8xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
