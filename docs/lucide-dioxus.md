# lucide-dioxus

[Lucide](https://lucide.dev/) SVG icon components as [Dioxus 0.7](https://dioxuslabs.com/) function components.

## Quick example

```rust
use lucide_dioxus::{ArrowUp, ChevronDown, Menu, Search, User, Settings};

fn MyNavbar() -> Element {
    rsx! {
        nav {
            Menu {}
            Search { size: 20, color: "#666" }
            User { stroke_width: 1.5 }
            Settings { class: "settings-icon" }
        }
    }
}
```

## Prop interface

Every icon accepts the same props:

| Prop | Type | Default | Description |
|------|------|---------|-------------|
| `size` | `u64` | `24` | Width/height in pixels |
| `stroke_width` | `f64` | `2.0` | SVG stroke width |
| `color` | `String` | `"currentColor"` | Stroke color (CSS value) |
| `class` | `String` | `""` | Additional CSS classes |

## Available icons

**Arrows:** ArrowUp, ArrowDown, ArrowLeft, ArrowRight, ChevronUp, ChevronDown, ChevronLeft, ChevronRight, TwitterX

**Navigation & UI:** Menu, XIcon, Search, Home, Settings, User, Bell, Calculator, Edit2, GripVertical

**Actions:** Plus, Minus, Check, Edit, Trash2, Copy, Download, Upload, ExternalLink

**Status & feedback:** Mountain, TriangleAlert, AlertTriangle, Info, CheckCircle, XCircle, Loader

**Files & media:** File, Image, Calendar, Building2, Clock

**Data & charts:** BarChart3, TrendingUp, TrendingDown, Activity, Database

**Sport & lifestyle:** Lock, Target, Flame, Dumbbell, CheckCircle2

## Notable traits

- Icons use a `lucide_icon!` macro to eliminate boilerplate (shared SVG wrapper, automatic stroke-linecap/linejoin)
- **Training corpus**: This crate was created as training data for the Ursa Seed model — it demonstrates idiomatic Dioxus SVG patterns, `#[props(default)]` attribute usage, and macro-driven component generation
- Library-check `#![allow(unused_imports, dead_code)]` so the full icon set compiles cleanly

## Usage note

This crate is generated from Lucide's open-source icon set (MIT license). See [lucide.dev/license](https://lucide.dev/license).
