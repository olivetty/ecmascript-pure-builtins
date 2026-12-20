// Copyright 2026 olivetty (https://github.com/olivetty)
// SPDX-License-Identifier: MIT

//! What the string-to-number conversions trim.

/// Whether `u` is a space of ECMAScript's `StrWhiteSpaceChar`: WhiteSpace (tab, vertical tab, form feed, space, no-break
/// space, the byte order mark and every other Unicode space separator) or a LineTerminator (LF, CR, LS, PS).
pub(crate) fn is_space_unit(u: u16) -> bool {
    matches!(
        u,
        0x09 | 0x0A | 0x0B | 0x0C | 0x0D | 0x20 | 0xA0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF
    )
}
