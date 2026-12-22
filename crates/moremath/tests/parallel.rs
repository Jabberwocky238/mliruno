#![cfg(feature = "std")]

use core::sync::atomic::{AtomicUsize, Ordering};
use functable::Executor;
use moremath::{ThreadMulti, ThreadSingle};

fn pool() -> ThreadMulti {
    ThreadMulti::default()
}

#[test]
fn outputs_in_task_order() {
    let x = pool();
    let tasks: Vec<_> = (0..1000u64).map(|i| move || i * i).collect();
    assert_eq!(x.execute(tasks), (0..1000u64).map(|i| i * i).collect::<Vec<_>>());
}

#[test]
fn nested_calls_split_further() {
    let x = pool();
    let outer: Vec<_> = (0..16u64)
        .map(|i| {
            let x = &x;
            move || x.execute((0..64u64).map(|j| move || i * 100 + j).collect::<Vec<_>>()).iter().sum::<u64>()
        })
        .collect();
    let want: Vec<u64> = (0..16u64).map(|i| (0..64u64).map(|j| i * 100 + j).sum()).collect();
    assert_eq!(x.execute(outer), want);
}

#[test]
fn tasks_borrow_from_the_caller() {
    let x = pool();
    let data: Vec<u32> = (0..10_000).collect();
    let seen = AtomicUsize::new(0);
    let tasks: Vec<_> = data
        .chunks(100)
        .map(|c| {
            let seen = &seen;
            move || {
                seen.fetch_add(c.len(), Ordering::Relaxed);
                c.iter().map(|v| u64::from(*v)).sum::<u64>()
            }
        })
        .collect();
    let total: u64 = x.execute(tasks).into_iter().sum();
    assert_eq!(total, (0..10_000u64).sum());
    assert_eq!(seen.into_inner(), 10_000);
}

#[test]
fn a_task_panic_reaches_the_caller() {
    let x = pool();
    let tasks: Vec<Box<dyn FnOnce() -> u32 + Send>> = (0..8u32).map(|i| Box::new(move || if i == 5 { panic!("five") } else { i }) as Box<dyn FnOnce() -> u32 + Send>).collect();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| x.execute(tasks)));
    assert_eq!(*r.unwrap_err().downcast::<&str>().unwrap(), "five");
    // The pool still works after.
    assert_eq!(x.execute(vec![|| 1, || 2]), vec![1, 2]);
}

#[test]
fn single_and_multi_agree() {
    let tasks = || (0..100u32).map(|i| move || i.wrapping_mul(2_654_435_761)).collect::<Vec<_>>();
    assert_eq!(ThreadSingle.execute(tasks()), pool().execute(tasks()));
}

#[test]
fn ordered_streams_in_task_order() {
    let x = pool();
    // Early tasks are slow, so later ones finish first; the callback still sees task order.
    let tasks: Vec<_> = (0..200u64)
        .map(|i| {
            move || {
                if i % 50 == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                i * 3
            }
        })
        .collect();
    let mut seen = Vec::new();
    x.execute_ordered(tasks, |o| seen.push(o));
    assert_eq!(seen, (0..200u64).map(|i| i * 3).collect::<Vec<_>>());
}

#[test]
fn ordered_delivers_before_the_batch_ends() {
    use std::sync::atomic::AtomicBool;
    let x = pool();
    // The last task waits until the callback has seen the first output: only streaming finishes.
    let first_seen = AtomicBool::new(false);
    let tasks: Vec<Box<dyn FnOnce() -> u32 + Send + '_>> = (0..4u32)
        .map(|i| {
            let first_seen = &first_seen;
            Box::new(move || {
                if i == 3 {
                    let start = std::time::Instant::now();
                    while !first_seen.load(Ordering::Acquire) {
                        assert!(start.elapsed() < std::time::Duration::from_secs(10), "callback never ran before the batch ended");
                        std::thread::sleep(std::time::Duration::from_micros(100));
                    }
                }
                i
            }) as Box<dyn FnOnce() -> u32 + Send + '_>
        })
        .collect();
    let mut seen = Vec::new();
    x.execute_ordered(tasks, |o| {
        first_seen.store(true, Ordering::Release);
        seen.push(o);
    });
    assert_eq!(seen, [0, 1, 2, 3]);
}

