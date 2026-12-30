//! 装入的耗时：`cargo bench -p mlirtarget --bench jit_install`。每项跑几遍取最快的一遍

#[path = "../tests/machine/mod.rs"]
mod machine;

use std::num::NonZeroUsize;
use std::time::{Duration, Instant};

use functable::MultiThreadExecutor;
use machine::{native, no_host, plus_one, plus_one_code, ret, ret_code};
use mlirtarget::{CodeBlock, CodeCache, CodeTier};

fn best(name: &str, n: usize, mut f: impl FnMut() -> Duration) {
    let t = (0..5).map(|_| f()).min().unwrap_or_default();
    println!("{name:<24}{n:>8} 个函数{:>10.2} ms{:>8.0} ns/个", t.as_secs_f64() * 1e3, t.as_secs_f64() * 1e9 / n as f64);
}

/// `n` 个函数，除第一个外各调前一个
fn chain(n: usize) -> Vec<CodeBlock> {
    core::iter::once(ret("f0", 0)).chain((1..n).map(|i| plus_one(&format!("f{i}"), &format!("f{}", i - 1)))).collect()
}

/// 同上，但全在一块里（目标文件装入就是这样）
fn one_block(n: usize) -> CodeBlock {
    let mut bytes = ret_code(0);
    let mut names = vec![0];
    let mut relocs = Vec::new();
    for i in 1..n {
        bytes.resize(bytes.len().next_multiple_of(16), 0);
        names.push(bytes.len() as u64);
        let (code, r) = plus_one_code(bytes.len() as u64, &format!("f{}", i - 1));
        bytes.extend(code);
        relocs.push(r);
    }
    let b = names.iter().enumerate().fold(CodeBlock::new(bytes, 16), |b, (i, &at)| b.symbol(format!("f{i}"), at));
    relocs.into_iter().fold(b, CodeBlock::reloc)
}

fn main() {
    let n = 20_000;
    let blocks = chain(n);
    best("逐个装入", n, || {
        let mut c = CodeCache::new(native()).unwrap();
        let t = Instant::now();
        for b in &blocks {
            c.install(&MultiThreadExecutor::from(NonZeroUsize::MIN), CodeTier::Baseline, b, &no_host).unwrap();
        }
        t.elapsed()
    });
    for n in [20_000, 200_000] {
        let (many, one) = (chain(n), [one_block(n)]);
        for threads in [1, 4, 16] {
            let exec = MultiThreadExecutor::from(NonZeroUsize::new(threads).unwrap());
            for (name, blocks) in [("一批装入", many.as_slice()), ("全在一块里", &one)] {
                best(&format!("{name}，{threads} 线程"), n, || {
                    let mut c = CodeCache::new(native()).unwrap();
                    let t = Instant::now();
                    c.install_module(&exec, CodeTier::Baseline, blocks, &[], &no_host).unwrap();
                    t.elapsed()
                });
            }
        }
    }
}
