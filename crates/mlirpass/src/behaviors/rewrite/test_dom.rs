//! 驱动共用的支配关系（[`DomFacts`](super::DomFacts)、[`DomMemo`](super::DomMemo)）：不可达的块，与控制流改过之后。

use mlircontext::StaticSingleAssignment;
use mlircontext::{BlockId, Context};
use mlirformat::dialects::{builtin, llvm};
use mlirformat::Dialects;

use super::DomMemo;

const SRC: &str = "llvm.func @f(%c: i1) {
  llvm.br ^bb1
^bb1:
  llvm.cond_br %c, ^bb2, ^bb3
^bb2:
  llvm.br ^bb3
^bb3:
  llvm.return
^bb4:
  llvm.br ^bb5
^bb5:
  llvm.br ^bb3
}
";

/// 从入口走不到的块：不支配别的块，也不被支配，对自己也是；有它作前驱的块当作循环头。
/// 改了控制流再问，用的是改过之后的支配关系
#[test]
fn unreachable_blocks_and_changed_control_flow() {
    let mut ds = Dialects::new();
    ds.add(builtin::BuiltinDialect::all());
    ds.add(llvm::LlvmDialect::all());
    let ctx = Context::new();
    let mut cfg = ds.parse((&crate::test_exec(), &ctx), SRC).unwrap();
    let mut ssa = StaticSingleAssignment::new(&mut cfg);
    let f = ssa.block(ssa.cfg().top()).first_op().unwrap();
    let r = ssa.op(f).regions()[0];
    let b: Vec<BlockId> = ssa.region(r).blocks().to_vec();
    let memo = DomMemo::default();
    {
        let d = memo.get(&ssa, r).unwrap();
        for (x, y, want) in [(0, 3, true), (1, 2, true), (1, 3, true), (3, 3, true), (2, 3, false), (3, 1, false), (0, 4, false), (4, 5, false), (4, 4, false), (5, 3, false)] {
            assert_eq!(d.dominates(b[x], b[y]), want, "{x} 支配 {y}");
        }
        let heads: Vec<_> = b.iter().map(|&x| d.loop_header(&ssa, x).unwrap()).collect();
        assert_eq!(heads, [false, false, false, true, false, true]);
    }
    // 去掉 bb1 的终结符：bb2、bb3 都走不到了
    let t = ssa.block(b[1]).last_op().unwrap();
    ssa.op_mut(t).erase();
    let d = memo.get(&ssa, r).unwrap();
    assert!(d.dominates(b[0], b[1]) && !d.dominates(b[1], b[2]) && !d.dominates(b[1], b[3]) && !d.dominates(b[3], b[3]));
}