#[test]
fn ordered_with_subtasks() {
    let x = pool();
    let outer: Vec<_> = (0..16u64)
        .map(|i| {
            let x = &x;
            move || x.execute((0..64u64).map(|j| move || i * 100 + j).collect::<Vec<_>>()).iter().sum::<u64>()
        })
        .collect();
    let mut seen = Vec::new();
    x.execute_ordered(outer, |o| seen.push(o));
    assert_eq!(seen, (0..16u64).map(|i| (0..64u64).map(|j| i * 100 + j).sum()).collect::<Vec<u64>>());
}

#[test]
fn ordered_panic_stops_and_reaches_the_caller() {
    let x = pool();
    let tasks: Vec<Box<dyn FnOnce() -> u32 + Send>> = (0..8u32).map(|i| Box::new(move || if i == 5 { panic!("five") } else { i }) as Box<dyn FnOnce() -> u32 + Send>).collect();
    let mut seen = Vec::new();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| x.execute_ordered(tasks, |o| seen.push(o))));
    assert_eq!(*r.unwrap_err().downcast::<&str>().unwrap(), "five");
    assert_eq!(seen, [0, 1, 2, 3, 4]);
    assert_eq!(x.execute(vec![|| 1, || 2]), vec![1, 2]);
}

#[test]
fn ordered_single_matches() {
    let mut a = Vec::new();
    ThreadSingle.execute_ordered((0..10u32).map(|i| move || i + 1).collect::<Vec<_>>(), |o| a.push(o));
    assert_eq!(a, (1..=10).collect::<Vec<_>>());
}

/// Many callers with short batches: places in the table are given back and taken again while other
/// threads still look at them, and there are more batches than places.
#[test]
fn places_in_the_table_are_reused_under_load() {
    const CALLERS: usize = if cfg!(miri) { 3 } else { 80 };
    const ROUNDS: u64 = if cfg!(miri) { 10 } else { 500 };
    let x = pool();
    std::thread::scope(|s| {
        for c in 0..CALLERS as u64 {
            let x = &x;
            s.spawn(move || {
                for r in 0..ROUNDS {
                    // On this thread's stack and gone right after the call.
                    let data: Vec<u64> = (0..2 + r % 5).map(|i| c * 1_000_000 + r * 10 + i).collect();
                    let ran = AtomicUsize::new(0);
                    let tasks: Vec<_> = data
                        .iter()
                        .map(|v| {
                            let ran = &ran;
                            move || {
                                ran.fetch_add(1, Ordering::Relaxed);
                                Box::new(*v)
                            }
                        })
                        .collect();
                    if r % 2 == 0 {
                        assert_eq!(x.execute(tasks).into_iter().map(|b| *b).collect::<Vec<_>>(), data);
                    } else {
                        let mut seen = Vec::new();
                        x.execute_ordered(tasks, |b| seen.push(*b));
                        assert_eq!(seen, data);
                    }
                    assert_eq!(ran.into_inner(), data.len(), "each task runs once");
                }
            });
        }
    });
}

/// A panic is its own caller's, whoever ran the task.
#[test]
fn panics_under_load_reach_only_their_caller() {
    const CALLERS: usize = if cfg!(miri) { 2 } else { 16 };
    const ROUNDS: usize = if cfg!(miri) { 4 } else { 50 };
    let x = pool();
    std::thread::scope(|s| {
        for c in 0..CALLERS {
            let x = &x;
            s.spawn(move || {
                for _ in 0..ROUNDS {
                    let tasks: Vec<_> = (0..4).map(|i| move || if c % 2 == 0 && i == 2 { std::panic::panic_any(c) } else { i }).collect();
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| x.execute(tasks))) {
                        Ok(got) => assert_eq!((c % 2, got), (1, vec![0, 1, 2, 3])),
                        Err(p) => assert_eq!((c % 2, p.downcast_ref::<usize>()), (0, Some(&c))),
                    }
                }
            });
        }
    });
}
