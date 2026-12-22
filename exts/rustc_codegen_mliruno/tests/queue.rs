//! 任务分派（`src/queue.rs`）：放过的任务一个不漏，谁 panic 都能收场

#[path = "../src/queue.rs"]
mod queue;

use queue::Workers;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};

/// 线程数上限：1 最容易撞上“最后一个放进去时线程正要退出”
const LIMITS: [usize; 3] = [1, 2, 64];

/// 记着自己被释放的任务
struct Counted<'c>(usize, &'c AtomicUsize);

impl Drop for Counted<'_> {
    fn drop(&mut self) {
        self.1.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn the_last_task_is_not_lost() {
    for limit in LIMITS {
        for round in 0..4000 {
            let n = round % 5;
            // 序号 0 不放任务：结果里没有它，其余按序号排
            let workers = Workers::new(n + 1, limit, |t: usize| t * 10);
            std::thread::scope(|s| {
                for i in 1..=n {
                    workers.put(s, i, i);
                    // 只为错开放下一个任务与线程退出的时刻，好撞上各种次序；不是在等谁
                    for _ in 0..(round / 5) % 64 {
                        std::hint::spin_loop();
                    }
                }
            });
            assert_eq!(workers.into_results(), (1..=n).map(|i| i * 10).collect::<Vec<_>>(), "上限 {limit}，第 {round} 轮");
        }
    }
}

/// 系统给不了线程：在限制了地址空间的进程里重跑本用例（一个线程的栈占 256 MiB），分别只起得来几个、一个都起不来
#[cfg(target_os = "linux")]
#[test]
fn without_threads_the_producer_does_the_work() {
    const LIMITED: &str = "MLIRUNO_TEST_LIMITED";
    if std::env::var_os(LIMITED).is_none() {
        for (kib, some) in [(2 << 20, "1"), (200 << 10, "")] {
            let run = format!("ulimit -v {kib} && exec \"$0\" --exact without_threads_the_producer_does_the_work --nocapture");
            let out = std::process::Command::new("sh").args(["-c", &run]).arg(std::env::current_exe().unwrap()).env(LIMITED, some).output().unwrap();
            let text = String::from_utf8_lossy(&out.stdout);
            assert!(out.status.success() && text.contains("1 passed"), "{kib} KiB：{text}{}", String::from_utf8_lossy(&out.stderr));
        }
        return;
    }
    let producer = std::thread::current().id();
    let workers = Workers::new(200, 64, |t: usize| {
        std::thread::sleep(std::time::Duration::from_millis(1));
        (t, std::thread::current().id())
    });
    std::thread::scope(|s| (0..200).for_each(|i| workers.put(s, i, i)));
    let done = workers.into_results();
    assert_eq!(done.iter().map(|d| d.0).collect::<Vec<_>>(), (0..200).collect::<Vec<_>>());
    assert!(done.iter().any(|d| d.1 == producer), "应有线程起不来");
    assert_eq!(done.iter().any(|d| d.1 != producer), std::env::var(LIMITED).unwrap() == "1", "起得来的照用");
}

#[test]
fn many_producers_at_once() {
    for limit in LIMITS {
        for _ in 0..100 {
            let workers = Workers::new(64, limit, |t: usize| t);
            std::thread::scope(|s| {
                for p in 0..4 {
                    let workers = &workers;
                    s.spawn(move || (p..64).step_by(4).for_each(|i| workers.put(s, i, i)));
                }
            });
            assert_eq!(workers.into_results(), (0..64).collect::<Vec<_>>(), "上限 {limit}");
        }
    }
}

#[test]
fn a_panicking_producer_does_not_hang() {
    for limit in LIMITS {
        let dropped = AtomicUsize::new(0);
        let workers = Workers::new(8, limit, |t: Counted<'_>| t.0);
        let r = catch_unwind(AssertUnwindSafe(|| {
            std::thread::scope(|s| {
                (0..3).for_each(|i| workers.put(s, i, Counted(i, &dropped)));
                panic!("生成端出错");
            })
        }));
        assert!(r.is_err());
        // 放过的照样做完，线程都退出了
        assert_eq!(workers.into_results(), [0, 1, 2]);
        assert_eq!(dropped.load(Ordering::Relaxed), 3);
    }
}

#[test]
fn a_panicking_task_does_not_hang_or_leak() {
    for limit in LIMITS {
        let dropped = AtomicUsize::new(0);
        let workers = Workers::new(8, limit, |t: Counted<'_>| assert_ne!(t.0, 0, "任务出错"));
        let r = catch_unwind(AssertUnwindSafe(|| std::thread::scope(|s| (0..8).for_each(|i| workers.put(s, i, Counted(i, &dropped))))));
        assert!(r.is_err());
        drop(workers);
        assert_eq!(dropped.load(Ordering::Relaxed), 8, "没做的也要释放");
    }
}
