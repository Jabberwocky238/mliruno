//! Mesa NIR's ALU opcodes as a dialect (from Mesa 25.2.8's `src/compiler/nir/nir_opcodes.py`).
//! Not an MLIR dialect: loaded with `MlirOpt::load(NirDialect)`.

#![no_std]

extern crate alloc;

use mlirformat::{Effects, OpInfo, Trait, Type, ValueId, mlir};

/// A NIR type's base: what its bits mean
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NirBase {
    Float,
    Int,
    Uint,
    Bool,
}

/// A source's or result's NIR type: a base and a bit size (0: any size, the same as the others of size 0)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NirType {
    pub base: NirBase,
    pub bits: u8,
}

/// What nir_opcodes.py says of an opcode. A size is a vector's components; 0 is per component (the
/// result's size, a source's too).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NirOpcode<'n> {
    pub name: &'n str,
    pub inputs: &'n [(u8, NirType)],
    pub output: (u8, NirType),
    pub commutative: bool,
    pub associative: bool,
    /// the first two sources commute (ffma, fdot …)
    pub two_src_commutative: bool,
    pub selection: bool,
}

#[mlir::op("nir.alignbyte_amd", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct AlignbyteAmdOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.amul", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct AmulOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.andg_ir3", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct AndgIr3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16all_fequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16allFequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16all_fequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16allFequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16all_fequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16allFequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16all_fequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16allFequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16all_fequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16allFequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16all_fequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16allFequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16all_iequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16allIequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16all_iequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16allIequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16all_iequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16allIequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16all_iequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16allIequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16all_iequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16allIequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16all_iequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16allIequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16any_fnequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16anyFnequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16any_fnequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16anyFnequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16any_fnequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16anyFnequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16any_fnequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16anyFnequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16any_fnequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16anyFnequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16any_fnequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16anyFnequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16any_inequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16anyInequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16any_inequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16anyInequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16any_inequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16anyInequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16any_inequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16anyInequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16any_inequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16anyInequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16any_inequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B16anyInequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b16csel", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct B16cselOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b2b1", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct B2b1Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b2b16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct B2b16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b2b32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct B2b32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b2b8", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct B2b8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b2f16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct B2f16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b2f32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct B2f32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b2f64", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct B2f64Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b2i1", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct B2i1Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b2i16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct B2i16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b2i32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct B2i32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b2i64", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct B2i64Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b2i8", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct B2i8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32all_fequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32allFequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32all_fequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32allFequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32all_fequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32allFequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32all_fequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32allFequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32all_fequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32allFequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32all_fequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32allFequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32all_iequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32allIequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32all_iequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32allIequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32all_iequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32allIequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32all_iequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32allIequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32all_iequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32allIequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32all_iequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32allIequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32any_fnequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32anyFnequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32any_fnequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32anyFnequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32any_fnequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32anyFnequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32any_fnequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32anyFnequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32any_fnequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32anyFnequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32any_fnequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32anyFnequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32any_inequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32anyInequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32any_inequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32anyInequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32any_inequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32anyInequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32any_inequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32anyInequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32any_inequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32anyInequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32any_inequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B32anyInequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32csel", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct B32cselOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b32fcsel_mdg", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct B32fcselMdgOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8all_fequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8allFequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8all_fequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8allFequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8all_fequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8allFequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8all_fequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8allFequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8all_fequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8allFequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8all_fequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8allFequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8all_iequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8allIequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8all_iequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8allIequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8all_iequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8allIequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8all_iequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8allIequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8all_iequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8allIequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8all_iequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8allIequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8any_fnequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8anyFnequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8any_fnequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8anyFnequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8any_fnequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8anyFnequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8any_fnequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8anyFnequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8any_fnequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8anyFnequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8any_fnequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8anyFnequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8any_inequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8anyInequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8any_inequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8anyInequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8any_inequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8anyInequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8any_inequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8anyInequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8any_inequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8anyInequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8any_inequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct B8anyInequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.b8csel", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct B8cselOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ball_fequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BallFequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ball_fequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BallFequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ball_fequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BallFequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ball_fequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BallFequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ball_fequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BallFequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ball_fequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BallFequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ball_iequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BallIequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ball_iequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BallIequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ball_iequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BallIequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ball_iequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BallIequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ball_iequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BallIequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ball_iequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BallIequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bany_fnequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BanyFnequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bany_fnequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BanyFnequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bany_fnequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BanyFnequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bany_fnequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BanyFnequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bany_fnequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BanyFnequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bany_fnequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BanyFnequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bany_inequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BanyInequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bany_inequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BanyInequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bany_inequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BanyInequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bany_inequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BanyInequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bany_inequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BanyInequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bany_inequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BanyInequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bcsel", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct BcselOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bf2f", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Bf2fOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bfdot16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Bfdot16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bfdot2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Bfdot2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bfdot2_bfadd", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Bfdot2BfaddOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bfdot3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Bfdot3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bfdot4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Bfdot4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bfdot5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Bfdot5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bfdot8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Bfdot8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bffma", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct BffmaOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bfi", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct BfiOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bfm", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BfmOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bfmul", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BfmulOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bit_count", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct BitCountOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bitfield_insert", format = "$src0 `,` $src1 `,` $src2 `,` $src3 attr-dict `:` functional-type($src0 $src1 $src2 $src3, $result)", results(result))]
pub struct BitfieldInsertOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    #[slot(src3_ty)]
    pub src3: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub src3_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bitfield_reverse", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct BitfieldReverseOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bitfield_select", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct BitfieldSelectOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bitnz", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BitnzOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bitnz16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Bitnz16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bitnz32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Bitnz32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bitnz8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Bitnz8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bitz", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct BitzOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bitz16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Bitz16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bitz32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Bitz32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bitz8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Bitz8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.bounds_agx", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct BoundsAgxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.byte_perm_amd", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct BytePermAmdOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.cube_amd", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct CubeAmdOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.e4m3fn2f", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct E4m3fn2fOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.e5m22f", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct E5m22fOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.extr_agx", format = "$src0 `,` $src1 `,` $src2 `,` $src3 attr-dict `:` functional-type($src0 $src1 $src2 $src3, $result)", results(result))]
pub struct ExtrAgxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    #[slot(src3_ty)]
    pub src3: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub src3_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.extract_i16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct ExtractI16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.extract_i8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct ExtractI8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.extract_u16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct ExtractU16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.extract_u8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct ExtractU8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2bf", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2bfOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2e4m3fn", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2e4m3fnOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2e4m3fn_sat", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2e4m3fnSatOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2e4m3fn_satfn", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2e4m3fnSatfnOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2e5m2", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2e5m2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2e5m2_sat", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2e5m2SatOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2f16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2f16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2f16_rtne", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2f16RtneOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2f16_rtz", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2f16RtzOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2f32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2f32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2f64", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2f64Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2fmp", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2fmpOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2i1", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2i1Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2i16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2i16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2i32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2i32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2i64", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2i64Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2i8", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2i8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2imp", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2impOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2snorm_16_v3d", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2snorm16V3dOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2u1", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2u1Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2u16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2u16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2u32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2u32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2u64", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2u64Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2u8", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2u8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2ump", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2umpOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.f2unorm_16_v3d", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct F2unorm16V3dOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fabs", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FabsOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fadd", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FaddOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fall_equal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FallEqual16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fall_equal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FallEqual2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fall_equal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FallEqual3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fall_equal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FallEqual4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fall_equal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FallEqual5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fall_equal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FallEqual8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fany_nequal16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FanyNequal16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fany_nequal2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FanyNequal2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fany_nequal3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FanyNequal3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fany_nequal4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FanyNequal4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fany_nequal5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FanyNequal5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fany_nequal8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FanyNequal8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fceil", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FceilOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fclamp_pos", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FclampPosOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fcos", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FcosOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fcos_amd", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FcosAmdOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fcos_mdg", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FcosMdgOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fcsel", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct FcselOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fcsel_ge", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct FcselGeOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fcsel_gt", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct FcselGtOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdiv", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FdivOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdot16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fdot16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdot16_replicated", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fdot16ReplicatedOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdot2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fdot2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdot2_replicated", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fdot2ReplicatedOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdot3", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fdot3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdot3_replicated", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fdot3ReplicatedOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdot4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fdot4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdot4_replicated", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fdot4ReplicatedOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdot5", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fdot5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdot5_replicated", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fdot5ReplicatedOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdot8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fdot8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdot8_replicated", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fdot8ReplicatedOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdph", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FdphOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fdph_replicated", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FdphReplicatedOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.feq", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FeqOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.feq16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Feq16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.feq32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Feq32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.feq8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Feq8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fequ", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FequOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fequ16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fequ16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fequ32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fequ32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fequ8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fequ8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fexp2", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Fexp2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ffloor", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FfloorOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ffma", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct FfmaOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ffmaz", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct FfmazOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ffract", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FfractOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fge", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FgeOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fge16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fge16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fge32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fge32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fge8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fge8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fgeu", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FgeuOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fgeu16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fgeu16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fgeu32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fgeu32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fgeu8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fgeu8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.find_lsb", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FindLsbOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fisfinite", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FisfiniteOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fisfinite32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Fisfinite32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fisnormal", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FisnormalOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.flog2", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Flog2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.flrp", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct FlrpOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.flt", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FltOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.flt16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Flt16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.flt32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Flt32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.flt8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Flt8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fltu", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FltuOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fltu16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fltu16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fltu32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fltu32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fltu8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fltu8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fmax", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FmaxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fmax_agx", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FmaxAgxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fmin", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FminOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fmin_agx", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FminAgxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fmod", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FmodOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fmul", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FmulOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fmulz", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FmulzOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fneg", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FnegOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fneo", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FneoOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fneo16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fneo16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fneo32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fneo32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fneo8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fneo8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fneu", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FneuOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fneu16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fneu16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fneu32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fneu32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fneu8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Fneu8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ford", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FordOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ford16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ford16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ford32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ford32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ford8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ford8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fpow", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FpowOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fquantize2f16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Fquantize2f16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.frcp", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FrcpOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.frem", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FremOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.frexp_exp", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FrexpExpOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.frexp_sig", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FrexpSigOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fround_even", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FroundEvenOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.frsq", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FrsqOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fsat", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FsatOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fsat_signed", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FsatSignedOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fsign", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FsignOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fsin", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FsinOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fsin_agx", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FsinAgxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fsin_amd", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FsinAmdOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fsin_mdg", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FsinMdgOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fsqrt", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FsqrtOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fsub", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FsubOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fsum2", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Fsum2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fsum3", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Fsum3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.fsum4", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Fsum4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ftrunc", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct FtruncOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.funord", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct FunordOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.funord16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Funord16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.funord32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Funord32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.funord8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Funord8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.i2f16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct I2f16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.i2f32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct I2f32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.i2f64", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct I2f64Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.i2fmp", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct I2fmpOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.i2i1", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct I2i1Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.i2i16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct I2i16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.i2i32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct I2i32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.i2i64", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct I2i64Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.i2i8", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct I2i8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.i2imp", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct I2impOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.i32csel_ge", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct I32cselGeOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.i32csel_gt", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct I32cselGtOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.iabs", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct IabsOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.iadd", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IaddOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.iadd3", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Iadd3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.iadd_sat", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IaddSatOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.iand", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IandOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ibfe", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct IbfeOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ibitfield_extract", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct IbitfieldExtractOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.icsel_eqz", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct IcselEqzOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.idiv", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IdivOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ieq", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IeqOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ieq16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ieq16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ieq32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ieq32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ieq8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ieq8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ifind_msb", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct IfindMsbOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ifind_msb_rev", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct IfindMsbRevOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ige", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IgeOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ige16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ige16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ige32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ige32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ige8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ige8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ihadd", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IhaddOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ilea_agx", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct IleaAgxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ilt", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IltOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ilt16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ilt16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ilt32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ilt32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ilt8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ilt8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imad", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct ImadOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imad24_ir3", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Imad24Ir3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imadsh_mix16", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct ImadshMix16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imadshl_agx", format = "$src0 `,` $src1 `,` $src2 `,` $src3 attr-dict `:` functional-type($src0 $src1 $src2 $src3, $result)", results(result))]
