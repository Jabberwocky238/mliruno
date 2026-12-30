//! 换提示寄存器的预判：判定放不下时，照旧整套试一遍也必然换不成（见 `Env::take_hint_by_eviction`，断言在那里）
use alloc::vec;
use alloc::vec::Vec;

use super::{run, Ctx};
use crate::{Bits, Block, Function, Inst, InstRange, MachineEnv, Operand, PReg, PRegSet, RegClass, VReg};

/// 可重复的伪随机数（xorshift）
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize % n
    }

    fn one_in(&mut self, n: usize) -> bool {
        self.below(n) == 0
    }
}

#[derive(Default)]
struct Blk {
    params: Vec<VReg>,
    succs: Vec<Block>,
    preds: Vec<Block>,
    /// 传给唯一后继的实参
    args: Vec<VReg>,
    insns: (usize, usize),
}

/// 一段随机程序：若干菱形连成一串，汇合块带块参数
#[derive(Default)]
struct Prog {
    ops: Vec<(Vec<Operand>, PRegSet)>,
    blocks: Vec<Blk>,
    hints: Vec<Option<PReg>>,
}

const REGS: usize = 8;
/// 调用破坏的寄存器数（编号靠前的）
const CALLER: usize = 5;

fn p(n: usize) -> PReg {
    PReg::new(n, RegClass::Int)
}

fn set(r: core::ops::Range<usize>) -> PRegSet {
    r.map(p).collect()
}

impl Prog {
    fn value(&mut self, rng: &mut Rng) -> VReg {
        self.hints.push(if rng.one_in(2) { Some(p(rng.below(REGS))) } else { None });
        VReg::new(self.hints.len() - 1, RegClass::Int)
    }

    /// 往当前块里放 `n` 条，用 `live` 里的值；`live[0]` 用得最勤，从头活到尾
    fn fill(&mut self, rng: &mut Rng, live: &mut Vec<VReg>, n: usize) {
        for _ in 0..n {
            let call = rng.one_in(6);
            let mut uses: Vec<VReg> = Vec::new();
            for _ in 0..rng.below(3) {
                let near = live.len().saturating_sub(12);
                let v = if rng.one_in(3) { live[0] } else { live[near + rng.below(live.len() - near)] };
                if !uses.contains(&v) {
                    uses.push(v);
                }
            }
            // 固定寄存器各不相同：从随机处起依次取
            let first = rng.below(CALLER);
            let mut ops: Vec<Operand> = Vec::new();
            for (i, &v) in uses.iter().enumerate() {
                ops.push(if call || rng.one_in(4) { Operand::reg_fixed_use(v, p((first + i) % CALLER)) } else { Operand::reg_use(v) });
            }
            let d = self.value(rng);
            let mut clobbers = PRegSet::empty();
            if call {
                ops.push(Operand::reg_fixed_def(d, p(0)));
                clobbers = set(1..CALLER);
            } else if !uses.is_empty() && rng.one_in(3) {
                ops.push(Operand::reg_reuse_def(d, 0));
            } else {
                ops.push(Operand::reg_def(d));
            }
            live.push(d);
            self.ops.push((ops, clobbers));
        }
    }

    fn block(&mut self, params: Vec<VReg>, preds: Vec<Block>, body: impl FnOnce(&mut Self)) -> Block {
        let b = Block::new(self.blocks.len());
        self.blocks.push(Blk::default());
        let from = self.ops.len();
        body(self);
        self.ops.push((Vec::new(), PRegSet::empty()));
        for &q in &preds {
            self.blocks[q.index()].succs.push(b);
        }
        self.blocks[b.index()].params = params;
        self.blocks[b.index()].preds = preds;
        self.blocks[b.index()].insns = (from, self.ops.len());
        b
    }

