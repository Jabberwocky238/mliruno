#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.blockprefetch2d`: 2D block prefetch
///
/// The `xevm.blockprefetch2d` operation prefetches a two dimensional tile
/// from a larger base matrix residing in global memory. The parameters are:
///   * `ptr` - the base address of the base matrix containing the tile to prefetch
///   * `base_width` - the width of the base matrix in number of bytes.
///   * `base_height` - the number of rows in the base matrix
///   * `base_pitch` - the physical stride between the first columns of the current
///     row and the subsequent row in number of bytes.
///   * `x`, `y`, `tile_width`, `tile_height` - the starting offsets and shape of tile
///     to prefetch in number of elements.
///   * `elem_size_in_bits` - the size in bits of the matrix element
///     - 32 for f32, bf32
///     - 16 for f16, int16, bf16
///     - 8 for int8, int4, int2
///   * `v_blocks` - number of tiles in innermost dimension direction to prefetch
///   * `cache_control` - an enumerator that sets the cache behaviour
///
/// Example:
/// ```mlir
///   xevm.blockprefetch2d %ptr, %base_width, %base_height, %base_pitch, %x, %y
///     <{elem_size_in_bits=8 : i32, tile_width=32 : i32, tile_height=8 : i32,
///       v_blocks=1 : i32, cache_control=#xevm.load_cache_control<L1uc_L2uc_L3uc>}>
///     : (!llvm.ptr<1>, i32, i32, i32, i32, i32)
/// ```
#[mlir::op(
    "xevm.blockprefetch2d",
    format = "$ptr `,` $base_width `,` $base_height `,` $base_pitch `,` $x `,` $y prop-dict attr-dict `:` `(` qualified(type($ptr)) `,` qualified(type($base_width)) `,` qualified(type($base_height)) `,` qualified(type($base_pitch)) `,` qualified(type($x)) `,` qualified(type($y)) `)`",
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
    kinds(operands = [
        K::Any,
        K::Integer,
        K::Integer,
        K::Integer,
        K::Integer,
        K::Integer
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
        )
    )
)]
pub struct BlockPrefetch2dOp<'a> {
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
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept blockprefetch2d_accept_0 {
            input: r#"func.func @blockprefetch2d(%ptr: !llvm.ptr<1>, %base_width: i32, %base_height: i32,
  %base_pitch: i32, %x: i32, %y: i32) {
  xevm.blockprefetch2d %ptr, %base_width, %base_height, %base_pitch, %x, %y <{elem_size_in_bits=8 : i32,
    tile_width=32 : i32, tile_height=8 : i32, v_blocks=1 : i32,
    cache_control=#xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32)
  return
}
"#,
            custom: r#"module {
  func.func @blockprefetch2d(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) {
    xevm.blockprefetch2d %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>, elem_size_in_bits = 8 : i32, tile_height = 8 : i32, tile_width = 32 : i32, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> (), sym_name = "blockprefetch2d"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    "xevm.blockprefetch2d"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>, elem_size_in_bits = 8 : i32, tile_height = 8 : i32, tile_width = 32 : i32, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blockprefetch2d_accept_1 {
            input: r#"llvm.func @blockprefetch2d(%ptr: !llvm.ptr<1>, %base_width: i32, %base_height: i32, %base_pitch: i32, %x: i32, %y: i32) {
  xevm.blockprefetch2d %ptr, %base_width, %base_height, %base_pitch, %x, %y
    <{elem_size_in_bits=8 : i32, tile_width=32 : i32, tile_height=8 : i32, v_blocks=1 : i32,
      cache_control=#xevm.load_cache_control<L1uc_L2uc_L3uc>}>
    : (!llvm.ptr<1>, i32, i32, i32, i32, i32)
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @blockprefetch2d(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) {
    xevm.blockprefetch2d %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>, elem_size_in_bits = 8 : i32, tile_height = 8 : i32, tile_width = 32 : i32, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32)
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "blockprefetch2d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    "xevm.blockprefetch2d"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>, elem_size_in_bits = 8 : i32, tile_height = 8 : i32, tile_width = 32 : i32, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept blockprefetch2d_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> (), sym_name = "blockprefetch2d"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    "xevm.blockprefetch2d"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{elem_size_in_bits = 8 : i32, tile_height = 8 : i32, tile_width = 32 : i32, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @blockprefetch2d(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32) {
    xevm.blockprefetch2d %arg0, %arg1, %arg2, %arg3, %arg4, %arg5 <{elem_size_in_bits = 8 : i32, tile_height = 8 : i32, tile_width = 32 : i32, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> (), sym_name = "blockprefetch2d"}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32):
    "xevm.blockprefetch2d"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{elem_size_in_bits = 8 : i32, tile_height = 8 : i32, tile_width = 32 : i32, v_blocks = 1 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
