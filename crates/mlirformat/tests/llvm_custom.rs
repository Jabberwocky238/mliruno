use mlirformat::{Ir, MlirOpt, Operation};

fn walk<'a>(ir: &Ir<'a>, ops: &[Operation<'a>], out: &mut Vec<(String, Vec<String>)>) {
    for op in ops {
        out.push((op.name.to_string(), op.ty.results.iter().map(|t| t.to_string()).collect()));
        for b in op.regions.iter().flat_map(|r| ir.blocks(*r)) {
            walk(ir, &ir.node(*b).ops, out);
        }
    }
}

fn read(src: &str) -> Vec<(String, Vec<String>)> {
    let opt = MlirOpt::upstream();
    let m = opt.parse(src, &moremath::ThreadSingle).unwrap_or_else(|e| panic!("{src}\n{e}"));
    let printed = opt.print(&m, None, &[], &moremath::ThreadSingle).unwrap();
    assert_eq!(printed.trim(), src.trim(), "printed back");
    let mut out = Vec::new();
    for op in m.ops() {
        walk(&m.ir, core::slice::from_ref(op), &mut out);
    }
    out
}

fn result_of(ops: &[(String, Vec<String>)], name: &str) -> Vec<String> {
    ops.iter().filter(|(n, _)| n == name).map(|(_, r)| r.join(", ")).collect()
}

#[test]
fn cmpxchg_is_a_pair_of_the_value_and_i1() {
    let ops = read("func.func @f(%arg0: !llvm.ptr<1>, %arg1: i32, %arg2: i32) {\n  %0 = llvm.cmpxchg %arg0, %arg1, %arg2 monotonic monotonic : !llvm.ptr<1>, i32\n  %1 = llvm.cmpxchg weak %arg0, %arg1, %arg2 acq_rel monotonic : !llvm.ptr<1>, i32\n  return\n}");
    assert_eq!(result_of(&ops, "llvm.cmpxchg"), ["!llvm.struct<(i32, i1)>", "!llvm.struct<(i32, i1)>"]);
}

#[test]
fn extractvalue_is_the_field_and_insertvalue_takes_it() {
    let ops = read("func.func @f(%arg0: !llvm.struct<(i32, array<2 x f32>)>, %arg1: f32) {\n  %0 = llvm.extractvalue %arg0[0] : !llvm.struct<(i32, array<2 x f32>)>\n  %1 = llvm.extractvalue %arg0[1, 1] : !llvm.struct<(i32, array<2 x f32>)>\n  %2 = llvm.insertvalue %arg1, %arg0[1, 0] : !llvm.struct<(i32, array<2 x f32>)>\n  return\n}");
    assert_eq!(result_of(&ops, "llvm.extractvalue"), ["i32", "f32"]);
    assert_eq!(result_of(&ops, "llvm.insertvalue"), ["!llvm.struct<(i32, array<2 x f32>)>"]);
}

#[test]
fn shufflevector_takes_a_vector_of_pointers() {
    let ops = read("llvm.func @f(%arg0: !llvm.vec<2 x ptr>, %arg1: !llvm.vec<? x 2 x ptr>, %arg2: vector<4xf32>) {\n  %0 = llvm.shufflevector %arg0, %arg0 [1, 2] : !llvm.vec<2 x ptr>\n  %1 = llvm.shufflevector %arg1, %arg1 [0, 0, 0] : !llvm.vec<? x 2 x ptr>\n  %2 = llvm.shufflevector %arg2, %arg2 [0, 1] : vector<4xf32>\n  llvm.return\n}");
    assert_eq!(result_of(&ops, "llvm.shufflevector"), ["!llvm.vec<2 x ptr>", "!llvm.vec<? x 3 x ptr>", "vector<2xf32>"]);
}
