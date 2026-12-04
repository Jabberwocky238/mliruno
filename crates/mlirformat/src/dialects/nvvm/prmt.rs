#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.prmt`: Permute bytes from two 32-bit registers
///
/// The `nvvm.prmt` operation constructs a permutation of the
/// bytes of the first one or two operands, selecting based on
/// the 2 least significant bits of the final operand.
///
/// The bytes in the first one or two source operands are numbered.
/// The first source operand (%lo) is numbered {b3, b2, b1, b0},
/// in the case of the '``default``', '``f4e``' and '``b4e``' variants,
/// the second source operand (%hi) is numbered {b7, b6, b5, b4}.
///
/// Modes:
/// - `default`: Index mode         - each nibble in `selector` selects a byte from the 8-byte pool
/// - `f4e`    : Forward 4 extract  - extracts 4 contiguous bytes starting from position in `selector`
/// - `b4e`    : Backward 4 extract - extracts 4 contiguous bytes in reverse order
/// - `rc8`    : Replicate 8        - replicates the lower 8 bits across the 32-bit result
/// - `ecl`    : Edge clamp left    - clamps out-of-range indices to the leftmost valid byte
/// - `ecr`    : Edge clamp right   - clamps out-of-range indices to the rightmost valid byte
/// - `rc16`   : Replicate 16       - replicates the lower 16 bits across the 32-bit result
///
/// Depending on the 2 least significant bits of the %selector operand, the result
/// of the permutation is defined as follows:
///
/// +------------+----------------+--------------+
/// |    Mode    | %selector[1:0] |    Output    |
/// +------------+----------------+--------------+
/// | '``f4e``'  | 0              | {3, 2, 1, 0} |
/// |            +----------------+--------------+
/// |            | 1              | {4, 3, 2, 1} |
/// |            +----------------+--------------+
/// |            | 2              | {5, 4, 3, 2} |
/// |            +----------------+--------------+
/// |            | 3              | {6, 5, 4, 3} |
/// +------------+----------------+--------------+
/// | '``b4e``'  | 0              | {5, 6, 7, 0} |
/// |            +----------------+--------------+
/// |            | 1              | {6, 7, 0, 1} |
/// |            +----------------+--------------+
/// |            | 2              | {7, 0, 1, 2} |
/// |            +----------------+--------------+
/// |            | 3              | {0, 1, 2, 3} |
/// +------------+----------------+--------------+
/// | '``rc8``'  | 0              | {0, 0, 0, 0} |
/// |            +----------------+--------------+
/// |            | 1              | {1, 1, 1, 1} |
/// |            +----------------+--------------+
/// |            | 2              | {2, 2, 2, 2} |
/// |            +----------------+--------------+
/// |            | 3              | {3, 3, 3, 3} |
/// +------------+----------------+--------------+
/// | '``ecl``'  | 0              | {3, 2, 1, 0} |
/// |            +----------------+--------------+
/// |            | 1              | {3, 2, 1, 1} |
/// |            +----------------+--------------+
/// |            | 2              | {3, 2, 2, 2} |
/// |            +----------------+--------------+
/// |            | 3              | {3, 3, 3, 3} |
/// +------------+----------------+--------------+
/// | '``ecr``'  | 0              | {0, 0, 0, 0} |
/// |            +----------------+--------------+
/// |            | 1              | {1, 1, 1, 0} |
/// |            +----------------+--------------+
/// |            | 2              | {2, 2, 1, 0} |
/// |            +----------------+--------------+
/// |            | 3              | {3, 2, 1, 0} |
/// +------------+----------------+--------------+
/// | '``rc16``' | 0              | {1, 0, 1, 0} |
/// |            +----------------+--------------+
/// |            | 1              | {3, 2, 3, 2} |
/// |            +----------------+--------------+
/// |            | 2              | {1, 0, 1, 0} |
/// |            +----------------+--------------+
/// |            | 3              | {3, 2, 3, 2} |
/// +------------+----------------+--------------+
///
/// [For more information, see PTX ISA]
/// (https://docs.nvidia.com/cuda/parallel-thread-execution/#data-movement-and-conversion-instructions-prmt)
#[mlir::op(
    "nvvm.prmt",
    format = "$mode $selector `,` $lo (`,` $hi^)? attr-dict `:` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("mode" = C::DialectCases(
        "nvvm.permute_mode",
        Pick::OneOf(&[
            "default",
            "f4e",
            "b4e",
            "rc8",
            "ecl",
            "ecr",
            "rc16"
        ])
    )),
    kinds(results = [K::Integer]),
    types(
        "lo" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "hi" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "selector" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct PermuteOp<'a> {
    #[slot(lo_ty)]
    pub lo: ValueId,
    #[slot(hi_ty)]
    pub hi: Vec<ValueId>,
    #[slot(selector_ty)]
    pub selector: ValueId,
    #[attr(dialect = "nvvm.permute_mode")]
    pub mode: Attribute<'a>,
    #[dtype(is = i32)]
    pub lo_ty: Type<'a>,
    #[dtype(is = i32)]
    pub hi_ty: Type<'a>,
    #[dtype(is = i32)]
    pub selector_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept prmt_accept_0 {
            input: r#"llvm.func @test_prmt_default(%sel: i32, %lo: i32, %hi: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<default> %sel, %lo, %hi : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_f4e(%pos: i32, %lo: i32, %hi: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<f4e> %pos, %lo, %hi : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_b4e(%pos: i32, %lo: i32, %hi: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<b4e> %pos, %lo, %hi : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_rc8(%sel: i32, %val: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<rc8> %sel, %val : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_ecl(%sel: i32, %val: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<ecl> %sel, %val : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_ecr(%sel: i32, %val: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<ecr> %sel, %val : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_rc16(%sel: i32, %val: i32) -> i32 {
  %result = nvvm.prmt #nvvm.permute_mode<rc16> %sel, %val : i32
  llvm.return %result : i32
}

llvm.func @test_prmt_mixed(%sel: i32, %lo: i32, %hi: i32) -> i32 {
  %r1 = nvvm.prmt #nvvm.permute_mode<default> %sel, %lo, %hi : i32

  %r2 = nvvm.prmt #nvvm.permute_mode<rc8> %sel, %r1 : i32

  %r3 = nvvm.prmt #nvvm.permute_mode<f4e> %lo, %r2, %sel : i32

  llvm.return %r3 : i32
}
"#,
            custom: r#"module {
  llvm.func @test_prmt_default(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
    %0 = nvvm.prmt <default> %arg0, %arg1, %arg2 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_f4e(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
    %0 = nvvm.prmt <f4e> %arg0, %arg1, %arg2 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_b4e(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
    %0 = nvvm.prmt <b4e> %arg0, %arg1, %arg2 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_rc8(%arg0: i32, %arg1: i32) -> i32 {
    %0 = nvvm.prmt <rc8> %arg0, %arg1 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_ecl(%arg0: i32, %arg1: i32) -> i32 {
    %0 = nvvm.prmt <ecl> %arg0, %arg1 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_ecr(%arg0: i32, %arg1: i32) -> i32 {
    %0 = nvvm.prmt <ecr> %arg0, %arg1 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_rc16(%arg0: i32, %arg1: i32) -> i32 {
    %0 = nvvm.prmt <rc16> %arg0, %arg1 : i32
    llvm.return %0 : i32
  }
  llvm.func @test_prmt_mixed(%arg0: i32, %arg1: i32, %arg2: i32) -> i32 {
    %0 = nvvm.prmt <default> %arg0, %arg1, %arg2 : i32
    %1 = nvvm.prmt <rc8> %arg0, %0 : i32
    %2 = nvvm.prmt <f4e> %arg1, %1, %arg0 : i32
    llvm.return %2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_default", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg17: i32, %arg18: i32, %arg19: i32):
    %9 = "nvvm.prmt"(%arg18, %arg19, %arg17) <{mode = #nvvm.permute_mode<default>}> : (i32, i32, i32) -> i32
    "llvm.return"(%9) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_f4e", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg14: i32, %arg15: i32, %arg16: i32):
    %8 = "nvvm.prmt"(%arg15, %arg16, %arg14) <{mode = #nvvm.permute_mode<f4e>}> : (i32, i32, i32) -> i32
    "llvm.return"(%8) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_b4e", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg11: i32, %arg12: i32, %arg13: i32):
    %7 = "nvvm.prmt"(%arg12, %arg13, %arg11) <{mode = #nvvm.permute_mode<b4e>}> : (i32, i32, i32) -> i32
    "llvm.return"(%7) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_rc8", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg9: i32, %arg10: i32):
    %6 = "nvvm.prmt"(%arg10, %arg9) <{mode = #nvvm.permute_mode<rc8>}> : (i32, i32) -> i32
    "llvm.return"(%6) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_ecl", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg7: i32, %arg8: i32):
    %5 = "nvvm.prmt"(%arg8, %arg7) <{mode = #nvvm.permute_mode<ecl>}> : (i32, i32) -> i32
    "llvm.return"(%5) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_ecr", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg5: i32, %arg6: i32):
    %4 = "nvvm.prmt"(%arg6, %arg5) <{mode = #nvvm.permute_mode<ecr>}> : (i32, i32) -> i32
    "llvm.return"(%4) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_rc16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: i32, %arg4: i32):
    %3 = "nvvm.prmt"(%arg4, %arg3) <{mode = #nvvm.permute_mode<rc16>}> : (i32, i32) -> i32
    "llvm.return"(%3) : (i32) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_prmt_mixed", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32):
    %0 = "nvvm.prmt"(%arg1, %arg2, %arg0) <{mode = #nvvm.permute_mode<default>}> : (i32, i32, i32) -> i32
    %1 = "nvvm.prmt"(%0, %arg0) <{mode = #nvvm.permute_mode<rc8>}> : (i32, i32) -> i32
    %2 = "nvvm.prmt"(%1, %arg0, %arg1) <{mode = #nvvm.permute_mode<f4e>}> : (i32, i32, i32) -> i32
    "llvm.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
