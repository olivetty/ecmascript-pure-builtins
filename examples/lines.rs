//! Answers cases from standard input, one per line, for `tools/compare_*.py`: `lines bigint|number|math|json|date`.
//! The format of a line is that of the module's `check::run_lines`.

use ecmascript_pure_builtins as js;

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("bigint") => js::bigint::check::run_lines(),
        Some("number") => js::number::check::run_lines(),
        Some("math") => js::math::check::run_lines(),
        Some("json") => js::json::check::run_lines(),
        Some("date") => js::date::check::run_lines(),
        _ => {
            eprintln!("usage: lines bigint|number|math|json|date  < cases");
            std::process::exit(2);
        }
    }
}
