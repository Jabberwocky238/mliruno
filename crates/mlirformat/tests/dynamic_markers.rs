//! 动态值与静态数组成对的 op：动态标记的个数与动态值的个数对不上时校验要报错（不拦的话 pass 按标记取值会越界）
use functable::MultiThreadExecutor;
use mlircontext::{Context, StaticSingleAssignment};
use mlirformat::Dialects;
use mlirformat::dialects::{affine, builtin, func, linalg, memref, scf, shard, tensor, vector};

/// 解析 `body`（通用格式，放在带 `%i: index, %n: i64` 等参数的函数里）并校验整个模块
fn verify(body: &str) -> Result<(), String> {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(affine::AffineDialect::all());
    d.add(linalg::LinalgDialect::all());
    d.add(memref::MemrefDialect::all());
    d.add(scf::ScfDialect::all());
    d.add(shard::ShardDialect::all());
    d.add(tensor::TensorDialect::all());
    d.add(vector::VectorDialect::all());
    let (mut ctx, exec) = (Context::new(), MultiThreadExecutor::default());
    d.declare(&mut ctx);
    let src = format!(
        "shard.grid @g(shape = 4)\nfunc.func @f(%i: index, %n: i64, %x: f32, %v: vector<4xf32>, %t: tensor<4xf32>, %s: tensor<16x16xf32>, %p: tensor<?x16x?xf32>, %m: memref<8x8xf32>, %h: memref<8xf32>) {{\n{body}\nreturn\n}}"
    );
    let mut cfg = d.parse((&exec, &ctx), &src).unwrap_or_else(|e| panic!("{body}\nparse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let tops: Vec<_> = ssa.block(ssa.cfg().top()).ops().collect();
    tops.into_iter().try_for_each(|top| d.verify((&exec, &ctx), &ssa, top)).map_err(|(o, m)| m.line(ssa.op(o).name()))
}

/// `body` 里的 `DYN` 是动态标记。照写合法；标记换成常量 `fixed` 后多出一个动态值，应报 `want`
fn case(body: &str, fixed: &str, want: &str) {
    assert_eq!(verify(&body.replace("DYN", "-9223372036854775808")), Ok(()), "{body}");
    rejects(&body.replace("DYN", fixed), want);
}

fn rejects(body: &str, want: &str) {
    match verify(body) {
        Err(m) => assert!(m.contains(want), "报错 {m:?} 不含 {want:?}\n{body}"),
        Ok(()) => panic!("应报错：{want}\n{body}"),
    }
}

const MISMATCH: &str = "mismatch between dynamic and static";

#[test]
fn extra_dynamic_values_are_rejected() {
    case(r#"%0:2 = "affine.delinearize_index"(%i, %i) <{static_basis = array<i64: DYN, 4>}> : (index, index) -> (index, index)"#, "8", MISMATCH);
    case(r#"%0 = "affine.linearize_index"(%i, %i, %i) <{operandSegmentSizes = array<i32: 2, 1>, static_basis = array<i64: DYN, 4>}> : (index, index, index) -> index"#, "8", MISMATCH);
    case(r#"%0 = "linalg.pack"(%s, %p, %i) <{inner_dims_pos = array<i64: 0>, operandSegmentSizes = array<i32: 1, 1, 0, 1>, static_inner_tiles = array<i64: DYN>}> : (tensor<16x16xf32>, tensor<?x16x?xf32>, index) -> tensor<?x16x?xf32>"#, "8", MISMATCH);
    case(r#"%0 = "vector.insert"(%x, %v, %i) <{static_position = array<i64: DYN>}> : (f32, vector<4xf32>, index) -> vector<4xf32>"#, "1", MISMATCH);
    case(r#"%0 = "shard.sharding"(%n) <{grid = @g, operandSegmentSizes = array<i32: 0, 1>, split_axes = [[0]], static_halo_sizes = array<i64: DYN, 1>}> : (i64) -> !shard.sharding"#, "1", MISMATCH);
    case(r#"%0 = "shard.sharding"(%n) <{grid = @g, operandSegmentSizes = array<i32: 1, 0>, split_axes = [[0]], static_sharded_dims_offsets = array<i64: 0, DYN>}> : (i64) -> !shard.sharding"#, "1", MISMATCH);
    case(r#"%0 = "shard.update_halo"(%h, %n) <{grid = @g, split_axes = [[0]], static_halo_sizes = array<i64: DYN, 1>}> : (memref<8xf32>, i64) -> memref<8xf32>"#, "1", MISMATCH);
    case(r#""scf.forall"(%i) <{operandSegmentSizes = array<i32: 0, 1, 0, 0>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: DYN>}> ({ ^bb0(%a: index): "scf.forall.in_parallel"() ({ ^bb0: }) : () -> () }) : (index) -> ()"#, "8", MISMATCH);
}

/// 有标记、没有动态值：`tensor.pad`、`vector.insert`、`shard.sharding` 的规范化规则遇到它会崩，要靠校验拦住
#[test]
fn missing_dynamic_values_are_rejected() {
    let less = |body: &str| rejects(&body.replace("DYN", "-9223372036854775808"), MISMATCH);
    for (low, high) in [("DYN", "0"), ("0", "DYN")] {
        less(&format!(r#"%0 = "tensor.pad"(%t) <{{operandSegmentSizes = array<i32: 1, 0, 0>, static_low = array<i64: {low}>, static_high = array<i64: {high}>}}> ({{ ^bb0(%a: index): "tensor.yield"(%x) : (f32) -> () }}) : (tensor<4xf32>) -> tensor<?xf32>"#));
    }
    less(r#"%0 = "vector.insert"(%x, %v) <{static_position = array<i64: DYN>}> : (f32, vector<4xf32>) -> vector<4xf32>"#);
    less(r#"%0 = "shard.sharding"() <{grid = @g, operandSegmentSizes = array<i32: 0, 0>, split_axes = [[0]], static_halo_sizes = array<i64: DYN, 1>}> : () -> !shard.sharding"#);
    less(r#"%0 = "linalg.unpack"(%p, %s) <{inner_dims_pos = array<i64: 0>, static_inner_tiles = array<i64: DYN>}> {operandSegmentSizes = array<i32: 1, 1, 0, 0>} : (tensor<?x16x?xf32>, tensor<16x16xf32>) -> tensor<16x16xf32>"#);
    // subview 由 `OffsetSizeStride` 查，报错文字不同
    rejects(
        r#"%0 = "memref.subview"(%m, %i) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>, static_offsets = array<i64: -9223372036854775808, 0>, static_sizes = array<i64: -9223372036854775808, 4>, static_strides = array<i64: 1, 1>}> : (memref<8x8xf32>, index) -> memref<?x4xf32, strided<[8, 1], offset: ?>>"#,
        "expected the number of 'sizes' to match the number of dynamic entries in 'static_sizes' (0 vs 1)",
    );
}