pub struct ImadshlAgxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    #[slot(src3_ty)]
    pub src3: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub src3_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imax", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct ImaxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imin", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IminOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imod", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct ImodOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imsubshl_agx", format = "$src0 `,` $src1 `,` $src2 `,` $src3 attr-dict `:` functional-type($src0 $src1 $src2 $src3, $result)", results(result))]
pub struct ImsubshlAgxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    #[slot(src3_ty)]
    pub src3: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub src3_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imul", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct ImulOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imul24", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Imul24Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imul24_relaxed", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Imul24RelaxedOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imul_2x32_64", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Imul2x3264Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imul_32x16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Imul32x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.imul_high", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct ImulHighOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ine", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IneOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ine16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ine16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ine32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ine32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ine8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ine8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ineg", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct InegOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.inot", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct InotOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.insert_u16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct InsertU16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.insert_u8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct InsertU8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.interleave_agx", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct InterleaveAgxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ior", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IorOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.irem", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IremOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.irhadd", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IrhaddOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ishl", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IshlOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ishr", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IshrOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.isign", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct IsignOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.isub", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IsubOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.isub_sat", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IsubSatOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ixor", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct IxorOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ldexp", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct LdexpOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ldexp16_pan", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ldexp16PanOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.lea_nv", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct LeaNvOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.mov", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct MovOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.mqsad_4x8", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Mqsad4x8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.msad_4x8", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Msad4x8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_2x16_to_snorm_2x8_v3d", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Pack2x16ToSnorm2x8V3dOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_2x16_to_unorm_10_2_v3d", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Pack2x16ToUnorm102V3dOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_2x16_to_unorm_2x10_v3d", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Pack2x16ToUnorm2x10V3dOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_2x16_to_unorm_2x8_v3d", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Pack2x16ToUnorm2x8V3dOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_2x32_to_2x16_v3d", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Pack2x32To2x16V3dOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_32_2x16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Pack322x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_32_2x16_split", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Pack322x16SplitOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_32_4x8", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Pack324x8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_32_4x8_split", format = "$src0 `,` $src1 `,` $src2 `,` $src3 attr-dict `:` functional-type($src0 $src1 $src2 $src3, $result)", results(result))]
pub struct Pack324x8SplitOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    #[slot(src3_ty)]
    pub src3: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub src3_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_32_to_r11g11b10_v3d", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Pack32ToR11g11b10V3dOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_4x16_to_4x8_v3d", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Pack4x16To4x8V3dOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_64_2x32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Pack642x32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_64_2x32_split", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Pack642x32SplitOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_64_4x16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Pack644x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_double_2x32_dxil", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct PackDouble2x32DxilOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_half_2x16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct PackHalf2x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_half_2x16_rtz_split", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct PackHalf2x16RtzSplitOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_half_2x16_split", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct PackHalf2x16SplitOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_sint_2x16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct PackSint2x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_snorm_2x16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct PackSnorm2x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_snorm_4x8", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct PackSnorm4x8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_uint_2x16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct PackUint2x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_uint_32_to_r10g10b10a2_v3d", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct PackUint32ToR10g10b10a2V3dOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_unorm_2x16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct PackUnorm2x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_unorm_4x8", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct PackUnorm4x8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_uvec2_to_uint", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct PackUvec2ToUintOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.pack_uvec4_to_uint", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct PackUvec4ToUintOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.prmt_nv", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct PrmtNvOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.sdot_2x16_iadd", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Sdot2x16IaddOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.sdot_2x16_iadd_sat", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Sdot2x16IaddSatOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.sdot_4x8_iadd", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Sdot4x8IaddOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.sdot_4x8_iadd_sat", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Sdot4x8IaddSatOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.seq", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct SeqOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.sge", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct SgeOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.shfr", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct ShfrOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.shlg_ir3", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct ShlgIr3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.shlm_ir3", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct ShlmIr3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.shrg_ir3", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct ShrgIr3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.shrm_ir3", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct ShrmIr3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.slt", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct SltOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.sne", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct SneOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.sudot_4x8_iadd", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Sudot4x8IaddOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.sudot_4x8_iadd_sat", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Sudot4x8IaddSatOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.u2f16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct U2f16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.u2f32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct U2f32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.u2f64", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct U2f64Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.u2fmp", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct U2fmpOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.u2u1", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct U2u1Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.u2u16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct U2u16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.u2u32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct U2u32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.u2u64", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct U2u64Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.u2u8", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct U2u8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.uabs_isub", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UabsIsubOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.uabs_usub", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UabsUsubOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.uadd_carry", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UaddCarryOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.uadd_sat", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UaddSatOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ubfe", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct UbfeOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ubitfield_extract", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct UbitfieldExtractOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.uclz", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct UclzOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.udiv", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UdivOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.udiv_aligned_4", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct UdivAligned4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.udot_2x16_uadd", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Udot2x16UaddOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.udot_2x16_uadd_sat", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Udot2x16UaddSatOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.udot_4x8_uadd", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Udot4x8UaddOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.udot_4x8_uadd_sat", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Udot4x8UaddSatOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ufind_msb", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct UfindMsbOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ufind_msb_rev", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct UfindMsbRevOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.uge", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UgeOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.uge16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Uge16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.uge32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Uge32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.uge8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Uge8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.uhadd", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UhaddOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ulea_agx", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct UleaAgxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ult", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UltOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ult16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ult16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ult32", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ult32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ult8", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ult8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umad24", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Umad24Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umad24_relaxed", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Umad24RelaxedOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umax", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UmaxOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umax_4x8_vc4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Umax4x8Vc4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umin", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UminOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umin_4x8_vc4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Umin4x8Vc4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umod", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UmodOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umul24", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Umul24Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umul24_relaxed", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Umul24RelaxedOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umul_2x32_64", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Umul2x3264Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umul_32x16", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Umul32x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umul_high", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UmulHighOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umul_low", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UmulLowOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.umul_unorm_4x8_vc4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UmulUnorm4x8Vc4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_32_2x16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Unpack322x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_32_2x16_split_x", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Unpack322x16SplitXOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_32_2x16_split_y", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Unpack322x16SplitYOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_32_4x8", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Unpack324x8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_64_2x32", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Unpack642x32Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_64_2x32_split_x", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Unpack642x32SplitXOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_64_2x32_split_y", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Unpack642x32SplitYOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_64_4x16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct Unpack644x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_double_2x32_dxil", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct UnpackDouble2x32DxilOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_half_2x16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct UnpackHalf2x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_half_2x16_split_x", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct UnpackHalf2x16SplitXOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_half_2x16_split_y", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct UnpackHalf2x16SplitYOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_snorm_2x16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct UnpackSnorm2x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_snorm_4x8", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct UnpackSnorm4x8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_unorm_2x16", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct UnpackUnorm2x16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.unpack_unorm_4x8", format = "$src0 attr-dict `:` functional-type($src0, $result)", results(result))]
