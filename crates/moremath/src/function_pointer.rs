//! ⭐ Function-pointer tables: a hand-written vtable, built once per type, looked up by key.
//!
//! When the code to run is only known at run time (a name read from a file, a number in an
//! instruction stream) but every candidate is a type known at compile time, something has to
//! turn "this key" into "that type's code". A `dyn Trait` does it with a vtable the compiler
//! writes; this module lets the caller write the vtable instead, as plain data:
//!
//! * [`FnSet`] — a set of function pointers (a struct whose fields are `fn` pointers). Nothing
//!   else: no constants of the type, no state; those belong next to it in the caller's record.
//! * [`FnSetOf<T>`] — how to fill that set for one type `T`: an associated **constant**, so the
//!   table entry is computed at compile time (monomorphised functions, their addresses taken).
//!   No global, no `static`, no allocation.
//! * [`FnTable<K, V>`] (`alloc`) — the entries, keyed by `K`, kept in insertion order and also
//!   addressable by position (a stable `usize` id), so a hot path can store the id instead of
//!   looking the key up again. `V` is the caller's record: a bare [`FnSet`], or a struct holding
//!   one or more of them beside per-type data.
//!
//! ```
//! use moremath::{FnSet, FnSetOf};
//!
//! trait Shape { const SIDES: u32; fn area(size: f64) -> f64; }
//! struct Square;
//! impl Shape for Square { const SIDES: u32 = 4; fn area(s: f64) -> f64 { s * s } }
//!
//! /// The vtable: one field per function.
//! #[derive(Clone, Copy)]
//! struct ShapeFns { area: fn(f64) -> f64, sides: fn() -> u32 }
//! impl FnSet for ShapeFns {}
//!
//! /// Filled for every `Shape` at once.
//! impl<T: Shape> FnSetOf<T> for ShapeFns {
//!     const OF: Self = Self { area: T::area, sides: || T::SIDES };
//! }
//!
//! let fns = <ShapeFns as FnSetOf<Square>>::OF;
//! assert_eq!((fns.area)(3.0), 9.0);
//! assert_eq!((fns.sides)(), 4);
//! ```
//!
//! Lifetimes: a field may be a higher-ranked pointer (`for<'a> fn(&mut Cx<'a>) -> Out<'a>`). A
//! generic function coerces to one only when its lifetime is late-bound, i.e. not named in a
//! `where` bound: write `fn f<T: for<'b> Tr<'b>>(cx: &mut Cx<'_>)`, not `fn f<'a, T: Tr<'a>>(..)`.

#[cfg(feature = "alloc")]
use alloc::collections::BTreeMap;
#[cfg(feature = "alloc")]
use alloc::vec::Vec;
#[cfg(feature = "alloc")]
use core::borrow::Borrow;

/// A set of function pointers: the hand-written vtable. Implement it on a `Copy` struct whose
/// fields are `fn` pointers; the struct is the whole interface.
pub trait FnSet: Copy + 'static {}

/// Fills an [`FnSet`] for the type `T`. The usual implementation is a blanket one over a trait
/// (`impl<T: Shape> FnSetOf<T> for ShapeFns`), each field the address of `T`'s function.
pub trait FnSetOf<T: ?Sized>: FnSet {
    /// The set for `T`, known at compile time.
    const OF: Self;
}

/// Entries keyed by `K`, in insertion order, each also reachable by its position.
///
/// Inserting a key that is already there replaces the value **in place**: the position stays
/// valid (it is the id callers may have stored), and the order is that of the first insertion.
#[cfg(feature = "alloc")]
#[derive(Clone, Debug)]
pub struct FnTable<K, V> {
    index: BTreeMap<K, usize>,
    entries: Vec<(K, V)>,
}

#[cfg(feature = "alloc")]
impl<K, V> Default for FnTable<K, V> {
    fn default() -> Self {
        Self {
            index: BTreeMap::new(),
            entries: Vec::new(),
        }
    }
}

