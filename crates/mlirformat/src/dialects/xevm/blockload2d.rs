#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from xevm.gen.rs ----

/// `xevm.blockload2d`: 2D block load
///
/// The `xevm.blockload2d` operation loads a two dimensional matrix tile
/// from a base matrix residing in global memory. The parameters are:
///   * `ptr` - the base address of the base matrix containing the tile to load
///   * `base_width` - the width of the base matrix in number of bytes.
///   * `base_height` - the number of rows in the base matrix
///   * `base_pitch` - the physical stride between the first columns of the current
///     row and the subsequent row in number of bytes.
///   * `x`, `y`, `tile_width`, `tile_height` - the starting offsets and shape of
///     the tile to load in number of elements.
///   * `elem_size_in_bits` - the size in bits of the matrix element type
///     - 32 for f32, tf32
///     - 16 for f16, int16, bf16
///     - 8 for int8
///   * `v_blocks` - number of consecutive tiles in innermost dimension direction to load
///   * `transpose` - transpose the tile in registers (useful for 32 bit element type)
///   * `pack_register` - pack element types narrower than register bit width.
///     [M, N] => [M/factor, N, factor] where factor is register_size_in_bits / elem_size_in_bits
///   * `cache_control` - an enumerator that sets the cache behaviour
///
/// Notes:
///   - the `transpose` and `pack_register` parameters are mutual exclusive
///   - transposing the tile loaded is used for A matrix in backward path or used for the B matrix operand
///     (D = C + A * B), where A has row-major layout and B should have column-major layout in memory.
///   - if the tile loaded contains out of bound elements of the matrix, they are filled with 0.
///
/// Example:
/// ```mlir
///   %base_width_a = arith.constant 32 : i32
///   %base_height_a = arith.constant 8 : i32
///   %base_pitch_a = arith.constant 32 : i32
///   %x = arith.constant 0 : i32
///   %y = arith.constant 0 : i32
///   %loaded_a = xevm.blockload2d %src, %base_width_a, %base_height_a, %base_pitch_a, %x, %y
///                 <{elem_size_in_bits=16 : i32, tile_width=16 : i32, tile_height=8 : i32,
///                   v_blocks=1 : i32, transpose=false : i32, pack_register=false,
///                   cache_control=#xevm.load_cache_control<Default>}>
///                 : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi16>
/// ```
#[mlir::op(
    "xevm.blockload2d",
    format = "$ptr `,` $base_width `,` $base_height `,` $base_pitch `,` $x `,` $y prop-dict attr-dict `:` functional-type($ptr $base_width $base_height $base_pitch $x $y, $res)",
    results(res),
    effects(read(operand = 0)),
    ods(
        "elem_size_in_bits" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "tile_width" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "tile_height" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "v_blocks" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "transpose" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "pack_register" = C::Int {
            width: 1,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "cache_control" = C::DialectCases(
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
        )
    ),
    kinds(
        operands = [
            K::Any,
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer,
            K::Integer
        ],
        results = [K::Vector]
    ),
    types(
        "ptr" = Tp::Dialect("llvm.ptr"),
        "base_width" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "base_height" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "base_pitch" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "x" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "y" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    Some(8),
                    None
                ),
                Tp::Int(
                    Some(16),
                    None
                ),
                Tp::Int(
                    Some(32),
                    None
                ),
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::TF32),
                Tp::Float(FloatKind::F16),
                Tp::Float(FloatKind::BF16)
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
    )
)]
pub struct BlockLoad2dOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    #[slot(base_width_ty)]
    pub base_width: ValueId,
    #[slot(base_height_ty)]
    pub base_height: ValueId,
    #[slot(base_pitch_ty)]
    pub base_pitch: ValueId,
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(y_ty)]
    pub y: ValueId,
    #[attr(int = "i32")]
    pub elem_size_in_bits: Attribute<'a>,
    #[attr(int = "i32")]
    pub tile_width: Attribute<'a>,
    #[attr(int = "i32")]
    pub tile_height: Attribute<'a>,
    #[attr(int = "i32")]
    pub v_blocks: Attribute<'a>,
    #[attr(int = "i1")]
    pub transpose: Attribute<'a>,
    #[attr(int = "i1")]
    pub pack_register: Attribute<'a>,
    #[attr(dialect = "xevm.load_cache_control")]
    pub cache_control: Option<Attribute<'a>>,
    #[dtype(strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    #[dtype(is = i32)]
    pub base_width_ty: Type<'a>,
    #[dtype(is = i32)]
    pub base_height_ty: Type<'a>,
    #[dtype(is = i32)]
    pub base_pitch_ty: Type<'a>,
    #[dtype(is = i32)]
    pub x_ty: Type<'a>,
    #[dtype(is = i32)]
    pub y_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept blockload2d_accept_0 {
            input: r#"llvm.func @blockload2d(%a: !llvm.ptr<1>, %base_width_a: i32, %base_height_a: i32, %base_pitch_a: i32, %x: i32, %y: i32) -> vector<8xi16> {
  %loaded_a = xevm.blockload2d %a, %base_width_a, %base_height_a, %base_pitch_a, %x, %y
    <{elem_size_in_bits=16 : i32, tile_width=16 : i32, tile_height=8 : i32, v_blocks=1 : i32, transpose=false,
      pack_register=false}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi16>
  llvm.return %loaded_a : vector<8xi16>
}
"#,
            custom: r#"module {
  llvm.func @blockload2d(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) -> vector<8xi16> {
    %0 = xevm.blockload2d %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 <{elem_size_in_bits = 16 : i32, pack_register = false, tile_height = 8 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi16>
    llvm.return %0 : vector<8xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<8xi16> (ptr<1>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "blockload2d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    %0 = "xevm.blockload2d"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{elem_size_in_bits = 16 : i32, pack_register = false, tile_height = 8 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi16>
    "llvm.return"(%0) : (vector<8xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blockload2d_accept_1 {
            input: r#"llvm.func @blockload2d_transpose(%a: !llvm.ptr<1>, %base_width_a: i32, %base_height_a: i32, %base_pitch_a: i32, %x: i32, %y: i32) -> vector<8xi32> {
  %loaded_a = xevm.blockload2d %a, %base_width_a, %base_height_a, %base_pitch_a, %x, %y
    <{elem_size_in_bits=32 : i32, tile_width=8 : i32, tile_height=16 : i32, v_blocks=1 : i32, transpose=true,
      pack_register=false}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi32>
  llvm.return %loaded_a : vector<8xi32>
}
"#,
            custom: r#"module {
  llvm.func @blockload2d_transpose(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) -> vector<8xi32> {
    %0 = xevm.blockload2d %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 <{elem_size_in_bits = 32 : i32, pack_register = false, tile_height = 16 : i32, tile_width = 8 : i32, transpose = true, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi32>
    llvm.return %0 : vector<8xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<8xi32> (ptr<1>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "blockload2d_transpose", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    %0 = "xevm.blockload2d"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{elem_size_in_bits = 32 : i32, pack_register = false, tile_height = 16 : i32, tile_width = 8 : i32, transpose = true, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi32>
    "llvm.return"(%0) : (vector<8xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blockload2d_accept_2 {
            input: r#"llvm.func @blockload2d_v_blocks(%a: !llvm.ptr<1>, %base_width_a: i32, %base_height_a: i32, %base_pitch_a: i32, %x: i32, %y: i32) -> vector<16xi16> {
  %loaded_a = xevm.blockload2d %a, %base_width_a, %base_height_a, %base_pitch_a, %x, %y
    <{elem_size_in_bits=16 : i32, tile_width=16 : i32, tile_height=8 : i32, v_blocks=2 : i32, transpose=false,
      pack_register=false}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<16xi16>
  llvm.return %loaded_a : vector<16xi16>
}
"#,
            custom: r#"module {
  llvm.func @blockload2d_v_blocks(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) -> vector<16xi16> {
    %0 = xevm.blockload2d %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 <{elem_size_in_bits = 16 : i32, pack_register = false, tile_height = 8 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 2 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<16xi16>
    llvm.return %0 : vector<16xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<16xi16> (ptr<1>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "blockload2d_v_blocks", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    %0 = "xevm.blockload2d"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{elem_size_in_bits = 16 : i32, pack_register = false, tile_height = 8 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 2 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<16xi16>
    "llvm.return"(%0) : (vector<16xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blockload2d_cover_0 {
            input: r#"func.func @blockload2d(%a: !llvm.ptr<1>, %base_width_a: i32, %base_height_a: i32,
  %base_pitch_a: i32, %x: i32, %y: i32) -> vector<8xi16> {
  %loaded_a = xevm.blockload2d %a, %base_width_a, %base_height_a, %base_pitch_a, %x, %y
    <{elem_size_in_bits=16 : i32, tile_width=16 : i32, tile_height=8 : i32, v_blocks=1 : i32,
    transpose=false, pack_register=false, cache_control=#xevm.load_cache_control<L1uc_L2uc_L3uc>}>
    : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi16>
  return %loaded_a : vector<8xi16>
}
"#,
            custom: r#"module {
  func.func @blockload2d(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) -> vector<8xi16> {
    %0 = xevm.blockload2d %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>, elem_size_in_bits = 16 : i32, pack_register = false, tile_height = 8 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi16>
    return %0 : vector<8xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi16>, sym_name = "blockload2d"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    %0 = "xevm.blockload2d"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>, elem_size_in_bits = 16 : i32, pack_register = false, tile_height = 8 : i32, tile_width = 16 : i32, transpose = false, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi16>
    "func.return"(%0) : (vector<8xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
