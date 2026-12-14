//! arm SME 部分的约束（上游 `ArmSME.td` / `ArmSMEOps.td`）：类型约束 `SMETile` / `SVEVector` / `SVEPredicate`，以及各 op 的
//! `TypesMatchWith` / `PredOpTrait`（报错 "failed to verify that <说明>"，同上游）。

#![allow(non_camel_case_types)]

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, Dim, IntoStatic, OpId, Shaped, ShapedKind, Type, ValueId};

use crate::{Constraint, SsaCfg, TypeConstraint};

/// 一维或二维、各维都可伸缩的 vector：（各维基数，元素类型）
fn scalable<'t, 'a>(ty: &'t Type<'a>) -> Option<(alloc::vec::Vec<i64>, &'t Type<'a>)> {
    let s = ty.shaped().filter(|s| s.kind == ShapedKind::Vector)?;
    let dims = s.shape.as_ref()?.iter().map(|d| if let Dim::Scalable(n) = d { Some(*n) } else { None }).collect::<Option<_>>()?;
    Some((dims, &s.elem))
}

/// 元素类型的位宽（整数、浮点）
fn bits(t: &Type<'_>) -> Option<u32> {
    t.bit_width()
}

/// SVE / SME 允许的元素类型：i8 / i16 / i32 / i64 / i128 / f16 / bf16 / f32 / f64
fn sve_elem(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { width: 8 | 16 | 32 | 64 | 128, signedness: mlircontext::Signedness::Signless }) || matches!(t, Type::Float(k) if matches!(k, mlircontext::FloatKind::F16 | mlircontext::FloatKind::BF16 | mlircontext::FloatKind::F32 | mlircontext::FloatKind::F64))
}

/// `SMETile`：`vector<[N]x[N]xT>`，N × 位宽 = 128（i8 16、i16 / f16 / bf16 8、i32 / f32 4、i64 / f64 2、i128 1）
pub struct SMETile;

impl TypeConstraint for SMETile {
    fn holds(ty: &Type<'_>) -> bool {
        scalable(ty).is_some_and(|(d, e)| d.len() == 2 && d[0] == d[1] && sve_elem(e) && bits(e).is_some_and(|b| i64::from(b) * d[0] == 128))
    }

    fn summary() -> String {
        String::from("a vector type that fits into a SME tile")
    }
}

/// `SVEVector`：一维可伸缩 vector，基数是 16 / 8 / 4 / 2 / 1 之一，元素是 SVE 的元素类型
pub struct SVEVector;

impl TypeConstraint for SVEVector {
    fn holds(ty: &Type<'_>) -> bool {
        scalable(ty).is_some_and(|(d, e)| d.len() == 1 && matches!(d[0], 16 | 8 | 4 | 2 | 1) && sve_elem(e))
    }

    fn summary() -> String {
        String::from("a vector type that matches the size of a SVE vector")
    }
}

/// `SVEPredicate`（ArmSME.td 的那个）：一维可伸缩的 i1 vector，基数是 16 / 8 / 4 / 2 / 1 之一
pub struct SVEPredicate;

impl TypeConstraint for SVEPredicate {
    fn holds(ty: &Type<'_>) -> bool {
        scalable(ty).is_some_and(|(d, e)| d.len() == 1 && matches!(d[0], 16 | 8 | 4 | 2 | 1) && *e == Type::I1)
    }

    fn summary() -> String {
        String::from("a vector type that matches the size of a SVE predicate")
    }
}

/// 宽化外积的输入：一维可伸缩、基数 `n`、元素满足 `elem` 的 vector（上游 `ScalableVectorOfRankAndLengthAndType<[1], [n], [..]>`，
/// summary 照上游的拼法：" of ranks 1" 紧接 "scalable vector of .. values"，再接 " of length n"）
fn sve_in(ty: &Type<'_>, n: i64, elem: impl Fn(&Type<'_>) -> bool) -> bool {
    scalable(ty).is_some_and(|(d, e)| d == [n] && elem(e))
}

/// `ScalableVectorOfRankAndLengthAndType<[1], [8], [F16, BF16]>`
pub struct SveF16BF16x8;

impl TypeConstraint for SveF16BF16x8 {
    fn holds(ty: &Type<'_>) -> bool {
        sve_in(ty, 8, |e| matches!(e, Type::Float(mlircontext::FloatKind::F16 | mlircontext::FloatKind::BF16)))
    }

    fn summary() -> String {
        String::from(" of ranks 1scalable vector of 16-bit float or bfloat16 type values of length 8")
    }
}

/// `ScalableVectorOfRankAndLengthAndType<[1], [8], [I16]>`
pub struct SveI16x8;

impl TypeConstraint for SveI16x8 {
    fn holds(ty: &Type<'_>) -> bool {
        sve_in(ty, 8, |e| *e == Type::int(16))
    }

    fn summary() -> String {
        String::from(" of ranks 1scalable vector of 16-bit signless integer values of length 8")
    }
}

/// `ScalableVectorOfRankAndLengthAndType<[1], [16], [I8]>`
pub struct SveI8x16;