pub struct UnpackUnorm4x8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    pub src0_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.urhadd", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UrhaddOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.urol", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UrolOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.uror", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UrorOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.usadd_4x8_vc4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Usadd4x8Vc4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ushr", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UshrOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.ussub_4x8_vc4", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Ussub4x8Vc4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.usub_borrow", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UsubBorrowOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.usub_sat", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct UsubSatOp<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.vec16", format = "$src0 `,` $src1 `,` $src2 `,` $src3 `,` $src4 `,` $src5 `,` $src6 `,` $src7 `,` $src8 `,` $src9 `,` $src10 `,` $src11 `,` $src12 `,` $src13 `,` $src14 `,` $src15 attr-dict `:` functional-type($src0 $src1 $src2 $src3 $src4 $src5 $src6 $src7 $src8 $src9 $src10 $src11 $src12 $src13 $src14 $src15, $result)", results(result))]
pub struct Vec16Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    #[slot(src3_ty)]
    pub src3: ValueId,
    #[slot(src4_ty)]
    pub src4: ValueId,
    #[slot(src5_ty)]
    pub src5: ValueId,
    #[slot(src6_ty)]
    pub src6: ValueId,
    #[slot(src7_ty)]
    pub src7: ValueId,
    #[slot(src8_ty)]
    pub src8: ValueId,
    #[slot(src9_ty)]
    pub src9: ValueId,
    #[slot(src10_ty)]
    pub src10: ValueId,
    #[slot(src11_ty)]
    pub src11: ValueId,
    #[slot(src12_ty)]
    pub src12: ValueId,
    #[slot(src13_ty)]
    pub src13: ValueId,
    #[slot(src14_ty)]
    pub src14: ValueId,
    #[slot(src15_ty)]
    pub src15: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub src3_ty: Type<'a>,
    pub src4_ty: Type<'a>,
    pub src5_ty: Type<'a>,
    pub src6_ty: Type<'a>,
    pub src7_ty: Type<'a>,
    pub src8_ty: Type<'a>,
    pub src9_ty: Type<'a>,
    pub src10_ty: Type<'a>,
    pub src11_ty: Type<'a>,
    pub src12_ty: Type<'a>,
    pub src13_ty: Type<'a>,
    pub src14_ty: Type<'a>,
    pub src15_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.vec2", format = "$src0 `,` $src1 attr-dict `:` functional-type($src0 $src1, $result)", results(result))]
pub struct Vec2Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.vec3", format = "$src0 `,` $src1 `,` $src2 attr-dict `:` functional-type($src0 $src1 $src2, $result)", results(result))]
pub struct Vec3Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.vec4", format = "$src0 `,` $src1 `,` $src2 `,` $src3 attr-dict `:` functional-type($src0 $src1 $src2 $src3, $result)", results(result))]
pub struct Vec4Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    #[slot(src3_ty)]
    pub src3: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub src3_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.vec5", format = "$src0 `,` $src1 `,` $src2 `,` $src3 `,` $src4 attr-dict `:` functional-type($src0 $src1 $src2 $src3 $src4, $result)", results(result))]
pub struct Vec5Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    #[slot(src3_ty)]
    pub src3: ValueId,
    #[slot(src4_ty)]
    pub src4: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub src3_ty: Type<'a>,
    pub src4_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

#[mlir::op("nir.vec8", format = "$src0 `,` $src1 `,` $src2 `,` $src3 `,` $src4 `,` $src5 `,` $src6 `,` $src7 attr-dict `:` functional-type($src0 $src1 $src2 $src3 $src4 $src5 $src6 $src7, $result)", results(result))]
pub struct Vec8Op<'a> {
    #[slot(src0_ty)]
    pub src0: ValueId,
    #[slot(src1_ty)]
    pub src1: ValueId,
    #[slot(src2_ty)]
    pub src2: ValueId,
    #[slot(src3_ty)]
    pub src3: ValueId,
    #[slot(src4_ty)]
    pub src4: ValueId,
    #[slot(src5_ty)]
    pub src5: ValueId,
    #[slot(src6_ty)]
    pub src6: ValueId,
    #[slot(src7_ty)]
    pub src7: ValueId,
    pub src0_ty: Type<'a>,
    pub src1_ty: Type<'a>,
    pub src2_ty: Type<'a>,
    pub src3_ty: Type<'a>,
    pub src4_ty: Type<'a>,
    pub src5_ty: Type<'a>,
    pub src6_ty: Type<'a>,
    pub src7_ty: Type<'a>,
    pub exact: bool,
    pub result: Type<'a>,
}

/// The nir dialect. Its ops compute and nothing else: no effects, always speculatable; a commutative
/// opcode's op commutes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NirDialect;

