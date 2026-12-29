//! gpu 的类型、属性经 `#[mlir::ty]`、`#[mlir::attr]` 读写：参数逐个存、写法读得回，写错的报错。

use alloc::string::ToString;
use alloc::vec;

use mlircontext::{AttrData, AttrTrait, Context, Ty, TypeData, TypeTrait};

use super::{AddressSpace, AsyncToken, Dimension, GPUMappingMask, GPUMemorySpaceMapping, GPUThreadMapping, MappingId, MmaMatrix, Object, ParallelLoopDimMapping, Processor, SelectObject};
use crate::{AffineMap, Cursor, Dialects, Printer, dialect};

fn context() -> Context {
    let (mut ds, mut ctx) = (Dialects::new(), Context::new());
    ds.add(dialect!(Gpu));
    ds.declare(&mut ctx);
    ctx
}

/// 读得回：两种外壳、`struct(params)`、可选组、手写的写法
#[test]
fn text_round_trips() {
    let ctx = context();
    for t in [
        "#gpu<dim x>",
        "#gpu.address_space<global>",
        "#gpu.block<linear_dim_3>",
        "#gpu.mask<753>",
        "#gpu.memory_space<workgroup>",
        "#gpu.loop_dim_map<processor = thread_y, map = (d0) -> (d0), bound = (d0) -> (d0 + 1)>",
        "#gpu.select_object",
        "#gpu.select_object<1 : i8>",
        "#gpu.object<#nvvm.target, \"BLOB\">",
        "#gpu.object<#nvvm.target, properties = {section = \"s\"}, assembly = \"a\\0A\">",
    ] {
        let a = Cursor::parse_attr(&ctx, t).unwrap_or_else(|e| panic!("`{t}`：{e}"));
        assert_eq!(Printer::attr_text(&ctx, a), t);
    }
    for t in ["!gpu.async.token", "!gpu.sparse.spmat_handle", "!gpu.mma_matrix<16x8xf32, \"COp\">"] {
        let ty = Cursor::parse_type(&ctx, t).unwrap_or_else(|e| panic!("`{t}`：{e}"));
        assert_eq!(Printer::type_text(&ctx, ty), t);
    }
}

/// 参数逐个存，不存原文；结构体与句柄互转，写法不同内容相同的是同一个
#[test]
fn params_are_structured() {
    let ctx = context();
    let m = MmaMatrix { shape: vec![16, 8], elem: Ty::F32, operand: "COp".to_string() };
    let t = m.ty(&ctx);
    assert_eq!(MmaMatrix::of(t, &ctx), Some(m));
    let TypeData::Extended { params, .. } = ctx.ty_data(t) else { panic!("不是方言类型") };
    assert_eq!((params.len(), ctx.attr_data(params[1])), (3, &AttrData::Type(Ty::F32)));
    assert_eq!(Cursor::parse_type(&ctx, "!gpu.mma_matrix< 16x8xf32 ,\"COp\">"), Ok(t));

    let parse = |s| Cursor::parse_attr(&ctx, s).unwrap();
    assert_eq!(parse("#gpu<dim y>"), Dimension::y.attr(&ctx));
    assert_eq!(GPUMemorySpaceMapping::of(parse("#gpu.memory_space<private>"), &ctx), Some(GPUMemorySpaceMapping { address_space: AddressSpace::private }));
    // `struct(params)` 的次序任意，打印按字段次序
    let map = ParallelLoopDimMapping { processor: Processor::block_x, map: AffineMap::identity(1), bound: AffineMap::identity(1) };
    assert_eq!(parse("#gpu.loop_dim_map<bound = (i) -> (i), processor = block_x, map = (d0) -> (d0)>"), map.attr(&ctx));
    // 没写的与写了的分得开
    assert_eq!(SelectObject::of(parse("#gpu.select_object"), &ctx), Some(SelectObject { target: None }));
    assert_eq!(Object::of(parse("#gpu.object<#nvvm.target, \"x\">"), &ctx).unwrap().properties, None);
}

/// 不是它的取不出；带类型的、没登记的方言也不算
#[test]
fn others_are_none() {
    let ctx = context();
    let a = GPUThreadMapping { id: MappingId::x }.attr(&ctx);
    assert!(GPUMappingMask::of(a, &ctx).is_none() && Dimension::of(a, &ctx).is_none() && GPUThreadMapping::of(a, &ctx).is_some());
    assert!(MmaMatrix::of(AsyncToken.ty(&ctx), &ctx).is_none() && AsyncToken::of(Ty::I32, &ctx).is_none());
    // 没登记过的照存原文，写法不变
    let bare = Context::new();
    let t = Cursor::parse_type(&bare, "!gpu.mma_matrix<16x8xf32, \"COp\">").unwrap();
    assert_eq!((MmaMatrix::of(t, &bare), Printer::type_text(&bare, t).as_str()), (None, "!gpu.mma_matrix<16x8xf32, \"COp\">"));
}

/// 写错的报错，不当原文收下
#[test]
fn malformed_is_an_error() {
    let ctx = context();
    for (t, want) in [
        ("#gpu<dim w>", "`w` is not a case"),
        ("#gpu.address_space<global, x>", "expected '>'"),
        ("#gpu.block", "expected '<'"),
        ("#gpu.loop_dim_map<processor = block_x, map = (d0) -> (d0)>", "missing parameter `bound`"),
        ("#gpu.loop_dim_map<processor = block_x, processor = block_x>", "duplicate parameter `processor`"),
        ("#gpu.loop_dim_map<size = 1>", "unknown parameter `size`"),
        ("#gpu.object<#nvvm.target, 1>", "expected"),
        ("#gpu<dim x y>", "unexpected `y`"),
    ] {
        let e = Cursor::parse_attr(&ctx, t).expect_err(t).to_string();
        assert!(e.contains(want), "`{t}`：{e}");
    }
    assert!(Cursor::parse_type(&ctx, "!gpu.async.token<1>").is_err() && Cursor::parse_type(&ctx, "!gpu.mma_matrix<16xf32>").is_err());
}