impl TypeConstraint for SveI8x16 {
    fn holds(ty: &Type<'_>) -> bool {
        sve_in(ty, 16, |e| *e == Type::int(8))
    }

    fn summary() -> String {
        String::from(" of ranks 1scalable vector of 8-bit signless integer values of length 16")
    }
}

/// `SMETileType<elem, [n, n], "vector<[n]x[n]xT>">`：summary 是描述接 " of <元素> values"
fn tile_of(ty: &Type<'_>, n: i64, elem: &Type<'_>) -> bool {
    scalable(ty).is_some_and(|(d, e)| d == [n, n] && e == elem)
}

/// `nxnxv4f32`
pub struct Tile4xF32;

impl TypeConstraint for Tile4xF32 {
    fn holds(ty: &Type<'_>) -> bool {
        tile_of(ty, 4, &Type::Float(mlircontext::FloatKind::F32))
    }

    fn summary() -> String {
        String::from("vector<[4]x[4]xf32> of 32-bit float values")
    }
}

/// `nxnxv4i32`
pub struct Tile4xI32;

impl TypeConstraint for Tile4xI32 {
    fn holds(ty: &Type<'_>) -> bool {
        tile_of(ty, 4, &Type::int(32))
    }

    fn summary() -> String {
        String::from("vector<[4]x[4]xi32> of 32-bit signless integer values")
    }
}

/// `nxnxv2i64`
pub struct Tile2xI64;

impl TypeConstraint for Tile2xI64 {
    fn holds(ty: &Type<'_>) -> bool {
        tile_of(ty, 2, &Type::int(64))
    }

    fn summary() -> String {
        String::from("vector<[2]x[2]xi64> of 64-bit signless integer values")
    }
}

fn fail(what: &str) -> Result<(), String> {
    Err(format!("failed to verify that {what}"))
}

/// `vec` 的类型换成 i1 元素
fn with_i1(ty: &Type<'_>) -> Option<Type<'static>> {
    let s = ty.shaped()?;
    Some(Type::Shaped(alloc::boxed::Box::new(Shaped { kind: s.kind, shape: s.shape.clone(), elem: alloc::boxed::Box::new(Type::I1), extras: alloc::vec::Vec::new() })))
}

/// `HasMatchingMaskTypeConstraint<vector, mask>`：有掩码时，它是 `vector` 的形状换成 i1 元素
fn mask_matches(ssa: &SsaCfg<'_>, vector: &Type<'_>, mask: Option<&ValueId>, names: (&str, &str)) -> Result<(), String> {
    let Some(m) = mask else { return Ok(()) };
    if with_i1(vector).as_ref() == Some(ssa.value(*m).ty()) {
        return Ok(());
    }
    fail(&format!("{} has i1 element type and same shape as {}", names.1, names.0))
}

/// `outerproduct` 与宽化外积：`lhsMask` / `rhsMask` 同形状、同时有无（两条 `HasMatchingMaskTypeConstraint` 与一条 `PredOpTrait`）
pub struct OuterProductMasks;

impl Constraint<(&ValueId, &ValueId, &Option<ValueId>, &Option<ValueId>)> for OuterProductMasks {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (lhs, rhs, lm, rm): (&ValueId, &ValueId, &Option<ValueId>, &Option<ValueId>)) -> Result<(), String> {
        mask_matches(ssa, ssa.value(*lhs).ty(), lm.as_ref(), ("lhs", "lhsMask"))?;
        mask_matches(ssa, ssa.value(*rhs).ty(), rm.as_ref(), ("rhs", "rhsMask"))?;
        if lm.is_some() != rm.is_some() {
            return fail("both `lhsMask` and `rhsMask` should be provided or neither");
        }
        Ok(())
    }
}

/// `OuterProductResultTileTypeConstraint`：结果与累加器是 `vector<[n]x[n]xT>`（`lhs` 的基数 n、元素 T）。说明文字照上游（字段名与 "type" 之间没有空格）
pub struct OuterProductTile;

impl Constraint<(&ValueId, &Option<ValueId>, &Type<'static>)> for OuterProductTile {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (lhs, acc, result): (&ValueId, &Option<ValueId>, &Type<'static>)) -> Result<(), String> {
        let Some((d, e)) = scalable(ssa.value(*lhs).ty()) else { return Ok(()) };
        let Some(&n) = d.first() else { return Ok(()) };
        let want = Type::vector(&[n, n], &[true, true], e.clone()).into_static();
        if *result != want {
            return fail("resulttype is derived from `lhs` and `rhs`");
        }
        if acc.is_some_and(|a| *ssa.value(a).ty() != want) {
            return fail("acctype is derived from `lhs` and `rhs`");
        }
        Ok(())
    }
}

/// 宽化外积：累加器类型同结果；结果元素位宽 = 输入元素位宽 × `n`
fn widening(ssa: &SsaCfg<'_>, lhs: &ValueId, acc: &Option<ValueId>, result: &Type<'static>, n: u32) -> Result<(), String> {
    if acc.is_some_and(|a| ssa.value(a).ty() != result) {
        return fail("`result` and `acc` have the same type");
    }
    let (Some(tb), Some(ib)) = (bits(result.element_type()), bits(ssa.value(*lhs).ty().element_type())) else { return Ok(()) };
    if tb != ib * n {
        return fail(&format!("tile element size equals input element size * {n}"));
    }
    Ok(())
}

