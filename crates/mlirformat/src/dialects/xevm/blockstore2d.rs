#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.blockstore2d`: 2D block store
///
/// The `xevm.blockstore2d` operation stores a two dimensional tile into a
/// larger matrix residing in global memory. The parameters are:
///   * `ptr` - the base address of the target matrix where to store the tile
///   * `base_width` - the width of the base matrix in number of bytes.
///   * `base_height` - the number of rows in the base matrix
///   * `base_pitch` - the physical stride between the first columns of the current
///     row and the subsequent row in number of bytes.
///   * `x`, `y`, `tile_width`, `tile_height` - the starting offsets and shape of the tile to store
///   in number of elements.
///   * `elem_size_in_bits` - the size in bits of the matrix element
///     - 32 for f32, tf32
///     - 16 for f16, int16, bf16
///     - 8 for int8
///   * `cache_control` - an enumerator that sets the cache behaviour
///   * `stored_val` - the tile to store
///
/// Example:
/// ```mlir
///   %base_width_c = arith.constant 64 : i32
///   %base_height_c = arith.constant 8 : i32
///   %base_pitch_c = arith.constant 64 : i32
///   %x = arith.constant 0 : i32
///   %y = arith.constant 0 : i32
///   xevm.blockstore2d %dst, %base_width_c, %base_height_c, %base_pitch_c, %x, %y, %src
///     <{elem_size_in_bits=32 : i32, tile_width=16 : i32, tile_height=8 : i32,
///       cache_control=#xevm.load_cache_control<Default>}>
///     : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
/// ```
#[mlir::op(
    "xevm.blockstore2d",
    format = "$ptr `,` $base_width `,` $base_height `,` $base_pitch `,` $x `,` $y `,` $stored_val prop-dict attr-dict `:` `(` qualified(type($ptr)) `,` qualified(type($base_width)) `,` qualified(type($base_height)) `,` qualified(type($base_pitch)) `,` qualified(type($x)) `,` qualified(type($y)) `,` qualified(type($stored_val)) `)`",
    effects(write(operand = 0)),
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
        "cache_control" = C::DialectCases(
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
        )
    ),
    kinds(operands = [
        K::Any,
        K::Integer,
        K::Integer,
        K::Integer,
        K::Integer,
        K::Integer,
        K::Vector
    ]),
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
        "stored_val" = Tp::And(&[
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
pub struct BlockStore2dOp<'a> {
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
    #[slot(stored_val_ty)]
    pub stored_val: ValueId,
    #[attr(int = "i32")]
    pub elem_size_in_bits: Attribute<'a>,
    #[attr(int = "i32")]
    pub tile_width: Attribute<'a>,
    #[attr(int = "i32")]
    pub tile_height: Attribute<'a>,
    #[attr(dialect = "xevm.store_cache_control")]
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
    pub stored_val_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept blockstore2d_accept_0 {
            input: r#"func.func @blockstore2d(%c: !llvm.ptr<1>, %base_width_c: i32, %base_height_c: i32,
  %base_pitch_c: i32, %x: i32, %y: i32, %c_result_casted: vector<8xi32>) {
  xevm.blockstore2d %c, %base_width_c, %base_height_c, %base_pitch_c, %x, %y, %c_result_casted
    <{elem_size_in_bits=32 : i32, tile_width=16 : i32, tile_height=8 : i32}>
    : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
  return
}
"#,
            custom: r#"module {
  func.func @blockstore2d(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: vector<8xi32>) {
    xevm.blockstore2d %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 <{elem_size_in_bits = 32 : i32, tile_height = 8 : i32, tile_width = 16 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>) -> (), sym_name = "blockstore2d"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: vector<8xi32>):
    "xevm.blockstore2d"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{elem_size_in_bits = 32 : i32, tile_height = 8 : i32, tile_width = 16 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blockstore2d_accept_1 {
            input: r#"llvm.func @blockstore2d(%c: !llvm.ptr<1>, %base_width_c: i32, %base_height_c: i32, %base_pitch_c: i32, %x: i32, %y: i32, %c_result_casted: vector<8xi32>) {
  xevm.blockstore2d %c, %base_width_c, %base_height_c, %base_pitch_c, %x, %y, %c_result_casted
    <{elem_size_in_bits=32 : i32, tile_width=16 : i32, tile_height=8 : i32}>
    : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @blockstore2d(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: vector<8xi32>) {
    xevm.blockstore2d %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 <{elem_size_in_bits = 32 : i32, tile_height = 8 : i32, tile_width = 16 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "blockstore2d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: vector<8xi32>):
    "xevm.blockstore2d"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{elem_size_in_bits = 32 : i32, tile_height = 8 : i32, tile_width = 16 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blockstore2d_accept_2 {
            input: r#"llvm.func @blockstore2d_cache_control(%c: !llvm.ptr<1>, %base_width_c: i32, %base_height_c: i32, %base_pitch_c: i32, %x: i32, %y: i32, %c_result_casted: vector<8xi32>) {
  xevm.blockstore2d %c, %base_width_c, %base_height_c, %base_pitch_c, %x, %y, %c_result_casted
    <{elem_size_in_bits=32 : i32, tile_width=16 : i32, tile_height=8 : i32, cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>}>
    : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @blockstore2d_cache_control(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: vector<8xi32>) {
    xevm.blockstore2d %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6 <{cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>, elem_size_in_bits = 32 : i32, tile_height = 8 : i32, tile_width = 16 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)>, linkage = #llvm.linkage<external>, sym_name = "blockstore2d_cache_control", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: vector<8xi32>):
    "xevm.blockstore2d"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{cache_control = #xevm.store_cache_control<L1wt_L2uc_L3wb>, elem_size_in_bits = 32 : i32, tile_height = 8 : i32, tile_width = 16 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
