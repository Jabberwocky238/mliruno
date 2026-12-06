//! `mlir::affine_map!` / `mlir::affine_set!`：编译期解析的常量与运行时解析一致，并能与 `Attribute` 互转。

use mlircontext::{AffineMap, Attribute, IntegerSet};
use mlirformat::mlir;

#[test]
fn affine_map_matches_parse() {
    let cases = [
        (mlir::affine_map!("(d0, d1, d2) -> (d0, d2)"), "(d0, d1, d2) -> (d0, d2)"),
        (mlir::affine_map!("(d0, d1)[s0] -> (d0 + s0, d1 * 4, d1 floordiv 2, d0 mod 3)"), "(d0, d1)[s0] -> (d0 + s0, d1 * 4, d1 floordiv 2, d0 mod 3)"),
        (mlir::affine_map!("() -> (0)"), "() -> (0)"),
    ];
    for (m, text) in cases {
        assert_eq!(Some(&m), AffineMap::parse(text).as_ref());
        assert_eq!(format!("{m}"), text);
        let a = Attribute::from(&m);
        assert_eq!(format!("{a}"), format!("affine_map<{text}>"));
        assert_eq!(AffineMap::try_from(&a), Ok(m));
    }
}

#[test]
fn affine_set_matches_parse() {
    let text = "(d0)[s0] : (d0 - s0 >= 0, d0 - 10 == 0)";
    let s = mlir::affine_set!("(d0)[s0] : (d0 - s0 >= 0, d0 - 10 == 0)");
    assert_eq!(Some(&s), IntegerSet::parse(text).as_ref());
    let a = Attribute::from(&s);
    assert_eq!(IntegerSet::try_from(&a), Ok(s));
}