#[cfg(feature = "alloc")]
impl<K: Ord + Clone, V> FnTable<K, V> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `value` under `key` and returns its position; an existing `key` keeps its position
    /// and gets the new value.
    pub fn insert(&mut self, key: K, value: V) -> usize {
        if let Some(&i) = self.index.get(&key) {
            self.entries[i].1 = value;
            return i;
        }
        let i = self.entries.len();
        self.index.insert(key.clone(), i);
        self.entries.push((key, value));
        i
    }

    /// Adds the [`FnSet`] of `T` under `key` (when the record is the bare set).
    pub fn register<T: ?Sized>(&mut self, key: K) -> usize
    where
        V: FnSetOf<T>,
    {
        self.insert(key, <V as FnSetOf<T>>::OF)
    }

    /// The position of `key`.
    pub fn position<Q: Ord + ?Sized>(&self, key: &Q) -> Option<usize>
    where
        K: Borrow<Q>,
    {
        self.index.get(key).copied()
    }

    /// The value under `key`.
    pub fn get<Q: Ord + ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        self.position(key).map(|i| &self.entries[i].1)
    }

    /// The value at position `i`.
    pub fn at(&self, i: usize) -> Option<&V> {
        self.entries.get(i).map(|(_, v)| v)
    }

    /// The key at position `i`.
    pub fn key(&self, i: usize) -> Option<&K> {
        self.entries.get(i).map(|(k, _)| k)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// `(position, key, value)` in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = (usize, &K, &V)> + '_ {
        self.entries.iter().enumerate().map(|(i, (k, v))| (i, k, v))
    }

    /// Moves every entry of `other` in, in its order (same rule as [`insert`](Self::insert) for
    /// keys already here); returns, for each of `other`'s positions, the position it has now.
    pub fn extend(&mut self, other: Self) -> Vec<usize> {
        other.entries.into_iter().map(|(k, v)| self.insert(k, v)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{FnSet, FnSetOf};

    trait Shape {
        const SIDES: u32;
        fn area(size: f64) -> f64;
    }

    struct Square;
    struct Triangle;

    impl Shape for Square {
        const SIDES: u32 = 4;
        fn area(s: f64) -> f64 {
            s * s
        }
    }

    impl Shape for Triangle {
        const SIDES: u32 = 3;
        fn area(s: f64) -> f64 {
            s * s * 3f64.sqrt() / 4.0
        }
    }

    #[derive(Clone, Copy)]
    struct ShapeFns {
        area: fn(f64) -> f64,
        sides: fn() -> u32,
    }

    impl FnSet for ShapeFns {}

    impl<T: Shape> FnSetOf<T> for ShapeFns {
        const OF: Self = Self {
            area: T::area,
            sides: || T::SIDES,
        };
    }

    /// A borrowed context with a lifetime, to check higher-ranked fields.
    struct Cx<'a>(&'a str);

    trait Named<'a> {
        fn name(cx: &Cx<'a>) -> &'a str;
    }

    impl<'a> Named<'a> for Square {
        fn name(cx: &Cx<'a>) -> &'a str {
            cx.0
        }
    }

    #[derive(Clone, Copy)]
    struct NamedFns {
        name: for<'a> fn(&Cx<'a>) -> &'a str,
    }

    impl FnSet for NamedFns {}

    /// Late-bound `'a`: the bound names `'b`, not the argument's lifetime.
    fn name_of<'a, T: for<'b> Named<'b>>(cx: &Cx<'a>) -> &'a str {
        T::name(cx)
    }

    impl<T: for<'b> Named<'b>> FnSetOf<T> for NamedFns {
        const OF: Self = Self { name: name_of::<T> };
    }

    #[test]
    fn set_of_type() {
        let sq = <ShapeFns as FnSetOf<Square>>::OF;
        let tr = <ShapeFns as FnSetOf<Triangle>>::OF;
        assert_eq!(((sq.area)(3.0), (sq.sides)()), (9.0, 4));
        assert_eq!((tr.sides)(), 3);
        let named = <NamedFns as FnSetOf<Square>>::OF;
        let text = *b"sq";
        let borrowed = core::str::from_utf8(&text).unwrap();
        assert_eq!((named.name)(&Cx(borrowed)), "sq");
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn table() {
        use super::FnTable;
        use alloc::string::String;
        use alloc::vec;

        let mut t: FnTable<String, ShapeFns> = FnTable::new();
        assert_eq!(t.register::<Square>("square".into()), 0);
        assert_eq!(t.register::<Triangle>("triangle".into()), 1);
        assert_eq!(t.position("triangle"), Some(1));
        assert_eq!(t.get("square").map(|f| (f.sides)()), Some(4));
        assert_eq!(t.at(1).map(|f| (f.sides)()), Some(3));
        assert_eq!(t.key(0).map(String::as_str), Some("square"));
        assert!(t.get("circle").is_none());

        // the same key again: value replaced, position kept
        assert_eq!(t.register::<Triangle>("square".into()), 0);
        assert_eq!(t.get("square").map(|f| (f.sides)()), Some(3));
        assert_eq!(t.len(), 2);

        let mut more: FnTable<String, ShapeFns> = FnTable::new();
        more.register::<Square>("triangle".into());
        more.register::<Square>("box".into());
        assert_eq!(t.extend(more), vec![1, 2]);
        let order: alloc::vec::Vec<_> = t.iter().map(|(i, k, f)| (i, k.as_str(), (f.sides)())).collect();
        assert_eq!(order, vec![(0, "square", 3), (1, "triangle", 4), (2, "box", 4)]);
    }

    /// A record holding a set beside per-type data, the other common shape of `V`.
    #[cfg(feature = "alloc")]
    #[test]
    fn record_with_data() {
        use super::FnTable;

        struct Record {
            sides: u32,
            fns: ShapeFns,
        }

        fn record<T: Shape>() -> Record {
            Record {
                sides: T::SIDES,
                fns: <ShapeFns as FnSetOf<T>>::OF,
            }
        }

        let mut t: FnTable<&'static str, Record> = FnTable::new();
        t.insert("square", record::<Square>());
        let r = t.get("square").unwrap();
        assert_eq!((r.sides, (r.fns.area)(2.0)), (4, 4.0));
    }
}
