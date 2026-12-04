#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.blockload`: subgroup block load
///
/// Reads one or more components of Result data for each invocation
/// in the subgroup from the specified `ptr` as a block operation.
/// The data is read strided, so the first value read is:
/// ```text
///   ptr[ SubgroupLocalInvocationId ]
/// ```
/// and the second value read is:
/// ```text
///   ptr[ SubgroupLocalInvocationId + SubgroupMaxSize ]
/// ```
/// Result type may be a scalar or vector type of scalar element type.
///
/// The parameters are:
///   * `ptr` - the base address to load from. Must be uniform across subgroup.
///   * `cache_control` - an enumerator that sets the cache behaviour
///
/// Example:
/// ```mlir
///   %loaded_a = xevm.blockload %src,
///                   <{cache_control=#xevm.load_cache_control<L1uc_L2uc_L3uc>}>
///                 : (!llvm.ptr<1>) -> vector<4xi16>
/// ```
#[mlir::op(
    "xevm.blockload",
    format = "$ptr prop-dict attr-dict `:` functional-type($ptr, $res)",
    results(res),
    effects(read(operand = 0)),
    ods("cache_control" = C::DialectCases(
        "xevm.load_cache_control",
        Pick::OneOf(&[
            "Use_Default",
            "L1uc_L2uc_L3uc",
            "L1uc_L2uc_L3c",
            "L1uc_L2c_L3uc",
            "L1uc_L2c_L3c",
            "L1c_L2uc_L3uc",
            "L1c_L2uc_L3c",
            "L1c_L2c_L3uc",
            "L1c_L2c_L3c",
            "L1s_L2uc_L3uc",
            "L1s_L2uc_L3c",
            "L1s_L2c_L3uc",
            "L1s_L2c_L3c",
            "ir"
        ])
    )),
    types(
        "ptr" = Tp::Dialect("llvm.ptr"),
        "res" = Tp::Or(&[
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
pub struct BlockLoadOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[attr(dialect = "xevm.load_cache_control")]
    pub cache_control: Option<Attribute<'a>>,
    #[dtype(strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept blockload_accept_0 {
            input: r#"llvm.func @blockload_scalar(%ptr: !llvm.ptr<3>) -> i8 {
  %loaded_a = xevm.blockload %ptr <{cache_control=#xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<3>) -> i8
  llvm.return %loaded_a : i8
}
"#,
            custom: r#"module {
  llvm.func @blockload_scalar(%arg0: !llvm.ptr<3>) -> i8 {
    %0 = xevm.blockload %arg0 <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<3>) -> i8
    llvm.return %0 : i8
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i8 (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "blockload_scalar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "xevm.blockload"(%arg0) <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<3>) -> i8
    "llvm.return"(%0) : (i8) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blockload_accept_1 {
            input: r#"llvm.func @blockload_as1(%ptr: !llvm.ptr<1>) -> vector<8xi16> {
  %loaded_a = xevm.blockload %ptr <{cache_control=#xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>) -> vector<8xi16>
  llvm.return %loaded_a : vector<8xi16>
}
"#,
            custom: r#"module {
  llvm.func @blockload_as1(%arg0: !llvm.ptr<1>) -> vector<8xi16> {
    %0 = xevm.blockload %arg0 <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>) -> vector<8xi16>
    llvm.return %0 : vector<8xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<8xi16> (ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "blockload_as1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    %0 = "xevm.blockload"(%arg0) <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>) -> vector<8xi16>
    "llvm.return"(%0) : (vector<8xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blockload_accept_2 {
            input: r#"llvm.func @blockload_as3(%ptr: !llvm.ptr<3>) -> vector<16xi8> {
  %loaded_a = xevm.blockload %ptr <{cache_control=#xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<3>) -> vector<16xi8>
  llvm.return %loaded_a : vector<16xi8>
}
"#,
            custom: r#"module {
  llvm.func @blockload_as3(%arg0: !llvm.ptr<3>) -> vector<16xi8> {
    %0 = xevm.blockload %arg0 <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<3>) -> vector<16xi8>
    llvm.return %0 : vector<16xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<16xi8> (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "blockload_as3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "xevm.blockload"(%arg0) <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<3>) -> vector<16xi8>
    "llvm.return"(%0) : (vector<16xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blockload_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i8 (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "blockload_scalar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "xevm.blockload"(%arg0) : (!llvm.ptr<3>) -> i8
    "llvm.return"(%0) : (i8) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @blockload_scalar(%arg0: !llvm.ptr<3>) -> i8 {
    %0 = xevm.blockload %arg0  : (!llvm.ptr<3>) -> i8
    llvm.return %0 : i8
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i8 (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "blockload_scalar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "xevm.blockload"(%arg0) : (!llvm.ptr<3>) -> i8
    "llvm.return"(%0) : (i8) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