    fn random(seed: u64) -> Self {
        let rng = &mut Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let mut g = Self::default();
        let len = 4 + rng.below(40);
        // 入口先定义那个长活的值
        let ctx = g.value(rng);
        let mut live = vec![ctx];
        let mut at = g.block(Vec::new(), Vec::new(), |g| {
            g.ops.push((vec![Operand::reg_fixed_def(ctx, p(rng.below(REGS)))], PRegSet::empty()));
            g.fill(rng, &mut live, len);
        });
        for _ in 0..rng.below(4) {
            let arms: Vec<Block> = (0..2)
                .map(|_| {
                    let mut inner = live.clone();
                    let n = rng.below(len);
                    let b = g.block(Vec::new(), vec![at], |g| g.fill(rng, &mut inner, n));
                    let arg = inner[rng.below(inner.len())];
                    g.blocks[b.index()].args = vec![arg];
                    b
                })
                .collect();
            let phi = g.value(rng);
            live.push(phi);
            at = g.block(vec![phi], arms, |g| g.fill(rng, &mut live, len));
        }
        g
    }
}

impl Function for Prog {
    fn num_insts(&self) -> usize {
        self.ops.len()
    }
    fn num_blocks(&self) -> usize {
        self.blocks.len()
    }
    fn entry_block(&self) -> Block {
        Block::new(0)
    }
    fn block_insns(&self, b: Block) -> InstRange {
        let (from, to) = self.blocks[b.index()].insns;
        InstRange::new(Inst::new(from), Inst::new(to))
    }
    fn block_succs(&self, b: Block) -> &[Block] {
        &self.blocks[b.index()].succs
    }
    fn block_preds(&self, b: Block) -> &[Block] {
        &self.blocks[b.index()].preds
    }
    fn block_params(&self, b: Block) -> &[VReg] {
        &self.blocks[b.index()].params
    }
    fn is_ret(&self, i: Inst) -> bool {
        self.blocks.iter().any(|b| b.insns.1 == i.index() + 1 && b.succs.is_empty())
    }
    fn is_branch(&self, i: Inst) -> bool {
        self.blocks.iter().any(|b| b.insns.1 == i.index() + 1 && !b.succs.is_empty())
    }
    fn branch_blockparams(&self, b: Block, _: Inst, _: usize) -> &[VReg] {
        &self.blocks[b.index()].args
    }
    fn inst_operands(&self, i: Inst) -> &[Operand] {
        &self.ops[i.index()].0
    }
    fn inst_clobbers(&self, i: Inst) -> PRegSet {
        self.ops[i.index()].1
    }
    fn reg_hint(&self, v: VReg) -> Option<PReg> {
        self.hints[v.vreg()]
    }
    fn num_vregs(&self) -> usize {
        self.hints.len()
    }
}

/// 随机程序逐个分配：预判与真试的结果一致（断言在分配器里），且“预判放不下”与“真换成了”都出现过
#[test]
fn hopeless_swaps_really_fail() {
    let env = MachineEnv::new().class::<Bits<64>>(RegClass::Int, set(0..CALLER), set(CALLER..REGS));
    let (mut hopeless, mut done) = (0, 0);
    for seed in 1..=3000 {
        let g = Prog::random(seed);
        let mut ctx = Ctx::default();
        if let Err(e) = run(&g, &env, &mut ctx, &crate::RegallocOptions { validate_ssa: true, ..Default::default() }) {
            panic!("第 {} 个程序：{:?}", seed, e);
        }
        // 每个寄存器操作数都分到了寄存器
        for i in 0..g.num_insts() {
            for (o, a) in g.inst_operands(Inst::new(i)).iter().zip(ctx.output.inst_allocs(Inst::new(i))) {
                assert!(a.as_reg().is_some(), "第 {} 个程序第 {} 条 {:?} 得 {:?}", seed, i, o, a);
            }
        }
        hopeless += ctx.swaps.0;
        done += ctx.swaps.1;
    }
    assert!(hopeless > 100 && done > 100, "放不下 {} 次，换成 {} 次", hopeless, done);
}
