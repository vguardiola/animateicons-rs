#!/usr/bin/env python3
"""Generate Rust icon definitions for animateicons-core from extracted AnimateIcons JSON."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path
from typing import Any


def parse_num(val: Any, default: float = 0.0) -> float:
    if isinstance(val, (int, float)):
        return float(val)
    if isinstance(val, str):
        m = re.match(r"^\s*([-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?)", val)
        if m:
            return float(m.group(1))
    return default


def fmt_f32(v: float) -> str:
    s = f"{v:.4f}".rstrip("0").rstrip(".")
    if "." not in s:
        s += ".0"
    return s


def fmt_f64(v: float) -> str:
    s = f"{v:.4f}".rstrip("0").rstrip(".")
    if "." not in s:
        s += ".0"
    return s


def rust_str(s: str) -> str:
    escaped = s.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


def to_pascal(name: str) -> str:
    parts = re.split(r"[^a-zA-Z0-9]+", name)
    return "".join(p[:1].upper() + p[1:] for p in parts if p)


def to_const_name(lib: str, name: str) -> str:
    prefix = "LU" if lib == "lucide" else "HU"
    clean = re.sub(r"[^a-zA-Z0-9]+", "_", name).strip("_").upper()
    return f"{prefix}_{clean}"


def to_variant_name(lib: str, name: str) -> str:
    prefix = "Lu" if lib == "lucide" else "Hu"
    return f"{prefix}{to_pascal(name)}"


def parse_easing(ease: Any) -> str:
    if isinstance(ease, str):
        return {
            "linear": "Easing::Linear",
            "easeIn": "Easing::EaseIn",
            "easeOut": "Easing::EaseOut",
            "easeInOut": "Easing::EaseInOut",
        }.get(ease, "Easing::EaseInOut")
    if isinstance(ease, list):
        if len(ease) == 4 and all(isinstance(x, (int, float)) for x in ease):
            return (
                f"Easing::CubicBezier({fmt_f32(ease[0])}, {fmt_f32(ease[1])}, "
                f"{fmt_f32(ease[2])}, {fmt_f32(ease[3])})"
            )
        if ease and isinstance(ease[0], str):
            return parse_easing(ease[-1])
    return "Easing::EaseInOut"


def parse_origin(style: dict[str, Any] | None) -> str:
    if not style:
        return "Origin::Center"

    tbox = str(style.get("transformBox", ""))
    ox = style.get("originX")
    oy = style.get("originY")
    if ox is not None or oy is not None:
        ox_s = str(ox) if ox is not None else "50%"
        oy_s = str(oy) if oy is not None else "50%"
        if tbox == "view-box" or ("px" in ox_s) or ("px" in oy_s):
            return f"Origin::ViewBox({fmt_f64(parse_num(ox_s, 12.0))}, {fmt_f64(parse_num(oy_s, 12.0))})"
        fx = parse_num(ox_s, 50.0) / 100.0 if "%" in ox_s else parse_num(ox_s, 0.5)
        fy = parse_num(oy_s, 50.0) / 100.0 if "%" in oy_s else parse_num(oy_s, 0.5)
        return f"Origin::BBox({fmt_f64(fx)}, {fmt_f64(fy)})"

    to = style.get("transformOrigin")
    if isinstance(to, str) and to.strip():
        tokens = to.strip().split()
        if len(tokens) == 1:
            tokens = [tokens[0], "center"]
        if any("px" in t for t in tokens):
            return f"Origin::ViewBox({fmt_f64(parse_num(tokens[0], 12.0))}, {fmt_f64(parse_num(tokens[1], 12.0))})"

        def tok_to_frac(tok: str, is_y: bool) -> float:
            if tok == "center":
                return 0.5
            if tok in ("left", "top"):
                return 0.0
            if tok in ("right", "bottom"):
                return 1.0
            if "%" in tok:
                return parse_num(tok, 50.0) / 100.0
            return parse_num(tok, 0.5)

        # Handle "top center" where vertical keyword comes first
        t0, t1 = tokens[0], tokens[1]
        if t0 in ("top", "bottom") and t1 in ("left", "right", "center"):
            fx = tok_to_frac(t1, False)
            fy = tok_to_frac(t0, True)
        else:
            fx = tok_to_frac(t0, False)
            fy = tok_to_frac(t1, True)
        return f"Origin::BBox({fmt_f64(fx)}, {fmt_f64(fy)})"

    return "Origin::Center"


PROP_MAP = [
    ("x", "with_x", 0.0),
    ("y", "with_y", 0.0),
    ("rotate", "with_rotate", 0.0),
    ("scale", "with_scale", 1.0),
    ("scaleX", "with_scale_x", 1.0),
    ("scaleY", "with_scale_y", 1.0),
    ("skewX", "with_skew_x", 0.0),
    ("skewY", "with_skew_y", 0.0),
    ("opacity", "with_opacity", 1.0),
    ("strokeDashoffset", "with_stroke_dashoffset", 0.0),
    ("pathLength", "with_path_length", 1.0),
]


def build_anim_expr(node: dict[str, Any]) -> str | None:
    animate = node.get("animate")
    if not isinstance(animate, dict):
        return None
    normal = node.get("normal") if isinstance(node.get("normal"), dict) else {}
    transition = animate.get("transition") if isinstance(animate.get("transition"), dict) else {}

    base_dur = parse_num(transition.get("duration"), 0.6)
    base_delay = parse_num(transition.get("delay"), 0.0)
    base_ease = parse_easing(transition.get("ease"))
    base_times = transition.get("times") if isinstance(transition.get("times"), list) else None

    calls: list[str] = []
    origin = parse_origin(node.get("style"))
    if origin != "Origin::Center":
        calls.append(f".with_origin({origin})")

    has_track = False
    for js_key, method, default_normal in PROP_MAP:
        if js_key not in animate:
            continue
        raw = animate[js_key]
        if isinstance(raw, list):
            kfs = [parse_num(v, default_normal) for v in raw]
        elif isinstance(raw, (int, float, str)):
            start = parse_num(normal.get(js_key), default_normal)
            end = parse_num(raw, default_normal)
            kfs = [start, end]
        else:
            continue
        if not kfs:
            continue

        prop_t = transition.get(js_key) if isinstance(transition.get(js_key), dict) else {}
        dur = parse_num(prop_t.get("duration"), base_dur)
        delay = parse_num(prop_t.get("delay"), base_delay)
        ease = parse_easing(prop_t.get("ease")) if "ease" in prop_t else base_ease
        times = prop_t.get("times") if isinstance(prop_t.get("times"), list) else base_times

        kf_str = ", ".join(fmt_f32(v) for v in kfs)
        track = f"Track::new(&[{kf_str}], {fmt_f32(dur)}, {ease})"
        if times and len(times) == len(kfs):
            t_str = ", ".join(fmt_f32(parse_num(t, 0.0)) for t in times)
            track += f".with_times(&[{t_str}])"
        if delay > 1e-5:
            track += f".with_delay({fmt_f32(delay)})"

        calls.append(f".{method}({track})")
        has_track = True

    if not has_track:
        return None
    return "NodeAnimation::new()" + "".join(calls)


def points_to_svg_path(points_str: str, closed: bool) -> str:
    nums = re.findall(r"[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?", points_str)
    pairs = [(nums[i], nums[i + 1]) for i in range(0, len(nums) - 1, 2)]
    if not pairs:
        return ""
    parts = [f"M{pairs[0][0]} {pairs[0][1]}"]
    for x, y in pairs[1:]:
        parts.append(f"L{x} {y}")
    if closed:
        parts.append("Z")
    return " ".join(parts)


def build_node_expr(node: dict[str, Any]) -> str | None:
    tag = node.get("tag", "")
    attrs = node.get("attrs") or {}
    anim = build_anim_expr(node)

    if tag in ("defs", "clipPath"):
        return None

    if tag == "g":
        children = [c for c in (build_node_expr(ch) for ch in (node.get("children") or [])) if c]
        if not children:
            return None
        anim_s = f"Some({anim})" if anim else "None"
        return f"Node::Group {{ anim: {anim_s}, children: &[{', '.join(children)}] }}"

    shape_expr: str | None = None
    if tag == "path":
        d = str(attrs.get("d", "")).strip()
        if not d:
            return None
        shape_expr = f"ShapeKind::Path({rust_str(d)})"
    elif tag == "circle":
        cx = fmt_f64(parse_num(attrs.get("cx"), 0.0))
        cy = fmt_f64(parse_num(attrs.get("cy"), 0.0))
        r = fmt_f64(parse_num(attrs.get("r"), 0.0))
        shape_expr = f"ShapeKind::Circle {{ cx: {cx}, cy: {cy}, r: {r} }}"
    elif tag == "ellipse":
        cx = fmt_f64(parse_num(attrs.get("cx"), 0.0))
        cy = fmt_f64(parse_num(attrs.get("cy"), 0.0))
        rx = fmt_f64(parse_num(attrs.get("rx"), 0.0))
        ry = fmt_f64(parse_num(attrs.get("ry"), 0.0))
        shape_expr = f"ShapeKind::Ellipse {{ cx: {cx}, cy: {cy}, rx: {rx}, ry: {ry} }}"
    elif tag == "rect":
        x = fmt_f64(parse_num(attrs.get("x"), 0.0))
        y = fmt_f64(parse_num(attrs.get("y"), 0.0))
        w = fmt_f64(parse_num(attrs.get("width"), 0.0))
        h = fmt_f64(parse_num(attrs.get("height"), 0.0))
        rx = fmt_f64(parse_num(attrs.get("rx"), 0.0))
        ry = fmt_f64(parse_num(attrs.get("ry"), parse_num(attrs.get("rx"), 0.0)))
        shape_expr = f"ShapeKind::Rect {{ x: {x}, y: {y}, width: {w}, height: {h}, rx: {rx}, ry: {ry} }}"
    elif tag == "line":
        x1 = fmt_f64(parse_num(attrs.get("x1"), 0.0))
        y1 = fmt_f64(parse_num(attrs.get("y1"), 0.0))
        x2 = fmt_f64(parse_num(attrs.get("x2"), 0.0))
        y2 = fmt_f64(parse_num(attrs.get("y2"), 0.0))
        shape_expr = f"ShapeKind::Line {{ x1: {x1}, y1: {y1}, x2: {x2}, y2: {y2} }}"
    elif tag in ("polyline", "polygon"):
        d = points_to_svg_path(str(attrs.get("points", "")), closed=(tag == "polygon"))
        if not d:
            return None
        shape_expr = f"ShapeKind::Path({rust_str(d)})"
    else:
        return None

    fill_attr = str(attrs.get("fill", "none")).strip().lower()
    stroke_attr = str(attrs.get("stroke", "currentColor")).strip().lower()
    filled = fill_attr not in ("", "none", "transparent")
    stroked = stroke_attr != "none"

    dash_raw = attrs.get("stroke-dasharray")
    dash_s = f"Some({fmt_f64(parse_num(dash_raw, 0.0))})" if dash_raw is not None and parse_num(dash_raw, 0.0) > 0.0 else "None"
    anim_s = f"Some({anim})" if anim else "None"

    return (
        f"Node::Shape {{ shape: {shape_expr}, filled: {'true' if filled else 'false'}, "
        f"stroked: {'true' if stroked else 'false'}, stroke_dasharray: {dash_s}, anim: {anim_s} }}"
    )


def build_icon_const(entry: dict[str, Any]) -> tuple[str, str, str, str]:
    lib = entry["library"]
    name = entry["name"]
    data = entry["data"]
    prefix_id = "lu" if lib == "lucide" else "hu"
    icon_id = f"{prefix_id}-{name}"
    const_name = to_const_name(lib, name)
    variant_name = to_variant_name(lib, name)

    attrs = data.get("attrs") or {}
    vb_parts = str(attrs.get("viewBox", "0 0 24 24")).split()
    vb = parse_num(vb_parts[2], 24.0) if len(vb_parts) >= 3 else 24.0
    default_sw = 2.0 if lib == "lucide" else 1.5
    sw = parse_num(attrs.get("stroke-width"), default_sw)

    root_anim = build_anim_expr(data)
    root_anim_s = f"Some({root_anim})" if root_anim else "None"

    children = [c for c in (build_node_expr(ch) for ch in (data.get("children") or [])) if c]

    code = (
        f"pub const {const_name}: IconDef = IconDef {{\n"
        f"    id: {rust_str(icon_id)},\n"
        f"    name: {rust_str(name)},\n"
        f"    view_box: {fmt_f64(vb)},\n"
        f"    stroke_width: {fmt_f64(sw)},\n"
        f"    root_anim: {root_anim_s},\n"
        f"    children: &[{', '.join(children)}],\n"
        f"}};\n"
    )
    return variant_name, const_name, icon_id, code


def main() -> None:
    if len(sys.argv) != 3:
        print("Usage: generate_icons.py <all-icons.json> <output-dir>", file=sys.stderr)
        sys.exit(1)

    in_path = Path(sys.argv[1])
    out_dir = Path(sys.argv[2])
    out_dir.mkdir(parents=True, exist_ok=True)

    with in_path.open("r", encoding="utf-8") as f:
        entries = json.load(f)

    by_lib: dict[str, list[tuple[str, str, str, str]]] = {"lucide": [], "huge": []}
    for entry in entries:
        lib = entry["library"]
        if lib in by_lib:
            by_lib[lib].append(build_icon_const(entry))

    header = (
        "//! Auto-generated by `tools/generate_icons.py` from AnimateIcons.\n"
        "#![allow(missing_docs)]\n\n"
        "use crate::anim::{NodeAnimation, Origin, Track};\n"
        "use crate::easing::Easing;\n"
        "use crate::svg::{IconDef, Node, ShapeKind};\n\n"
    )

    for lib, items in by_lib.items():
        lib_file = out_dir / f"{lib}.rs"
        with lib_file.open("w", encoding="utf-8") as f:
            f.write(header)
            for _, _, _, code in items:
                f.write(code)
        print(f"Wrote {len(items)} icons -> {lib_file}")

    # Generate mod.rs with Icon enum, Library enum, ALL, from_id, search
    mod_lines: list[str] = [
        "//! Auto-generated catalog of all AnimateIcons (Lucide & Huge).",
        "",
        '#[cfg(feature = "lucide")]',
        "pub mod lucide;",
        '#[cfg(feature = "huge")]',
        "pub mod huge;",
        "",
        "use crate::svg::IconDef;",
        "",
        "/// Source icon library.",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]",
        "pub enum Library {",
        "    /// Lucide icon set (999 icons, `stroke-width = 2.0`).",
        "    Lucide,",
        "    /// HugeIcons set (501 icons, `stroke-width = 1.5`).",
        "    Huge,",
        "}",
        "",
        "impl Library {",
        "    /// Short human-readable label.",
        "    #[must_use]",
        "    pub const fn label(self) -> &'static str {",
        "        match self {",
        '            Self::Lucide => "Lucide",',
        '            Self::Huge => "Huge",',
        "        }",
        "    }",
        "}",
        "",
        "/// Every animated icon available in the enabled feature set.",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]",
        "#[allow(missing_docs)]",
        "pub enum Icon {",
    ]

    for lib in ("lucide", "huge"):
        for variant, _, _, _ in by_lib[lib]:
            mod_lines.append(f'    #[cfg(feature = "{lib}")]')
            mod_lines.append(f"    {variant},")

    mod_lines.extend([
        "}",
        "",
        "impl Icon {",
        "    /// All enabled icons in deterministic order.",
        "    pub const ALL: &'static [Self] = &[",
    ])
    for lib in ("lucide", "huge"):
        for variant, _, _, _ in by_lib[lib]:
            mod_lines.append(f'        #[cfg(feature = "{lib}")]')
            mod_lines.append(f"        Self::{variant},")
    mod_lines.append("    ];")
    mod_lines.append("")

    # def()
    mod_lines.extend([
        "    /// Returns the static SVG + keyframe definition for this icon.",
        "    #[must_use]",
        "    pub const fn def(self) -> &'static IconDef {",
        "        match self {",
    ])
    for lib in ("lucide", "huge"):
        for variant, const_name, _, _ in by_lib[lib]:
            mod_lines.append(f'            #[cfg(feature = "{lib}")]')
            mod_lines.append(f"            Self::{variant} => &{lib}::{const_name},")
    mod_lines.extend([
        "        }",
        "    }",
        "",
        "    /// Returns the source library (`Lucide` or `Huge`).",
        "    #[must_use]",
        "    pub const fn library(self) -> Library {",
        "        match self {",
    ])
    for lib in ("lucide", "huge"):
        lib_enum = "Library::Lucide" if lib == "lucide" else "Library::Huge"
        for variant, _, _, _ in by_lib[lib]:
            mod_lines.append(f'            #[cfg(feature = "{lib}")]')
            mod_lines.append(f"            Self::{variant} => {lib_enum},")
    mod_lines.extend([
        "        }",
        "    }",
        "",
        "    /// Returns the registry ID (e.g. `\"lu-bell-ring\"` or `\"hu-bell-ring\"`).",
        "    #[must_use]",
        "    pub const fn id(self) -> &'static str {",
        "        self.def().id",
        "    }",
        "",
        "    /// Returns the short icon name (e.g. `\"bell-ring\"`).",
        "    #[must_use]",
        "    pub const fn name(self) -> &'static str {",
        "        self.def().name",
        "    }",
        "",
        "    /// Looks up an icon by its registry ID (e.g. `\"lu-settings\"`) or short name.",
        "    #[must_use]",
        "    pub fn from_id(id: &str) -> Option<Self> {",
        "        Self::ALL",
        "            .iter()",
        "            .copied()",
        "            .find(|icon| icon.id() == id || icon.name() == id)",
        "    }",
        "",
        "    /// Returns an iterator over all icons matching `query` (case-insensitive substring).",
        "    pub fn search(query: &str) -> impl Iterator<Item = Self> + '_ {",
        "        let q = query.trim().to_ascii_lowercase();",
        "        Self::ALL.iter().copied().filter(move |icon| {",
        "            q.is_empty() || icon.name().contains(&q) || icon.id().contains(&q)",
        "        })",
        "    }",
        "}",
        "",
    ])

    mod_file = out_dir / "mod.rs"
    mod_file.write_text("\n".join(mod_lines), encoding="utf-8")
    total = sum(len(v) for v in by_lib.values())
    print(f"Wrote mod.rs with {total} total Icon variants -> {mod_file}")


if __name__ == "__main__":
    main()
