//! The tables of cases whose answers Node gave when they were written (each module's `check::all_pass`).

use ecmascript_pure_builtins as js;

#[test]
fn bigint() {
    assert!(js::bigint::check::all_pass());
}

#[test]
fn number() {
    assert!(js::number::check::all_pass());
}

#[test]
fn math() {
    assert!(js::math::check::all_pass());
}

#[test]
fn json() {
    assert!(js::json::check::all_pass());
}

#[test]
fn date() {
    assert!(js::date::check::all_pass());
}