/// 2way 宽化外积（`OuterProduct2Way`）
pub struct Widening2Way;

impl Constraint<(&ValueId, &Option<ValueId>, &Type<'static>)> for Widening2Way {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (lhs, acc, result): (&ValueId, &Option<ValueId>, &Type<'static>)) -> Result<(), String> {
        widening(ssa, lhs, acc, result, 2)
    }
}

/// 4way 宽化外积（`OuterProduct4Way`）
pub struct Widening4Way;

impl Constraint<(&ValueId, &Option<ValueId>, &Type<'static>)> for Widening4Way {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (lhs, acc, result): (&ValueId, &Option<ValueId>, &Type<'static>)) -> Result<(), String> {
        widening(ssa, lhs, acc, result, 4)
    }
}

/// `tile_load`：填充值类型是结果的元素类型、掩码同形状、填充值与掩码同时有无
pub struct TileLoad;

impl Constraint<(&Option<ValueId>, &Option<ValueId>, &Type<'static>)> for TileLoad {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (padding, mask, result): (&Option<ValueId>, &Option<ValueId>, &Type<'static>)) -> Result<(), String> {
        if padding.is_some_and(|p| ssa.value(p).ty() != result.element_type()) {
            return fail("padding type matches element type of result");
        }
        mask_matches(ssa, result, mask.as_ref(), ("result", "mask"))?;
        if padding.is_some() != mask.is_some() {
            return fail("both `padding` and `mask` should be provided or neither");
        }
        Ok(())
    }
}

/// `tile_store`：掩码同要存的 tile 的形状
pub struct TileStore;

impl Constraint<(&ValueId, &Option<ValueId>)> for TileStore {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (value, mask): (&ValueId, &Option<ValueId>)) -> Result<(), String> {
        mask_matches(ssa, ssa.value(*value).ty(), mask.as_ref(), ("valueToStore", "mask"))
    }
}

/// tile 去掉第 0 维（一个切片），元素换成 `elem`（`None` 为原元素）
fn slice_of(tile: &Type<'_>, elem: Option<Type<'static>>) -> Option<Type<'static>> {
    let (d, e) = scalable(tile)?;
    let rest: alloc::vec::Vec<i64> = d.get(1..)?.to_vec();
    let scal = alloc::vec![true; rest.len()];
    Some(Type::vector(&rest, &scal, elem.unwrap_or_else(|| e.clone().into_static())).into_static())
}

/// `TileSliceMaskConstraint<tile, "mask">`：掩码是 tile 的一个切片换成 i1 元素；`name` 是说明里 tile 的名字
fn tile_slice_mask(ssa: &SsaCfg<'_>, tile: &ValueId, mask: &ValueId, name: &str) -> Result<(), String> {
    if slice_of(ssa.value(*tile).ty(), Some(Type::I1)).as_ref() == Some(ssa.value(*mask).ty()) {
        return Ok(());
    }
    fail(&format!("`mask` has i1 element type and the shape is a slice of `{name}`"))
}

/// `load_tile_slice` 的 `TileSliceMaskConstraint<"result", "mask">`（结果与 tile 同类型）
pub struct LoadSliceMask;

impl Constraint<(&ValueId, &ValueId)> for LoadSliceMask {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (tile, mask): (&ValueId, &ValueId)) -> Result<(), String> {
        tile_slice_mask(ssa, tile, mask, "result")
    }
}

/// `store_tile_slice` 的 `TileSliceMaskConstraint<"tile", "mask">`
pub struct StoreSliceMask;

impl Constraint<(&ValueId, &ValueId)> for StoreSliceMask {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (tile, mask): (&ValueId, &ValueId)) -> Result<(), String> {
        tile_slice_mask(ssa, tile, mask, "tile")
    }
}

/// `insert_tile_slice`：`vector` 的类型是 tile 的一个切片
pub struct InsertSlice;

impl Constraint<(&ValueId, &ValueId)> for InsertSlice {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (tile, vector): (&ValueId, &ValueId)) -> Result<(), String> {
        if slice_of(ssa.value(*tile).ty(), None).as_ref() == Some(ssa.value(*vector).ty()) {
            return Ok(());
        }
        fail("type of 'vector' matches type of 'tile' slice")
    }
}

/// `extract_tile_slice`：结果类型是 tile 的一个切片
pub struct ExtractSlice;

impl Constraint<(&ValueId, &Type<'static>)> for ExtractSlice {
    fn check(_: &Context, ssa: &SsaCfg<'_>, _: OpId, (tile, result): (&ValueId, &Type<'static>)) -> Result<(), String> {
        if slice_of(ssa.value(*tile).ty(), None).as_ref() == Some(result) {
            return Ok(());
        }
        fail("type of 'result' matches type of 'tile' slice")
    }
}