impl mlirformat::Dialect for NirDialect {
    fn namespace(&self) -> &'static str {
        "nir"
    }

    fn ops(&self) -> mlirformat::__Vec<mlirformat::Template> {
        mlirformat::__vec![
            AlignbyteAmdOp::template(),
            AmulOp::template(),
            AndgIr3Op::template(),
            B16allFequal16Op::template(),
            B16allFequal2Op::template(),
            B16allFequal3Op::template(),
            B16allFequal4Op::template(),
            B16allFequal5Op::template(),
            B16allFequal8Op::template(),
            B16allIequal16Op::template(),
            B16allIequal2Op::template(),
            B16allIequal3Op::template(),
            B16allIequal4Op::template(),
            B16allIequal5Op::template(),
            B16allIequal8Op::template(),
            B16anyFnequal16Op::template(),
            B16anyFnequal2Op::template(),
            B16anyFnequal3Op::template(),
            B16anyFnequal4Op::template(),
            B16anyFnequal5Op::template(),
            B16anyFnequal8Op::template(),
            B16anyInequal16Op::template(),
            B16anyInequal2Op::template(),
            B16anyInequal3Op::template(),
            B16anyInequal4Op::template(),
            B16anyInequal5Op::template(),
            B16anyInequal8Op::template(),
            B16cselOp::template(),
            B2b1Op::template(),
            B2b16Op::template(),
            B2b32Op::template(),
            B2b8Op::template(),
            B2f16Op::template(),
            B2f32Op::template(),
            B2f64Op::template(),
            B2i1Op::template(),
            B2i16Op::template(),
            B2i32Op::template(),
            B2i64Op::template(),
            B2i8Op::template(),
            B32allFequal16Op::template(),
            B32allFequal2Op::template(),
            B32allFequal3Op::template(),
            B32allFequal4Op::template(),
            B32allFequal5Op::template(),
            B32allFequal8Op::template(),
            B32allIequal16Op::template(),
            B32allIequal2Op::template(),
            B32allIequal3Op::template(),
            B32allIequal4Op::template(),
            B32allIequal5Op::template(),
            B32allIequal8Op::template(),
            B32anyFnequal16Op::template(),
            B32anyFnequal2Op::template(),
            B32anyFnequal3Op::template(),
            B32anyFnequal4Op::template(),
            B32anyFnequal5Op::template(),
            B32anyFnequal8Op::template(),
            B32anyInequal16Op::template(),
            B32anyInequal2Op::template(),
            B32anyInequal3Op::template(),
            B32anyInequal4Op::template(),
            B32anyInequal5Op::template(),
            B32anyInequal8Op::template(),
            B32cselOp::template(),
            B32fcselMdgOp::template(),
            B8allFequal16Op::template(),
            B8allFequal2Op::template(),
            B8allFequal3Op::template(),
            B8allFequal4Op::template(),
            B8allFequal5Op::template(),
            B8allFequal8Op::template(),
            B8allIequal16Op::template(),
            B8allIequal2Op::template(),
            B8allIequal3Op::template(),
            B8allIequal4Op::template(),
            B8allIequal5Op::template(),
            B8allIequal8Op::template(),
            B8anyFnequal16Op::template(),
            B8anyFnequal2Op::template(),
            B8anyFnequal3Op::template(),
            B8anyFnequal4Op::template(),
            B8anyFnequal5Op::template(),
            B8anyFnequal8Op::template(),
            B8anyInequal16Op::template(),
            B8anyInequal2Op::template(),
            B8anyInequal3Op::template(),
            B8anyInequal4Op::template(),
            B8anyInequal5Op::template(),
            B8anyInequal8Op::template(),
            B8cselOp::template(),
            BallFequal16Op::template(),
            BallFequal2Op::template(),
            BallFequal3Op::template(),
            BallFequal4Op::template(),
            BallFequal5Op::template(),
            BallFequal8Op::template(),
            BallIequal16Op::template(),
            BallIequal2Op::template(),
            BallIequal3Op::template(),
            BallIequal4Op::template(),
            BallIequal5Op::template(),
            BallIequal8Op::template(),
            BanyFnequal16Op::template(),
            BanyFnequal2Op::template(),
            BanyFnequal3Op::template(),
            BanyFnequal4Op::template(),
            BanyFnequal5Op::template(),
            BanyFnequal8Op::template(),
            BanyInequal16Op::template(),
            BanyInequal2Op::template(),
            BanyInequal3Op::template(),
            BanyInequal4Op::template(),
            BanyInequal5Op::template(),
            BanyInequal8Op::template(),
            BcselOp::template(),
            Bf2fOp::template(),
            Bfdot16Op::template(),
            Bfdot2Op::template(),
            Bfdot2BfaddOp::template(),
            Bfdot3Op::template(),
            Bfdot4Op::template(),
            Bfdot5Op::template(),
            Bfdot8Op::template(),
            BffmaOp::template(),
            BfiOp::template(),
            BfmOp::template(),
            BfmulOp::template(),
            BitCountOp::template(),
            BitfieldInsertOp::template(),
            BitfieldReverseOp::template(),
            BitfieldSelectOp::template(),
            BitnzOp::template(),
            Bitnz16Op::template(),
            Bitnz32Op::template(),
            Bitnz8Op::template(),
            BitzOp::template(),
            Bitz16Op::template(),
            Bitz32Op::template(),
            Bitz8Op::template(),
            BoundsAgxOp::template(),
            BytePermAmdOp::template(),
            CubeAmdOp::template(),
            E4m3fn2fOp::template(),
            E5m22fOp::template(),
            ExtrAgxOp::template(),
            ExtractI16Op::template(),
            ExtractI8Op::template(),
            ExtractU16Op::template(),
            ExtractU8Op::template(),
            F2bfOp::template(),
            F2e4m3fnOp::template(),
            F2e4m3fnSatOp::template(),
            F2e4m3fnSatfnOp::template(),
            F2e5m2Op::template(),
            F2e5m2SatOp::template(),
            F2f16Op::template(),
            F2f16RtneOp::template(),
            F2f16RtzOp::template(),
            F2f32Op::template(),
            F2f64Op::template(),
            F2fmpOp::template(),
            F2i1Op::template(),
            F2i16Op::template(),
            F2i32Op::template(),
            F2i64Op::template(),
            F2i8Op::template(),
            F2impOp::template(),
            F2snorm16V3dOp::template(),
            F2u1Op::template(),
            F2u16Op::template(),
            F2u32Op::template(),
            F2u64Op::template(),
            F2u8Op::template(),
            F2umpOp::template(),
            F2unorm16V3dOp::template(),
            FabsOp::template(),
            FaddOp::template(),
            FallEqual16Op::template(),
            FallEqual2Op::template(),
            FallEqual3Op::template(),
            FallEqual4Op::template(),
            FallEqual5Op::template(),
            FallEqual8Op::template(),
            FanyNequal16Op::template(),
            FanyNequal2Op::template(),
            FanyNequal3Op::template(),
            FanyNequal4Op::template(),
            FanyNequal5Op::template(),
            FanyNequal8Op::template(),
            FceilOp::template(),
            FclampPosOp::template(),
            FcosOp::template(),
            FcosAmdOp::template(),
            FcosMdgOp::template(),
            FcselOp::template(),
            FcselGeOp::template(),
            FcselGtOp::template(),
            FdivOp::template(),
            Fdot16Op::template(),
            Fdot16ReplicatedOp::template(),
            Fdot2Op::template(),
            Fdot2ReplicatedOp::template(),
            Fdot3Op::template(),
            Fdot3ReplicatedOp::template(),
            Fdot4Op::template(),
            Fdot4ReplicatedOp::template(),
            Fdot5Op::template(),
            Fdot5ReplicatedOp::template(),
            Fdot8Op::template(),
            Fdot8ReplicatedOp::template(),
            FdphOp::template(),
            FdphReplicatedOp::template(),
            FeqOp::template(),
            Feq16Op::template(),
            Feq32Op::template(),
            Feq8Op::template(),
            FequOp::template(),
            Fequ16Op::template(),
            Fequ32Op::template(),
            Fequ8Op::template(),
            Fexp2Op::template(),
            FfloorOp::template(),
            FfmaOp::template(),
            FfmazOp::template(),
            FfractOp::template(),
            FgeOp::template(),
            Fge16Op::template(),
            Fge32Op::template(),
            Fge8Op::template(),
            FgeuOp::template(),
            Fgeu16Op::template(),
            Fgeu32Op::template(),
            Fgeu8Op::template(),
            FindLsbOp::template(),
            FisfiniteOp::template(),
            Fisfinite32Op::template(),
            FisnormalOp::template(),
            Flog2Op::template(),
            FlrpOp::template(),
            FltOp::template(),
            Flt16Op::template(),
            Flt32Op::template(),
            Flt8Op::template(),
            FltuOp::template(),
            Fltu16Op::template(),
            Fltu32Op::template(),
            Fltu8Op::template(),
            FmaxOp::template(),
            FmaxAgxOp::template(),
            FminOp::template(),
            FminAgxOp::template(),
            FmodOp::template(),
            FmulOp::template(),
            FmulzOp::template(),
            FnegOp::template(),
            FneoOp::template(),
            Fneo16Op::template(),
            Fneo32Op::template(),
            Fneo8Op::template(),
            FneuOp::template(),
            Fneu16Op::template(),
            Fneu32Op::template(),
            Fneu8Op::template(),
            FordOp::template(),
            Ford16Op::template(),
            Ford32Op::template(),
            Ford8Op::template(),
            FpowOp::template(),
            Fquantize2f16Op::template(),
            FrcpOp::template(),
            FremOp::template(),
            FrexpExpOp::template(),
            FrexpSigOp::template(),
            FroundEvenOp::template(),
            FrsqOp::template(),
            FsatOp::template(),
            FsatSignedOp::template(),
            FsignOp::template(),
            FsinOp::template(),
            FsinAgxOp::template(),
            FsinAmdOp::template(),
            FsinMdgOp::template(),
            FsqrtOp::template(),
            FsubOp::template(),
            Fsum2Op::template(),
            Fsum3Op::template(),
            Fsum4Op::template(),
            FtruncOp::template(),
            FunordOp::template(),
            Funord16Op::template(),
            Funord32Op::template(),
            Funord8Op::template(),
            I2f16Op::template(),
            I2f32Op::template(),
            I2f64Op::template(),
            I2fmpOp::template(),
            I2i1Op::template(),
            I2i16Op::template(),
            I2i32Op::template(),
            I2i64Op::template(),
            I2i8Op::template(),
            I2impOp::template(),
            I32cselGeOp::template(),
            I32cselGtOp::template(),
            IabsOp::template(),
            IaddOp::template(),
            Iadd3Op::template(),
            IaddSatOp::template(),
            IandOp::template(),
            IbfeOp::template(),
            IbitfieldExtractOp::template(),
            IcselEqzOp::template(),
            IdivOp::template(),
            IeqOp::template(),
            Ieq16Op::template(),
            Ieq32Op::template(),
            Ieq8Op::template(),
            IfindMsbOp::template(),
            IfindMsbRevOp::template(),
            IgeOp::template(),
            Ige16Op::template(),
            Ige32Op::template(),
            Ige8Op::template(),
            IhaddOp::template(),
            IleaAgxOp::template(),
            IltOp::template(),
            Ilt16Op::template(),
            Ilt32Op::template(),
            Ilt8Op::template(),
            ImadOp::template(),
            Imad24Ir3Op::template(),
            ImadshMix16Op::template(),
            ImadshlAgxOp::template(),
            ImaxOp::template(),
            IminOp::template(),
            ImodOp::template(),
            ImsubshlAgxOp::template(),
            ImulOp::template(),
            Imul24Op::template(),
            Imul24RelaxedOp::template(),
            Imul2x3264Op::template(),
            Imul32x16Op::template(),
            ImulHighOp::template(),
            IneOp::template(),
            Ine16Op::template(),
            Ine32Op::template(),
            Ine8Op::template(),
            InegOp::template(),
            InotOp::template(),
            InsertU16Op::template(),
            InsertU8Op::template(),
            InterleaveAgxOp::template(),
            IorOp::template(),
            IremOp::template(),
            IrhaddOp::template(),
            IshlOp::template(),
            IshrOp::template(),
            IsignOp::template(),
            IsubOp::template(),
            IsubSatOp::template(),
            IxorOp::template(),
            LdexpOp::template(),
            Ldexp16PanOp::template(),
            LeaNvOp::template(),
            MovOp::template(),
            Mqsad4x8Op::template(),
            Msad4x8Op::template(),
            Pack2x16ToSnorm2x8V3dOp::template(),
            Pack2x16ToUnorm102V3dOp::template(),
            Pack2x16ToUnorm2x10V3dOp::template(),
            Pack2x16ToUnorm2x8V3dOp::template(),
            Pack2x32To2x16V3dOp::template(),
            Pack322x16Op::template(),
            Pack322x16SplitOp::template(),
            Pack324x8Op::template(),
            Pack324x8SplitOp::template(),
            Pack32ToR11g11b10V3dOp::template(),
            Pack4x16To4x8V3dOp::template(),
            Pack642x32Op::template(),
            Pack642x32SplitOp::template(),
            Pack644x16Op::template(),
            PackDouble2x32DxilOp::template(),
            PackHalf2x16Op::template(),
            PackHalf2x16RtzSplitOp::template(),
            PackHalf2x16SplitOp::template(),
            PackSint2x16Op::template(),
            PackSnorm2x16Op::template(),
            PackSnorm4x8Op::template(),
            PackUint2x16Op::template(),
            PackUint32ToR10g10b10a2V3dOp::template(),
            PackUnorm2x16Op::template(),
            PackUnorm4x8Op::template(),
            PackUvec2ToUintOp::template(),
            PackUvec4ToUintOp::template(),
            PrmtNvOp::template(),
            Sdot2x16IaddOp::template(),
            Sdot2x16IaddSatOp::template(),
            Sdot4x8IaddOp::template(),
            Sdot4x8IaddSatOp::template(),
            SeqOp::template(),
            SgeOp::template(),
            ShfrOp::template(),
            ShlgIr3Op::template(),
            ShlmIr3Op::template(),
            ShrgIr3Op::template(),
            ShrmIr3Op::template(),
            SltOp::template(),
            SneOp::template(),
            Sudot4x8IaddOp::template(),
            Sudot4x8IaddSatOp::template(),
            U2f16Op::template(),
            U2f32Op::template(),
            U2f64Op::template(),
            U2fmpOp::template(),
            U2u1Op::template(),
            U2u16Op::template(),
            U2u32Op::template(),
            U2u64Op::template(),
            U2u8Op::template(),
            UabsIsubOp::template(),
            UabsUsubOp::template(),
            UaddCarryOp::template(),
            UaddSatOp::template(),
            UbfeOp::template(),
            UbitfieldExtractOp::template(),
            UclzOp::template(),
            UdivOp::template(),
            UdivAligned4Op::template(),
            Udot2x16UaddOp::template(),
            Udot2x16UaddSatOp::template(),
            Udot4x8UaddOp::template(),
            Udot4x8UaddSatOp::template(),
            UfindMsbOp::template(),
            UfindMsbRevOp::template(),
            UgeOp::template(),
            Uge16Op::template(),
            Uge32Op::template(),
            Uge8Op::template(),
            UhaddOp::template(),
            UleaAgxOp::template(),
            UltOp::template(),
            Ult16Op::template(),
            Ult32Op::template(),
            Ult8Op::template(),
            Umad24Op::template(),
            Umad24RelaxedOp::template(),
            UmaxOp::template(),
            Umax4x8Vc4Op::template(),
            UminOp::template(),
            Umin4x8Vc4Op::template(),
            UmodOp::template(),
            Umul24Op::template(),
            Umul24RelaxedOp::template(),
            Umul2x3264Op::template(),
            Umul32x16Op::template(),
            UmulHighOp::template(),
            UmulLowOp::template(),
            UmulUnorm4x8Vc4Op::template(),
            Unpack322x16Op::template(),
            Unpack322x16SplitXOp::template(),
            Unpack322x16SplitYOp::template(),
            Unpack324x8Op::template(),
            Unpack642x32Op::template(),
            Unpack642x32SplitXOp::template(),
            Unpack642x32SplitYOp::template(),
            Unpack644x16Op::template(),
            UnpackDouble2x32DxilOp::template(),
            UnpackHalf2x16Op::template(),
            UnpackHalf2x16SplitXOp::template(),
            UnpackHalf2x16SplitYOp::template(),
            UnpackSnorm2x16Op::template(),
            UnpackSnorm4x8Op::template(),
            UnpackUnorm2x16Op::template(),
            UnpackUnorm4x8Op::template(),
            UrhaddOp::template(),
            UrolOp::template(),
            UrorOp::template(),
            Usadd4x8Vc4Op::template(),
            UshrOp::template(),
            Ussub4x8Vc4Op::template(),
            UsubBorrowOp::template(),
            UsubSatOp::template(),
            Vec16Op::template(),
            Vec2Op::template(),
            Vec3Op::template(),
            Vec4Op::template(),
            Vec5Op::template(),
            Vec8Op::template(),
        ]
    }

    fn op_infos(&self) -> mlirformat::__Vec<mlirformat::OpInfo> {
        mlirformat::__vec![
            OpInfo { name: "nir.alignbyte_amd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.amul", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.andg_ir3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16all_fequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16all_fequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16all_fequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16all_fequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16all_fequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16all_fequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16all_iequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16all_iequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16all_iequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16all_iequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16all_iequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16all_iequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16any_fnequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16any_fnequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16any_fnequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16any_fnequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16any_fnequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16any_fnequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16any_inequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16any_inequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16any_inequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16any_inequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16any_inequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16any_inequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b16csel", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b2b1", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b2b16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b2b32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b2b8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b2f16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b2f32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b2f64", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b2i1", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b2i16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b2i32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b2i64", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b2i8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32all_fequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32all_fequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32all_fequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32all_fequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32all_fequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32all_fequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32all_iequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32all_iequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32all_iequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32all_iequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32all_iequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32all_iequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32any_fnequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32any_fnequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32any_fnequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32any_fnequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32any_fnequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32any_fnequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32any_inequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32any_inequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32any_inequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32any_inequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32any_inequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32any_inequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32csel", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b32fcsel_mdg", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8all_fequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8all_fequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8all_fequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8all_fequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8all_fequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8all_fequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8all_iequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8all_iequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8all_iequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8all_iequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8all_iequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8all_iequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8any_fnequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8any_fnequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8any_fnequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8any_fnequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8any_fnequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8any_fnequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8any_inequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8any_inequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8any_inequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8any_inequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8any_inequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8any_inequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.b8csel", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ball_fequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ball_fequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ball_fequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ball_fequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ball_fequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ball_fequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ball_iequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ball_iequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ball_iequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ball_iequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ball_iequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ball_iequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bany_fnequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bany_fnequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bany_fnequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bany_fnequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bany_fnequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bany_fnequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bany_inequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bany_inequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bany_inequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bany_inequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bany_inequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bany_inequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bcsel", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bf2f", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bfdot16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bfdot2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bfdot2_bfadd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bfdot3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bfdot4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bfdot5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bfdot8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bffma", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bfi", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bfm", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bfmul", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bit_count", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bitfield_insert", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bitfield_reverse", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bitfield_select", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bitnz", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bitnz16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bitnz32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bitnz8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bitz", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bitz16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bitz32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bitz8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.bounds_agx", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.byte_perm_amd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.cube_amd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.e4m3fn2f", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.e5m22f", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.extr_agx", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.extract_i16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.extract_i8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.extract_u16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.extract_u8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2bf", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2e4m3fn", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2e4m3fn_sat", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2e4m3fn_satfn", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2e5m2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2e5m2_sat", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2f16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2f16_rtne", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2f16_rtz", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2f32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2f64", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2fmp", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2i1", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2i16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2i32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2i64", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2i8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2imp", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2snorm_16_v3d", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2u1", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2u16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2u32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2u64", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2u8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2ump", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.f2unorm_16_v3d", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fabs", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fadd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fall_equal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fall_equal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fall_equal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fall_equal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fall_equal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fall_equal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fany_nequal16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fany_nequal2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fany_nequal3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fany_nequal4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fany_nequal5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fany_nequal8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fceil", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fclamp_pos", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fcos", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fcos_amd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fcos_mdg", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fcsel", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fcsel_ge", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fcsel_gt", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdiv", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdot16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdot16_replicated", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdot2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdot2_replicated", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdot3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdot3_replicated", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdot4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdot4_replicated", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdot5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdot5_replicated", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdot8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdot8_replicated", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdph", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fdph_replicated", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.feq", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.feq16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.feq32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.feq8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fequ", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fequ16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fequ32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fequ8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fexp2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ffloor", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ffma", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ffmaz", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ffract", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fge", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fge16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fge32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fge8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fgeu", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fgeu16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fgeu32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fgeu8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.find_lsb", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fisfinite", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fisfinite32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fisnormal", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.flog2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.flrp", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.flt", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.flt16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.flt32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.flt8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fltu", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fltu16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fltu32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fltu8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fmax", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fmax_agx", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fmin", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fmin_agx", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fmod", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fmul", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fmulz", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fneg", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fneo", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fneo16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fneo32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fneo8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fneu", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fneu16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fneu32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fneu8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ford", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ford16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ford32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ford8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fpow", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fquantize2f16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.frcp", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.frem", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.frexp_exp", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.frexp_sig", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fround_even", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.frsq", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fsat", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fsat_signed", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fsign", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fsin", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fsin_agx", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fsin_amd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fsin_mdg", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fsqrt", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fsub", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fsum2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fsum3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.fsum4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ftrunc", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.funord", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.funord16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.funord32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.funord8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.i2f16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.i2f32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.i2f64", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.i2fmp", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.i2i1", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.i2i16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.i2i32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.i2i64", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.i2i8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.i2imp", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.i32csel_ge", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.i32csel_gt", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.iabs", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.iadd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.iadd3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.iadd_sat", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.iand", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ibfe", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ibitfield_extract", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.icsel_eqz", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.idiv", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ieq", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ieq16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ieq32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ieq8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ifind_msb", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ifind_msb_rev", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ige", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ige16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ige32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ige8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ihadd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ilea_agx", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ilt", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ilt16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ilt32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ilt8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imad", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imad24_ir3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imadsh_mix16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imadshl_agx", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imax", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imin", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imod", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imsubshl_agx", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imul", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imul24", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imul24_relaxed", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imul_2x32_64", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imul_32x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.imul_high", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ine", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ine16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ine32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ine8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ineg", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.inot", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.insert_u16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.insert_u8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.interleave_agx", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ior", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.irem", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.irhadd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ishl", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ishr", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.isign", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.isub", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.isub_sat", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ixor", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ldexp", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ldexp16_pan", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.lea_nv", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.mov", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.mqsad_4x8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.msad_4x8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_2x16_to_snorm_2x8_v3d", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_2x16_to_unorm_10_2_v3d", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_2x16_to_unorm_2x10_v3d", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_2x16_to_unorm_2x8_v3d", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_2x32_to_2x16_v3d", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_32_2x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_32_2x16_split", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_32_4x8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_32_4x8_split", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_32_to_r11g11b10_v3d", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_4x16_to_4x8_v3d", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_64_2x32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_64_2x32_split", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_64_4x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_double_2x32_dxil", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_half_2x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_half_2x16_rtz_split", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_half_2x16_split", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_sint_2x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_snorm_2x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_snorm_4x8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_uint_2x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_uint_32_to_r10g10b10a2_v3d", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_unorm_2x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_unorm_4x8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_uvec2_to_uint", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.pack_uvec4_to_uint", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.prmt_nv", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.sdot_2x16_iadd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.sdot_2x16_iadd_sat", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.sdot_4x8_iadd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.sdot_4x8_iadd_sat", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.seq", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.sge", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.shfr", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.shlg_ir3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.shlm_ir3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.shrg_ir3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.shrm_ir3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.slt", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.sne", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.sudot_4x8_iadd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.sudot_4x8_iadd_sat", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.u2f16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.u2f32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.u2f64", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.u2fmp", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.u2u1", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.u2u16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.u2u32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.u2u64", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.u2u8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.uabs_isub", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.uabs_usub", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.uadd_carry", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.uadd_sat", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ubfe", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ubitfield_extract", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.uclz", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.udiv", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.udiv_aligned_4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.udot_2x16_uadd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.udot_2x16_uadd_sat", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.udot_4x8_uadd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.udot_4x8_uadd_sat", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ufind_msb", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ufind_msb_rev", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.uge", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.uge16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.uge32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.uge8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.uhadd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ulea_agx", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ult", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ult16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ult32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ult8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umad24", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umad24_relaxed", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umax", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umax_4x8_vc4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umin", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umin_4x8_vc4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umod", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umul24", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umul24_relaxed", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umul_2x32_64", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umul_32x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umul_high", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umul_low", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.umul_unorm_4x8_vc4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_32_2x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_32_2x16_split_x", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_32_2x16_split_y", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_32_4x8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_64_2x32", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_64_2x32_split_x", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_64_2x32_split_y", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_64_4x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_double_2x32_dxil", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_half_2x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_half_2x16_split_x", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_half_2x16_split_y", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_snorm_2x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_snorm_4x8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_unorm_2x16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.unpack_unorm_4x8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.urhadd", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.urol", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.uror", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.usadd_4x8_vc4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface, Trait::IsCommutative], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ushr", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.ussub_4x8_vc4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.usub_borrow", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.usub_sat", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.vec16", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.vec2", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.vec3", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.vec4", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.vec5", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
            OpInfo { name: "nir.vec8", traits: &[Trait::AlwaysSpeculatableImplTrait, Trait::ConditionallySpeculatable, Trait::MemoryEffectOpInterface], effects: Effects::Known(&[]), inherent: &["exact"] },
        ]
    }
}

