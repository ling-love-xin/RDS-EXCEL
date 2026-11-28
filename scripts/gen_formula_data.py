#!/usr/bin/env python3
"""Generate `src/formula_data.rs` from IronCalc's FormulaHelper `functions.json`.

The IronCalc web frontend ships a function catalogue (name, category, argument
list with per-argument descriptions, prose description, examples) that drives
its formula helper popup. The engine crate (ironcalc_base) does not export any
of that, so RDS vendors the catalogue as a generated Rust table.

Usage:
    python scripts/gen_formula_data.py

Input  : scripts/data/ironcalc-functions.json
Output : src/formula_data.rs

Re-run only when the upstream JSON changes; the generated file is committed so
`cargo build` needs no Python.
"""

from __future__ import annotations

import io
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "scripts", "data", "ironcalc-functions.json")
OUT = os.path.join(ROOT, "src", "formula_data.rs")

UPSTREAM = (
    "ironcalc/IronCalc: webapp/IronCalc/src/components/FormulaHelper/functions.json"
)


def esc(text: str) -> str:
    """Escape for a Rust string literal (keeps non-ASCII as-is)."""
    out = []
    for ch in text:
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            continue
        elif ch == "\t":
            out.append("\\t")
        else:
            out.append(ch)
    return "".join(out)


def ident(name: str) -> str:
    """`T.TEST` -> `T_TEST`, `SUMIFS` -> `SUMIFS`."""
    return "".join(c if c.isalnum() else "_" for c in name.upper())


def main() -> int:
    if not os.path.exists(SRC):
        print(f"missing input: {SRC}", file=sys.stderr)
        return 1

    with open(SRC, encoding="utf-8") as handle:
        raw = json.load(handle)

    entries = sorted(((key.upper(), value) for key, value in raw.items()), key=lambda kv: kv[0])

    body = io.StringIO()

    # Per-function argument slices and example slices, then the catalogue.
    for name, info in entries:
        tag = ident(name)

        args = info.get("args") or []
        body.write(f"static ARGS_{tag}: &[FnArg] = &[\n")
        for arg in args:
            arg_name = (arg[0] or "").strip()
            optional = arg_name.endswith("*")
            if optional:
                arg_name = arg_name[:-1]
            arg_type = (arg[1] or "") if len(arg) > 1 else ""
            arg_desc = (arg[2] or "") if len(arg) > 2 else ""
            body.write(
                '    FnArg { name: "%s", ty: "%s", desc: "%s", optional: %s },\n'
                % (esc(arg_name), esc(arg_type), esc(arg_desc), "true" if optional else "false")
            )
        body.write("];\n")

        examples = info.get("examples") or []
        body.write(f"static EXAMPLES_{tag}: &[&str] = &[\n")
        for example in examples:
            body.write('    "%s",\n' % esc(example))
        body.write("];\n\n")

    body.write("/// Catalogue of built-in functions, sorted by upper-case name.\n")
    body.write("pub static FUNCTIONS: &[FnInfo] = &[\n")
    for name, info in entries:
        tag = ident(name)
        body.write(
            '    FnInfo { name: "%s", category: %d, description: "%s", args: ARGS_%s, examples: EXAMPLES_%s },\n'
            % (
                esc(name),
                int(info.get("category") or 0),
                esc((info.get("description") or "").strip()),
                tag,
                tag,
            )
        )
    body.write("];\n")

    header = f'''//! Built-in function catalogue for the formula helper (batch 21).
//!
//! GENERATED FILE — do not edit by hand.
//! Source: {UPSTREAM}
//! Regenerate with: `python scripts/gen_formula_data.py`
//!
//! `ironcalc_base` computes which function argument the cursor sits in, but it
//! ships no signatures, prose or examples; the web frontend keeps those in
//! `functions.json` beside its `FormulaHelper` component. This table mirrors
//! that file so the Rust popup can render the same cards.

/// One argument of a built-in function.
pub struct FnArg {{
    /// Argument name as published upstream, without the optional marker.
    pub name: &'static str,
    /// Type hint shown next to the name ("number", "date", ...).
    pub ty: &'static str,
    /// One-line explanation of what the argument is for.
    pub desc: &'static str,
    /// Upstream marks an optional argument with a trailing `*`.
    pub optional: bool,
}}

/// One entry of the catalogue.
pub struct FnInfo {{
    /// Upper-case function name, e.g. `SUM`.
    pub name: &'static str,
    /// Numeric category used by the docs site (1..10).
    pub category: u8,
    /// Prose description shown under the signature.
    pub description: &'static str,
    /// Argument list, in order.
    pub args: &'static [FnArg],
    /// Usage examples, usually one or two sentences.
    pub examples: &'static [&'static str],
}}

'''

    with open(OUT, "w", encoding="utf-8", newline="\n") as handle:
        handle.write(header)
        handle.write(body.getvalue())

    print(f"wrote {OUT}: {len(entries)} functions, {os.path.getsize(OUT)} bytes")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