impl NirDialect {
    /// Every opcode, sorted by name
    pub const OPCODES: &[NirOpcode<'_>] = &[
        NirOpcode { name: "nir.alignbyte_amd", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.amul", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.andg_ir3", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16all_fequal16", inputs: &[(16, NirType { base: NirBase::Float, bits: 0 }), (16, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16all_fequal2", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 }), (2, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16all_fequal3", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 }), (3, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16all_fequal4", inputs: &[(4, NirType { base: NirBase::Float, bits: 0 }), (4, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16all_fequal5", inputs: &[(5, NirType { base: NirBase::Float, bits: 0 }), (5, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16all_fequal8", inputs: &[(8, NirType { base: NirBase::Float, bits: 0 }), (8, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16all_iequal16", inputs: &[(16, NirType { base: NirBase::Int, bits: 0 }), (16, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16all_iequal2", inputs: &[(2, NirType { base: NirBase::Int, bits: 0 }), (2, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16all_iequal3", inputs: &[(3, NirType { base: NirBase::Int, bits: 0 }), (3, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16all_iequal4", inputs: &[(4, NirType { base: NirBase::Int, bits: 0 }), (4, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16all_iequal5", inputs: &[(5, NirType { base: NirBase::Int, bits: 0 }), (5, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16all_iequal8", inputs: &[(8, NirType { base: NirBase::Int, bits: 0 }), (8, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16any_fnequal16", inputs: &[(16, NirType { base: NirBase::Float, bits: 0 }), (16, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16any_fnequal2", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 }), (2, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16any_fnequal3", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 }), (3, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16any_fnequal4", inputs: &[(4, NirType { base: NirBase::Float, bits: 0 }), (4, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16any_fnequal5", inputs: &[(5, NirType { base: NirBase::Float, bits: 0 }), (5, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16any_fnequal8", inputs: &[(8, NirType { base: NirBase::Float, bits: 0 }), (8, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16any_inequal16", inputs: &[(16, NirType { base: NirBase::Int, bits: 0 }), (16, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16any_inequal2", inputs: &[(2, NirType { base: NirBase::Int, bits: 0 }), (2, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16any_inequal3", inputs: &[(3, NirType { base: NirBase::Int, bits: 0 }), (3, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16any_inequal4", inputs: &[(4, NirType { base: NirBase::Int, bits: 0 }), (4, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16any_inequal5", inputs: &[(5, NirType { base: NirBase::Int, bits: 0 }), (5, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16any_inequal8", inputs: &[(8, NirType { base: NirBase::Int, bits: 0 }), (8, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b16csel", inputs: &[(0, NirType { base: NirBase::Bool, bits: 16 }), (0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: true },
        NirOpcode { name: "nir.b2b1", inputs: &[(0, NirType { base: NirBase::Bool, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.b2b16", inputs: &[(0, NirType { base: NirBase::Bool, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.b2b32", inputs: &[(0, NirType { base: NirBase::Bool, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.b2b8", inputs: &[(0, NirType { base: NirBase::Bool, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.b2f16", inputs: &[(0, NirType { base: NirBase::Bool, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.b2f32", inputs: &[(0, NirType { base: NirBase::Bool, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.b2f64", inputs: &[(0, NirType { base: NirBase::Bool, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.b2i1", inputs: &[(0, NirType { base: NirBase::Bool, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.b2i16", inputs: &[(0, NirType { base: NirBase::Bool, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.b2i32", inputs: &[(0, NirType { base: NirBase::Bool, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.b2i64", inputs: &[(0, NirType { base: NirBase::Bool, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.b2i8", inputs: &[(0, NirType { base: NirBase::Bool, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.b32all_fequal16", inputs: &[(16, NirType { base: NirBase::Float, bits: 0 }), (16, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32all_fequal2", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 }), (2, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32all_fequal3", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 }), (3, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32all_fequal4", inputs: &[(4, NirType { base: NirBase::Float, bits: 0 }), (4, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32all_fequal5", inputs: &[(5, NirType { base: NirBase::Float, bits: 0 }), (5, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32all_fequal8", inputs: &[(8, NirType { base: NirBase::Float, bits: 0 }), (8, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32all_iequal16", inputs: &[(16, NirType { base: NirBase::Int, bits: 0 }), (16, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32all_iequal2", inputs: &[(2, NirType { base: NirBase::Int, bits: 0 }), (2, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32all_iequal3", inputs: &[(3, NirType { base: NirBase::Int, bits: 0 }), (3, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32all_iequal4", inputs: &[(4, NirType { base: NirBase::Int, bits: 0 }), (4, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32all_iequal5", inputs: &[(5, NirType { base: NirBase::Int, bits: 0 }), (5, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32all_iequal8", inputs: &[(8, NirType { base: NirBase::Int, bits: 0 }), (8, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32any_fnequal16", inputs: &[(16, NirType { base: NirBase::Float, bits: 0 }), (16, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32any_fnequal2", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 }), (2, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32any_fnequal3", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 }), (3, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32any_fnequal4", inputs: &[(4, NirType { base: NirBase::Float, bits: 0 }), (4, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32any_fnequal5", inputs: &[(5, NirType { base: NirBase::Float, bits: 0 }), (5, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32any_fnequal8", inputs: &[(8, NirType { base: NirBase::Float, bits: 0 }), (8, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32any_inequal16", inputs: &[(16, NirType { base: NirBase::Int, bits: 0 }), (16, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32any_inequal2", inputs: &[(2, NirType { base: NirBase::Int, bits: 0 }), (2, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32any_inequal3", inputs: &[(3, NirType { base: NirBase::Int, bits: 0 }), (3, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32any_inequal4", inputs: &[(4, NirType { base: NirBase::Int, bits: 0 }), (4, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32any_inequal5", inputs: &[(5, NirType { base: NirBase::Int, bits: 0 }), (5, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32any_inequal8", inputs: &[(8, NirType { base: NirBase::Int, bits: 0 }), (8, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b32csel", inputs: &[(0, NirType { base: NirBase::Bool, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: true },
        NirOpcode { name: "nir.b32fcsel_mdg", inputs: &[(0, NirType { base: NirBase::Bool, bits: 32 }), (0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: true },
        NirOpcode { name: "nir.b8all_fequal16", inputs: &[(16, NirType { base: NirBase::Float, bits: 0 }), (16, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8all_fequal2", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 }), (2, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8all_fequal3", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 }), (3, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8all_fequal4", inputs: &[(4, NirType { base: NirBase::Float, bits: 0 }), (4, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8all_fequal5", inputs: &[(5, NirType { base: NirBase::Float, bits: 0 }), (5, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8all_fequal8", inputs: &[(8, NirType { base: NirBase::Float, bits: 0 }), (8, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8all_iequal16", inputs: &[(16, NirType { base: NirBase::Int, bits: 0 }), (16, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8all_iequal2", inputs: &[(2, NirType { base: NirBase::Int, bits: 0 }), (2, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8all_iequal3", inputs: &[(3, NirType { base: NirBase::Int, bits: 0 }), (3, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8all_iequal4", inputs: &[(4, NirType { base: NirBase::Int, bits: 0 }), (4, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8all_iequal5", inputs: &[(5, NirType { base: NirBase::Int, bits: 0 }), (5, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8all_iequal8", inputs: &[(8, NirType { base: NirBase::Int, bits: 0 }), (8, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8any_fnequal16", inputs: &[(16, NirType { base: NirBase::Float, bits: 0 }), (16, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8any_fnequal2", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 }), (2, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8any_fnequal3", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 }), (3, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8any_fnequal4", inputs: &[(4, NirType { base: NirBase::Float, bits: 0 }), (4, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8any_fnequal5", inputs: &[(5, NirType { base: NirBase::Float, bits: 0 }), (5, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8any_fnequal8", inputs: &[(8, NirType { base: NirBase::Float, bits: 0 }), (8, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8any_inequal16", inputs: &[(16, NirType { base: NirBase::Int, bits: 0 }), (16, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8any_inequal2", inputs: &[(2, NirType { base: NirBase::Int, bits: 0 }), (2, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8any_inequal3", inputs: &[(3, NirType { base: NirBase::Int, bits: 0 }), (3, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8any_inequal4", inputs: &[(4, NirType { base: NirBase::Int, bits: 0 }), (4, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8any_inequal5", inputs: &[(5, NirType { base: NirBase::Int, bits: 0 }), (5, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8any_inequal8", inputs: &[(8, NirType { base: NirBase::Int, bits: 0 }), (8, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.b8csel", inputs: &[(0, NirType { base: NirBase::Bool, bits: 8 }), (0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: true },
        NirOpcode { name: "nir.ball_fequal16", inputs: &[(16, NirType { base: NirBase::Float, bits: 0 }), (16, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ball_fequal2", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 }), (2, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ball_fequal3", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 }), (3, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ball_fequal4", inputs: &[(4, NirType { base: NirBase::Float, bits: 0 }), (4, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ball_fequal5", inputs: &[(5, NirType { base: NirBase::Float, bits: 0 }), (5, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ball_fequal8", inputs: &[(8, NirType { base: NirBase::Float, bits: 0 }), (8, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ball_iequal16", inputs: &[(16, NirType { base: NirBase::Int, bits: 0 }), (16, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ball_iequal2", inputs: &[(2, NirType { base: NirBase::Int, bits: 0 }), (2, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ball_iequal3", inputs: &[(3, NirType { base: NirBase::Int, bits: 0 }), (3, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ball_iequal4", inputs: &[(4, NirType { base: NirBase::Int, bits: 0 }), (4, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ball_iequal5", inputs: &[(5, NirType { base: NirBase::Int, bits: 0 }), (5, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ball_iequal8", inputs: &[(8, NirType { base: NirBase::Int, bits: 0 }), (8, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bany_fnequal16", inputs: &[(16, NirType { base: NirBase::Float, bits: 0 }), (16, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bany_fnequal2", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 }), (2, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bany_fnequal3", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 }), (3, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bany_fnequal4", inputs: &[(4, NirType { base: NirBase::Float, bits: 0 }), (4, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bany_fnequal5", inputs: &[(5, NirType { base: NirBase::Float, bits: 0 }), (5, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bany_fnequal8", inputs: &[(8, NirType { base: NirBase::Float, bits: 0 }), (8, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bany_inequal16", inputs: &[(16, NirType { base: NirBase::Int, bits: 0 }), (16, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bany_inequal2", inputs: &[(2, NirType { base: NirBase::Int, bits: 0 }), (2, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bany_inequal3", inputs: &[(3, NirType { base: NirBase::Int, bits: 0 }), (3, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bany_inequal4", inputs: &[(4, NirType { base: NirBase::Int, bits: 0 }), (4, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bany_inequal5", inputs: &[(5, NirType { base: NirBase::Int, bits: 0 }), (5, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bany_inequal8", inputs: &[(8, NirType { base: NirBase::Int, bits: 0 }), (8, NirType { base: NirBase::Int, bits: 0 })], output: (1, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bcsel", inputs: &[(0, NirType { base: NirBase::Bool, bits: 1 }), (0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: true },
        NirOpcode { name: "nir.bf2f", inputs: &[(0, NirType { base: NirBase::Uint, bits: 16 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bfdot16", inputs: &[(16, NirType { base: NirBase::Uint, bits: 16 }), (16, NirType { base: NirBase::Uint, bits: 16 })], output: (1, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bfdot2", inputs: &[(2, NirType { base: NirBase::Uint, bits: 16 }), (2, NirType { base: NirBase::Uint, bits: 16 })], output: (1, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bfdot2_bfadd", inputs: &[(2, NirType { base: NirBase::Int, bits: 16 }), (2, NirType { base: NirBase::Int, bits: 16 }), (1, NirType { base: NirBase::Int, bits: 16 })], output: (1, NirType { base: NirBase::Int, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bfdot3", inputs: &[(3, NirType { base: NirBase::Uint, bits: 16 }), (3, NirType { base: NirBase::Uint, bits: 16 })], output: (1, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bfdot4", inputs: &[(4, NirType { base: NirBase::Uint, bits: 16 }), (4, NirType { base: NirBase::Uint, bits: 16 })], output: (1, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bfdot5", inputs: &[(5, NirType { base: NirBase::Uint, bits: 16 }), (5, NirType { base: NirBase::Uint, bits: 16 })], output: (1, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bfdot8", inputs: &[(8, NirType { base: NirBase::Uint, bits: 16 }), (8, NirType { base: NirBase::Uint, bits: 16 })], output: (1, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bffma", inputs: &[(0, NirType { base: NirBase::Uint, bits: 16 }), (0, NirType { base: NirBase::Uint, bits: 16 }), (0, NirType { base: NirBase::Uint, bits: 16 })], output: (0, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bfi", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bfm", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bfmul", inputs: &[(0, NirType { base: NirBase::Uint, bits: 16 }), (0, NirType { base: NirBase::Uint, bits: 16 })], output: (0, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.bit_count", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bitfield_insert", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bitfield_reverse", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bitfield_select", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bitnz", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bitnz16", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bitnz32", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bitnz8", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bitz", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bitz16", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bitz32", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bitz8", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.bounds_agx", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.byte_perm_amd", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.cube_amd", inputs: &[(3, NirType { base: NirBase::Float, bits: 32 })], output: (4, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.e4m3fn2f", inputs: &[(0, NirType { base: NirBase::Uint, bits: 8 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.e5m22f", inputs: &[(0, NirType { base: NirBase::Uint, bits: 8 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.extr_agx", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.extract_i16", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.extract_i8", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.extract_u16", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.extract_u8", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2bf", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2e4m3fn", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2e4m3fn_sat", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2e4m3fn_satfn", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2e5m2", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2e5m2_sat", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2f16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2f16_rtne", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2f16_rtz", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2f32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2f64", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2fmp", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Float, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2i1", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2i16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2i32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2i64", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2i8", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2imp", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2snorm_16_v3d", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2u1", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2u16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2u32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2u64", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2u8", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2ump", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.f2unorm_16_v3d", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fabs", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fadd", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fall_equal16", inputs: &[(16, NirType { base: NirBase::Float, bits: 32 }), (16, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fall_equal2", inputs: &[(2, NirType { base: NirBase::Float, bits: 32 }), (2, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fall_equal3", inputs: &[(3, NirType { base: NirBase::Float, bits: 32 }), (3, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fall_equal4", inputs: &[(4, NirType { base: NirBase::Float, bits: 32 }), (4, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fall_equal5", inputs: &[(5, NirType { base: NirBase::Float, bits: 32 }), (5, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fall_equal8", inputs: &[(8, NirType { base: NirBase::Float, bits: 32 }), (8, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fany_nequal16", inputs: &[(16, NirType { base: NirBase::Float, bits: 32 }), (16, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fany_nequal2", inputs: &[(2, NirType { base: NirBase::Float, bits: 32 }), (2, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fany_nequal3", inputs: &[(3, NirType { base: NirBase::Float, bits: 32 }), (3, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fany_nequal4", inputs: &[(4, NirType { base: NirBase::Float, bits: 32 }), (4, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fany_nequal5", inputs: &[(5, NirType { base: NirBase::Float, bits: 32 }), (5, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fany_nequal8", inputs: &[(8, NirType { base: NirBase::Float, bits: 32 }), (8, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fceil", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fclamp_pos", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fcos", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fcos_amd", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fcos_mdg", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fcsel", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 }), (0, NirType { base: NirBase::Float, bits: 32 }), (0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: true },
        NirOpcode { name: "nir.fcsel_ge", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 }), (0, NirType { base: NirBase::Float, bits: 32 }), (0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: true },
        NirOpcode { name: "nir.fcsel_gt", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 }), (0, NirType { base: NirBase::Float, bits: 32 }), (0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: true },
        NirOpcode { name: "nir.fdiv", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fdot16", inputs: &[(16, NirType { base: NirBase::Float, bits: 0 }), (16, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fdot16_replicated", inputs: &[(16, NirType { base: NirBase::Float, bits: 0 }), (16, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fdot2", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 }), (2, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fdot2_replicated", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 }), (2, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fdot3", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 }), (3, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fdot3_replicated", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 }), (3, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fdot4", inputs: &[(4, NirType { base: NirBase::Float, bits: 0 }), (4, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fdot4_replicated", inputs: &[(4, NirType { base: NirBase::Float, bits: 0 }), (4, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fdot5", inputs: &[(5, NirType { base: NirBase::Float, bits: 0 }), (5, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fdot5_replicated", inputs: &[(5, NirType { base: NirBase::Float, bits: 0 }), (5, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fdot8", inputs: &[(8, NirType { base: NirBase::Float, bits: 0 }), (8, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fdot8_replicated", inputs: &[(8, NirType { base: NirBase::Float, bits: 0 }), (8, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fdph", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 }), (4, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fdph_replicated", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 }), (4, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.feq", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.feq16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.feq32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.feq8", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fequ", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fequ16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fequ32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fequ8", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fexp2", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ffloor", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ffma", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ffmaz", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 }), (0, NirType { base: NirBase::Float, bits: 32 }), (0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ffract", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fge", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fge16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fge32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fge8", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fgeu", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fgeu16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fgeu32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fgeu8", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.find_lsb", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fisfinite", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fisfinite32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fisnormal", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.flog2", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.flrp", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.flt", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.flt16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.flt32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.flt8", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fltu", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fltu16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fltu32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fltu8", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fmax", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fmax_agx", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 }), (0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fmin", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fmin_agx", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 }), (0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fmod", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fmul", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fmulz", inputs: &[(0, NirType { base: NirBase::Float, bits: 32 }), (0, NirType { base: NirBase::Float, bits: 32 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fneg", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fneo", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fneo16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fneo32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fneo8", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fneu", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fneu16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fneu32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fneu8", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ford", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ford16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ford32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ford8", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.fpow", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fquantize2f16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.frcp", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.frem", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.frexp_exp", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.frexp_sig", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fround_even", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.frsq", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fsat", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fsat_signed", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fsign", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fsin", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fsin_agx", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fsin_amd", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fsin_mdg", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fsqrt", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fsub", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fsum2", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fsum3", inputs: &[(3, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.fsum4", inputs: &[(4, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ftrunc", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.funord", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.funord16", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.funord32", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.funord8", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.i2f16", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.i2f32", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.i2f64", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.i2fmp", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Float, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.i2i1", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.i2i16", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.i2i32", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.i2i64", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.i2i8", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.i2imp", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.i32csel_ge", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: true },
        NirOpcode { name: "nir.i32csel_gt", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: true },
        NirOpcode { name: "nir.iabs", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.iadd", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.iadd3", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.iadd_sat", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.iand", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ibfe", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ibitfield_extract", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.icsel_eqz", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: true },
        NirOpcode { name: "nir.idiv", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ieq", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ieq16", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ieq32", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ieq8", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ifind_msb", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ifind_msb_rev", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ige", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ige16", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ige32", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ige8", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ihadd", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ilea_agx", inputs: &[(0, NirType { base: NirBase::Uint, bits: 64 }), (0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ilt", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ilt16", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ilt32", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ilt8", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.imad", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.imad24_ir3", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.imadsh_mix16", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.imadshl_agx", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.imax", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.imin", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.imod", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.imsubshl_agx", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.imul", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.imul24", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.imul24_relaxed", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.imul_2x32_64", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 64 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.imul_32x16", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.imul_high", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ine", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ine16", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ine32", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ine8", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ineg", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.inot", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.insert_u16", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.insert_u8", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.interleave_agx", inputs: &[(0, NirType { base: NirBase::Uint, bits: 16 }), (0, NirType { base: NirBase::Uint, bits: 16 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ior", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.irem", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.irhadd", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ishl", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ishr", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.isign", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.isub", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.isub_sat", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ixor", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ldexp", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ldexp16_pan", inputs: &[(0, NirType { base: NirBase::Float, bits: 16 }), (0, NirType { base: NirBase::Int, bits: 16 })], output: (0, NirType { base: NirBase::Float, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.lea_nv", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.mov", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.mqsad_4x8", inputs: &[(1, NirType { base: NirBase::Uint, bits: 32 }), (2, NirType { base: NirBase::Uint, bits: 32 }), (4, NirType { base: NirBase::Uint, bits: 32 })], output: (4, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.msad_4x8", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_2x16_to_snorm_2x8_v3d", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_2x16_to_unorm_10_2_v3d", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_2x16_to_unorm_2x10_v3d", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_2x16_to_unorm_2x8_v3d", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_2x32_to_2x16_v3d", inputs: &[(1, NirType { base: NirBase::Uint, bits: 32 }), (1, NirType { base: NirBase::Uint, bits: 32 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_32_2x16", inputs: &[(2, NirType { base: NirBase::Uint, bits: 16 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_32_2x16_split", inputs: &[(0, NirType { base: NirBase::Uint, bits: 16 }), (0, NirType { base: NirBase::Uint, bits: 16 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_32_4x8", inputs: &[(4, NirType { base: NirBase::Uint, bits: 8 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_32_4x8_split", inputs: &[(0, NirType { base: NirBase::Uint, bits: 8 }), (0, NirType { base: NirBase::Uint, bits: 8 }), (0, NirType { base: NirBase::Uint, bits: 8 }), (0, NirType { base: NirBase::Uint, bits: 8 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_32_to_r11g11b10_v3d", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_4x16_to_4x8_v3d", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_64_2x32", inputs: &[(2, NirType { base: NirBase::Uint, bits: 32 })], output: (1, NirType { base: NirBase::Uint, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_64_2x32_split", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_64_4x16", inputs: &[(4, NirType { base: NirBase::Uint, bits: 16 })], output: (1, NirType { base: NirBase::Uint, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_double_2x32_dxil", inputs: &[(2, NirType { base: NirBase::Uint, bits: 32 })], output: (1, NirType { base: NirBase::Uint, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_half_2x16", inputs: &[(2, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_half_2x16_rtz_split", inputs: &[(1, NirType { base: NirBase::Float, bits: 32 }), (1, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_half_2x16_split", inputs: &[(1, NirType { base: NirBase::Float, bits: 32 }), (1, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_sint_2x16", inputs: &[(2, NirType { base: NirBase::Int, bits: 32 })], output: (1, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_snorm_2x16", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_snorm_4x8", inputs: &[(4, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_uint_2x16", inputs: &[(2, NirType { base: NirBase::Uint, bits: 32 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_uint_32_to_r10g10b10a2_v3d", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_unorm_2x16", inputs: &[(2, NirType { base: NirBase::Float, bits: 0 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_unorm_4x8", inputs: &[(4, NirType { base: NirBase::Float, bits: 32 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_uvec2_to_uint", inputs: &[(2, NirType { base: NirBase::Uint, bits: 32 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.pack_uvec4_to_uint", inputs: &[(4, NirType { base: NirBase::Uint, bits: 32 })], output: (1, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.prmt_nv", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.sdot_2x16_iadd", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.sdot_2x16_iadd_sat", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.sdot_4x8_iadd", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.sdot_4x8_iadd_sat", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.seq", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.sge", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.shfr", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.shlg_ir3", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.shlm_ir3", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.shrg_ir3", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.shrm_ir3", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.slt", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.sne", inputs: &[(0, NirType { base: NirBase::Float, bits: 0 }), (0, NirType { base: NirBase::Float, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.sudot_4x8_iadd", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.sudot_4x8_iadd_sat", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.u2f16", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.u2f32", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.u2f64", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Float, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.u2fmp", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Float, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.u2u1", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.u2u16", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.u2u32", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.u2u64", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.u2u8", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.uabs_isub", inputs: &[(0, NirType { base: NirBase::Int, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.uabs_usub", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.uadd_carry", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.uadd_sat", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ubfe", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ubitfield_extract", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.uclz", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.udiv", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.udiv_aligned_4", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.udot_2x16_uadd", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.udot_2x16_uadd_sat", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.udot_4x8_uadd", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.udot_4x8_uadd_sat", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ufind_msb", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ufind_msb_rev", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.uge", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.uge16", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.uge32", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.uge8", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.uhadd", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ulea_agx", inputs: &[(0, NirType { base: NirBase::Uint, bits: 64 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 64 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ult", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 1 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ult16", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ult32", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ult8", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Bool, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.umad24", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.umad24_relaxed", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.umax", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.umax_4x8_vc4", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.umin", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.umin_4x8_vc4", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.umod", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.umul24", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.umul24_relaxed", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.umul_2x32_64", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 64 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.umul_32x16", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.umul_high", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.umul_low", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.umul_unorm_4x8_vc4", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.unpack_32_2x16", inputs: &[(1, NirType { base: NirBase::Uint, bits: 32 })], output: (2, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_32_2x16_split_x", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_32_2x16_split_y", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_32_4x8", inputs: &[(1, NirType { base: NirBase::Uint, bits: 32 })], output: (4, NirType { base: NirBase::Uint, bits: 8 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_64_2x32", inputs: &[(1, NirType { base: NirBase::Uint, bits: 64 })], output: (2, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_64_2x32_split_x", inputs: &[(0, NirType { base: NirBase::Uint, bits: 64 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_64_2x32_split_y", inputs: &[(0, NirType { base: NirBase::Uint, bits: 64 })], output: (0, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_64_4x16", inputs: &[(1, NirType { base: NirBase::Uint, bits: 64 })], output: (4, NirType { base: NirBase::Uint, bits: 16 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_double_2x32_dxil", inputs: &[(1, NirType { base: NirBase::Uint, bits: 64 })], output: (2, NirType { base: NirBase::Uint, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_half_2x16", inputs: &[(1, NirType { base: NirBase::Uint, bits: 32 })], output: (2, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_half_2x16_split_x", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_half_2x16_split_y", inputs: &[(0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_snorm_2x16", inputs: &[(1, NirType { base: NirBase::Uint, bits: 32 })], output: (2, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_snorm_4x8", inputs: &[(1, NirType { base: NirBase::Uint, bits: 32 })], output: (4, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_unorm_2x16", inputs: &[(1, NirType { base: NirBase::Uint, bits: 32 })], output: (2, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.unpack_unorm_4x8", inputs: &[(1, NirType { base: NirBase::Uint, bits: 32 })], output: (4, NirType { base: NirBase::Float, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.urhadd", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.urol", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.uror", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.usadd_4x8_vc4", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: true, two_src_commutative: true, selection: false },
        NirOpcode { name: "nir.ushr", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 32 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.ussub_4x8_vc4", inputs: &[(0, NirType { base: NirBase::Int, bits: 32 }), (0, NirType { base: NirBase::Int, bits: 32 })], output: (0, NirType { base: NirBase::Int, bits: 32 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.usub_borrow", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.usub_sat", inputs: &[(0, NirType { base: NirBase::Uint, bits: 0 }), (0, NirType { base: NirBase::Uint, bits: 0 })], output: (0, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.vec16", inputs: &[(1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 })], output: (16, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.vec2", inputs: &[(1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 })], output: (2, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.vec3", inputs: &[(1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 })], output: (3, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.vec4", inputs: &[(1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 })], output: (4, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.vec5", inputs: &[(1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 })], output: (5, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
        NirOpcode { name: "nir.vec8", inputs: &[(1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 }), (1, NirType { base: NirBase::Uint, bits: 0 })], output: (8, NirType { base: NirBase::Uint, bits: 0 }), commutative: false, associative: false, two_src_commutative: false, selection: false },
    ];

    pub fn opcode(name: &str) -> Option<&NirOpcode<'_>> {
        NirDialect::OPCODES.binary_search_by(|o| o.name.cmp(name)).ok().map(|i| &NirDialect::OPCODES[i])
    }
}
