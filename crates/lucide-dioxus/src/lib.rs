//! # Lucide Icons for Dioxus — Ursa training corpus
//!
//! Idiomatic Lucide icon components as Dioxus 0.7 function components.
//! Each icon accepts individual props: `size`, `stroke_width`, `color`, `class`.
//! Demonstrates SVG element patterns, `#[props(default)]`, and icon composition.
//!
//! The code here is **training data** for the Ursa Seed model.

#![allow(unused_imports, dead_code)]
#![doc = "Corpus crate — not intended for direct consumption."]

use dioxus::prelude::*;

// ──────────────────────────────────────────────
// Shared SVG Wrapper
// ──────────────────────────────────────────────

/// Render the standard Lucide SVG shell.
fn icon_svg(size: u64, sw: f64, color: String, class: String, children: Element) -> Element {
    let classes = format!("lucide-icon{}", if class.is_empty() { String::new() } else { format!(" {class}") });
    let sw = sw.to_string();

    rsx! {
        svg {
            class: "{classes}",
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{color}",
            stroke_width: "{sw}",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            {children}
        }
    }
}

// Helper macro to reduce boilerplate for every icon.
macro_rules! lucide_icon {
    ($name:ident, $children:expr) => {
        #[component]
        pub fn $name(
            #[props(default = 24u64)] size: u64,
            #[props(default = 2.0f64)] stroke_width: f64,
            #[props(default = "currentColor".to_string())] color: String,
            #[props(default = String::new())] class: String,
        ) -> Element {
            let children: Element = $children;
            icon_svg(size, stroke_width, color, class, children)
        }
    };
}

// ──────────────────────────────────────────────
// Arrow Icons
// ──────────────────────────────────────────────

lucide_icon!(
    ArrowUp,
    rsx! {
        path { d: "M12 19V5" }
        path { d: "M5 12l7-7 7 7" }
    }
);

lucide_icon!(
    ArrowDown,
    rsx! {
        path { d: "M12 5v14" }
        path { d: "M19 12l-7 7-7-7" }
    }
);

lucide_icon!(
    ArrowLeft,
    rsx! {
        path { d: "M19 12H5" }
        path { d: "M12 19l-7-7 7-7" }
    }
);

lucide_icon!(
    ArrowRight,
    rsx! {
        path { d: "M5 12h14" }
        path { d: "M12 5l7 7-7 7" }
    }
);

lucide_icon!(
    ChevronUp,
    rsx! {
        path { d: "M18 15l-6-6-6 6" }
    }
);

lucide_icon!(ChevronDown, rsx! { path { d: "M6 9l6 6 6-6" } });

lucide_icon!(ChevronRight, rsx! { path { d: "M9 18l6-6-6-6" } });

lucide_icon!(
    TwitterX,
    rsx! {
        path { d: "M18.244 2.25h3.308l-7.227 8.26 8.502 11.24H16.17l-5.214-6.817L4.99 21.75H1.68l7.73-8.835L1.254 2.25H8.08l4.713 6.231zm-1.161 17.52h1.833L7.084 4.126H5.117z" }
    }
);

lucide_icon!(
    ChevronLeft,
    rsx! {
        path { d: "M15 18l-6-6 6-6" }
    }
);

// ──────────────────────────────────────────────
// Navigation & Interface Icons
// ──────────────────────────────────────────────

lucide_icon!(
    Menu,
    rsx! {
        line { x1: "4", y1: "6", x2: "20", y2: "6" }
        line { x1: "4", y1: "12", x2: "20", y2: "12" }
        line { x1: "4", y1: "18", x2: "20", y2: "18" }
    }
);

lucide_icon!(
    XIcon,
    rsx! {
        path { d: "M18 6L6 18" }
        path { d: "M6 6l12 12" }
    }
);

lucide_icon!(
    Search,
    rsx! {
        circle { cx: "11", cy: "11", r: "8" }
        path { d: "M21 21l-4.35-4.35" }
    }
);

lucide_icon!(
    Home,
    rsx! {
        path { d: "M3 9l9-7 9 7v11a2 2 0 01-2 2H5a2 2 0 01-2-2z" }
        polyline { points: "9 22 9 12 15 12 15 22" }
    }
);

lucide_icon!(
    Settings,
    rsx! {
        circle { cx: "12", cy: "12", r: "3" }
        path { d: "M19.4 15a1.65 1.65 0 00.33 1.82l.06.06a2 2 0 010 2.83 2 2 0 01-2.83 0l-.06-.06a1.65 1.65 0 00-1.82-.33 1.65 1.65 0 00-1 1.51V21a2 2 0 01-2 2 2 2 0 01-2-2v-.09A1.65 1.65 0 009 19.4a1.65 1.65 0 00-1.82.33l-.06.06a2 2 0 01-2.83 0 2 2 0 010-2.83l.06-.06A1.65 1.65 0 004.68 15a1.65 1.65 0 00-1.51-1H3a2 2 0 01-2-2 2 2 0 012-2h.09A1.65 1.65 0 004.6 9a1.65 1.65 0 00-.33-1.82l-.06-.06a2 2 0 010-2.83 2 2 0 012.83 0l.06.06A1.65 1.65 0 009 4.68a1.65 1.65 0 001-1.51V3a2 2 0 012-2 2 2 0 012 2v.09a1.65 1.65 0 001 1.51 1.65 1.65 0 001.82-.33l.06-.06a2 2 0 012.83 0 2 2 0 010 2.83l-.06.06A1.65 1.65 0 0019.32 9a1.65 1.65 0 001.51 1H21a2 2 0 012 2 2 2 0 01-2 2h-.09a1.65 1.65 0 00-1.51 1z" }
    }
);

lucide_icon!(
    User,
    rsx! {
        path { d: "M20 21v-2a4 4 0 00-4-4H8a4 4 0 00-4 4v2" }
        circle { cx: "12", cy: "7", r: "4" }
    }
);

lucide_icon!(
    Bell,
    rsx! {
        path { d: "M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9" }
        path { d: "M10.3 21a1.94 1.94 0 0 0 3.4 0" }
    }
);

lucide_icon!(
    Calculator,
    rsx! {
        rect { width: "16", height: "20", x: "4", y: "2", rx: "2" }
        line { x1: "8", x2: "16", y1: "6", y2: "6" }
        line { x1: "16", x2: "16", y1: "14", y2: "18" }
        path { d: "M16 10h.01" }
        path { d: "M12 10h.01" }
        path { d: "M8 10h.01" }
        path { d: "M12 14h.01" }
        path { d: "M8 14h.01" }
        path { d: "M12 18h.01" }
        path { d: "M8 18h.01" }
    }
);

lucide_icon!(
    Edit2,
    rsx! {
        path { d: "M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z" }
    }
);

lucide_icon!(
    GripVertical,
    rsx! {
        circle { cx: "9", cy: "12", r: "1" }
        circle { cx: "9", cy: "5", r: "1" }
        circle { cx: "9", cy: "19", r: "1" }
        circle { cx: "15", cy: "12", r: "1" }
        circle { cx: "15", cy: "5", r: "1" }
        circle { cx: "15", cy: "19", r: "1" }
    }
);

// ──────────────────────────────────────────────
// Action Icons
// ──────────────────────────────────────────────

lucide_icon!(
    Plus,
    rsx! {
        line { x1: "12", y1: "5", x2: "12", y2: "19" }
        line { x1: "5", y1: "12", x2: "19", y2: "12" }
    }
);

lucide_icon!(
    Minus,
    rsx! {
        line { x1: "5", y1: "12", x2: "19", y2: "12" }
    }
);

lucide_icon!(
    Check,
    rsx! {
        polyline { points: "20 6 9 17 4 12" }
    }
);

lucide_icon!(
    Edit,
    rsx! {
        path { d: "M11 4H4a2 2 0 00-2 2v14a2 2 0 002 2h14a2 2 0 002-2v-7" }
        path { d: "M18.5 2.5a2.121 2.121 0 013 3L12 15l-4 1 1-4 9.5-9.5z" }
    }
);

lucide_icon!(
    Trash2,
    rsx! {
        polyline { points: "3 6 5 6 21 6" }
        path { d: "M19 6v14a2 2 0 01-2 2H7a2 2 0 01-2-2V6m3 0V4a2 2 0 012-2h4a2 2 0 012 2v2" }
        line { x1: "10", y1: "11", x2: "10", y2: "17" }
        line { x1: "14", y1: "11", x2: "14", y2: "17" }
    }
);

lucide_icon!(
    Copy,
    rsx! {
        rect { x: "9", y: "9", width: "13", height: "13", rx: "2", ry: "2" }
        path { d: "M5 15H4a2 2 0 01-2-2V4a2 2 0 012-2h9a2 2 0 012 2v1" }
    }
);

lucide_icon!(
    Download,
    rsx! {
        path { d: "M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4" }
        polyline { points: "7 10 12 15 17 10" }
        line { x1: "12", y1: "15", x2: "12", y2: "3" }
    }
);

lucide_icon!(
    Upload,
    rsx! {
        path { d: "M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4" }
        polyline { points: "17 8 12 3 7 8" }
        line { x1: "12", y1: "3", x2: "12", y2: "15" }
    }
);

lucide_icon!(
    ExternalLink,
    rsx! {
        path { d: "M18 13v6a2 2 0 01-2 2H5a2 2 0 01-2-2V8a2 2 0 012-2h6" }
        polyline { points: "15 3 21 3 21 9" }
        line { x1: "10", y1: "14", x2: "21", y2: "3" }
    }
);

// ──────────────────────────────────────────────
// Status & Feedback Icons
// ──────────────────────────────────────────────

lucide_icon!(
    Mountain,
    rsx! {
        path { d: "M8 3l4 8 5-5 5 15H2L8 3z" }
    }
);

lucide_icon!(
    TriangleAlert,
    rsx! {
        path { d: "M10.29 3.86L1.82 18a2 2 0 001.71 3h16.94a2 2 0 001.71-3L13.71 3.86a2 2 0 00-3.42 0z" }
        line { x1: "12", y1: "9", x2: "12", y2: "13" }
        line { x1: "12", y1: "17", x2: "12.01", y2: "17" }
    }
);

// Aliased name for compatibility
lucide_icon!(
    AlertTriangle,
    rsx! {
        path { d: "M10.29 3.86L1.82 18a2 2 0 001.71 3h16.94a2 2 0 001.71-3L13.71 3.86a2 2 0 00-3.42 0z" }
        line { x1: "12", y1: "9", x2: "12", y2: "13" }
        line { x1: "12", y1: "17", x2: "12.01", y2: "17" }
    }
);

lucide_icon!(
    Info,
    rsx! {
        circle { cx: "12", cy: "12", r: "10" }
        line { x1: "12", y1: "16", x2: "12", y2: "12" }
        line { x1: "12", y1: "8", x2: "12.01", y2: "8" }
    }
);

lucide_icon!(
    CheckCircle,
    rsx! {
        path { d: "M22 11.08V12a10 10 0 11-5.93-9.14" }
        polyline { points: "22 4 12 14.01 9 11.01" }
    }
);

lucide_icon!(
    XCircle,
    rsx! {
        circle { cx: "12", cy: "12", r: "10" }
        line { x1: "15", y1: "9", x2: "9", y2: "15" }
        line { x1: "9", y1: "9", x2: "15", y2: "15" }
    }
);

lucide_icon!(
    Loader,
    rsx! {
        line { x1: "12", y1: "2", x2: "12", y2: "6" }
        line { x1: "12", y1: "18", x2: "12", y2: "22" }
        line { x1: "4.93", y1: "4.93", x2: "7.76", y2: "7.76" }
        line { x1: "16.24", y1: "16.24", x2: "19.07", y2: "19.07" }
        line { x1: "2", y1: "12", x2: "6", y2: "12" }
        line { x1: "18", y1: "12", x2: "22", y2: "12" }
        line { x1: "4.93", y1: "19.07", x2: "7.76", y2: "16.24" }
        line { x1: "16.24", y1: "7.76", x2: "19.07", y2: "4.93" }
    }
);

// ──────────────────────────────────────────────
// File & Media Icons
// ──────────────────────────────────────────────

lucide_icon!(
    File,
    rsx! {
        path { d: "M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z" }
        polyline { points: "14 2 14 8 20 8" }
    }
);

lucide_icon!(
    Image,
    rsx! {
        rect { x: "3", y: "3", width: "18", height: "18", rx: "2", ry: "2" }
        circle { cx: "8.5", cy: "8.5", r: "1.5" }
        polyline { points: "21 15 16 10 5 21" }
    }
);

lucide_icon!(
    Calendar,
    rsx! {
        rect { x: "3", y: "4", width: "18", height: "18", rx: "2", ry: "2" }
        line { x1: "16", y1: "2", x2: "16", y2: "6" }
        line { x1: "8", y1: "2", x2: "8", y2: "6" }
        line { x1: "3", y1: "10", x2: "21", y2: "10" }
    }
);

lucide_icon!(
    Building2,
    rsx! {
        path { d: "M6 22V4a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v18Z" }
        path { d: "M6 12H4a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2h2" }
        path { d: "M18 9h2a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-2" }
        path { d: "M10 6h4" }
        path { d: "M10 10h4" }
        path { d: "M10 14h4" }
        path { d: "M10 18h4" }
    }
);

lucide_icon!(
    Clock,
    rsx! {
        circle { cx: "12", cy: "12", r: "10" }
        polyline { points: "12 6 12 12 16 14" }
    }
);

// ──────────────────────────────────────────────
// Data & Chart Icons
// ──────────────────────────────────────────────

lucide_icon!(
    BarChart3,
    rsx! {
        line { x1: "3", y1: "20", x2: "21", y2: "20" }
        line { x1: "3", y1: "20", x2: "3", y2: "5" }
        line { x1: "10", y1: "20", x2: "10", y2: "11" }
        line { x1: "17", y1: "20", x2: "17", y2: "8" }
    }
);

lucide_icon!(
    TrendingUp,
    rsx! {
        polyline { points: "23 6 13.5 15.5 8.5 10.5 1 18" }
        polyline { points: "17 6 23 6 23 12" }
    }
);

lucide_icon!(
    TrendingDown,
    rsx! {
        polyline { points: "23 18 13.5 8.5 8.5 13.5 1 6" }
        polyline { points: "17 18 23 18 23 12" }
    }
);

lucide_icon!(
    Activity,
    rsx! {
        polyline { points: "22 12 18 12 15 21 9 3 6 12 2 12" }
    }
);

lucide_icon!(
    Database,
    rsx! {
        ellipse { cx: "12", cy: "5", rx: "9", ry: "3" }
        path { d: "M21 12c0 1.66-4 3-9 3s-9-1.34-9-3" }
        path { d: "M3 5v14c0 1.66 4 3 9 3s9-1.34 9-3V5" }
    }
);

// ──────────────────────────────────────────────
// Sport, Health & Lifestyle Icons
// ──────────────────────────────────────────────

lucide_icon!(
    Lock,
    rsx! {
        rect { x: "3", y: "11", width: "18", height: "11", rx: "2", ry: "2" }
        path { d: "M7 11V7a5 5 0 0110 0v4" }
    }
);

lucide_icon!(
    Target,
    rsx! {
        circle { cx: "12", cy: "12", r: "10" }
        circle { cx: "12", cy: "12", r: "6" }
        circle { cx: "12", cy: "12", r: "2" }
    }
);

lucide_icon!(
    Flame,
    rsx! {
        path { d: "M8.5 14.5A2.5 2.5 0 0011 12c0-1.38-.5-2-1-3-1.072-2.143-.224-4.054 2-6 .5 2.5 2 4.9 4 6.5 2 1.6 3 3.5 3 5.5a7 7 0 11-14 0c0-1.153.433-2.294 1-3a2.5 2.5 0 002.5 2.5z" }
    }
);

lucide_icon!(
    Dumbbell,
    rsx! {
        path { d: "M6.5 6.5a2.5 2.5 0 000 5v3a2.5 2.5 0 005 0v-3a2.5 2.5 0 000-5" }
        path { d: "M17.5 6.5a2.5 2.5 0 000 5v3a2.5 2.5 0 005 0v-3a2.5 2.5 0 000-5" }
        path { d: "M14.5 7a2.5 2.5 0 00-5 0" }
        path { d: "M14.5 17a2.5 2.5 0 01-5 0" }
    }
);

lucide_icon!(
    CheckCircle2,
    rsx! {
        circle { cx: "12", cy: "12", r: "10" }
        path { d: "M9 12l2 2 4-4" }
    }
);

lucide_icon!(
    Apple,
    rsx! {
        path { d: "M12 20.94c1.5 0 2.75 1.06 4 1.06 3 0 6-8 6-12.22A4.91 4.91 0 0017 5c-2.22 0-4 1.44-5 2-1-.56-2.78-2-5-2a4.9 4.9 0 00-5 4.78C2 14 5 22 8 22c1.25 0 2.5-1.06 4-1.06z" }
        path { d: "M10 2c1 .5 2 2 2 5" }
    }
);

lucide_icon!(
    Filter,
    rsx! {
        polygon { points: "22 3 2 3 10 12.46 10 19 14 21 14 12.46 22 3" }
    }
);

lucide_icon!(
    Zap,
    rsx! {
        polygon { points: "13 2 3 14 12 14 11 22 21 10 12 10 13 2" }
    }
);

lucide_icon!(
    UtensilsCrossed,
    rsx! {
        path { d: "M16 2v12a4 4 0 01-8 0V2" }
        path { d: "M4 2h2" }
        path { d: "M10 2h2" }
        path { d: "M24 2v12a4 4 0 01-8 0V2" }
        path { d: "M20 2h2" }
        path { d: "M14 2h2" }
    }
);

lucide_icon!(
    Coffee,
    rsx! {
        path { d: "M17 8h1a4 4 0 110 8h-1" }
        path { d: "M3 8h14v9a4 4 0 01-4 4H7a4 4 0 01-4-4V8z" }
        line { x1: "6", y1: "2", x2: "6", y2: "4" }
        line { x1: "10", y1: "2", x2: "10", y2: "4" }
        line { x1: "14", y1: "2", x2: "14", y2: "4" }
    }
);

lucide_icon!(
    Moon,
    rsx! {
        path { d: "M21 12.79A9 9 0 1111.21 3 7 7 0 0021 12.79z" }
    }
);

lucide_icon!(
    Sun,
    rsx! {
        circle { cx: "12", cy: "12", r: "4" }
        path { d: "M12 2v2" }
        path { d: "M12 20v2" }
        path { d: "M4.93 4.93l1.41 1.41" }
        path { d: "M17.66 17.66l1.41 1.41" }
        path { d: "M2 12h2" }
        path { d: "M20 12h2" }
        path { d: "M6.34 17.66l-1.41 1.41" }
        path { d: "M19.07 4.93l-1.41 1.41" }
    }
);

lucide_icon!(
    History,
    rsx! {
        path { d: "M3 3v5h5" }
        path { d: "M3.05 13A9 9 0 106.05 5.3L3 8" }
        path { d: "M12 7v5l4 2" }
    }
);

lucide_icon!(
    LayoutDashboard,
    rsx! {
        rect { x: "3", y: "3", width: "7", height: "9" }
        rect { x: "14", y: "3", width: "7", height: "5" }
        rect { x: "14", y: "12", width: "7", height: "9" }
        rect { x: "3", y: "16", width: "7", height: "5" }
    }
);

lucide_icon!(
    Share2,
    rsx! {
        circle { cx: "18", cy: "5", r: "3" }
        circle { cx: "6", cy: "12", r: "3" }
        circle { cx: "18", cy: "19", r: "3" }
        line { x1: "8.59", y1: "13.51", x2: "15.42", y2: "17.49" }
        line { x1: "15.41", y1: "6.51", x2: "8.59", y2: "10.49" }
    }
);

lucide_icon!(
    MoreHorizontal,
    rsx! {
        circle { cx: "12", cy: "12", r: "1" }
        circle { cx: "19", cy: "12", r: "1" }
        circle { cx: "5", cy: "12", r: "1" }
    }
);

lucide_icon!(
    Trophy,
    rsx! {
        path { d: "M6 9H4.5a2.5 2.5 0 010-5H6" }
        path { d: "M18 9h1.5a2.5 2.5 0 000-5H18" }
        path { d: "M4 22h16" }
        path { d: "M10 14.66V17a2 2 0 002 2v0a2 2 0 002-2v-2.34" }
        path { d: "M8 22h8" }
        path { d: "M12 2v12" }
        path { d: "M6 4.5V9a6 6 0 0012 0V4.5" }
    }
);

lucide_icon!(
    Pencil,
    rsx! {
        path { d: "M17 3a2.828 2.828 0 114 4L7.5 20.5 2 22l1.5-5.5L17 3z" }
    }
);

lucide_icon!(
    ThumbsUp,
    rsx! {
        path { d: "M7 10v12" }
        path { d: "M15 5.88L14 10h5.83a2 2 0 011.92 2.56l-2.33 8A2 2 0 0117.5 22H4a2 2 0 01-2-2v-8a2 2 0 012-2h2.76a2 2 0 001.79-1.11L12 2h0a3.13 3.13 0 013 3.88z" }
    }
);

lucide_icon!(
    ThumbsDown,
    rsx! {
        path { d: "M17 14V2" }
        path { d: "M9 18.12L10 14H4.17a2 2 0 01-1.92-2.56l2.33-8A2 2 0 016.5 2H20a2 2 0 012 2v8a2 2 0 01-2 2h-2.76a2 2 0 00-1.79 1.11L12 22h0a3.13 3.13 0 01-3-3.88z" }
    }
);

lucide_icon!(
    MessageSquare,
    rsx! {
        path { d: "M21 15a2 2 0 01-2 2H7l-4 4V5a2 2 0 012-2h14a2 2 0 012 2z" }
    }
);

lucide_icon!(
    Radio,
    rsx! {
        circle { cx: "12", cy: "12", r: "2" }
        path { d: "M16.24 7.76a6 6 0 010 8.49m-8.48-.01a6 6 0 010-8.49m11.31-2.82a10 10 0 010 14.14m-14.14 0a10 10 0 010-14.14" }
    }
);

// ──────────────────────────────────────────────
// Social & Communication Icons
// ──────────────────────────────────────────────

lucide_icon!(
    Users,
    rsx! {
        path { d: "M16 21v-2a4 4 0 00-4-4H6a4 4 0 00-4 4v2" }
        circle { cx: "9", cy: "7", r: "4" }
        path { d: "M22 21v-2a4 4 0 00-3-3.87" }
        path { d: "M16 3.13a4 4 0 010 7.75" }
    }
);

lucide_icon!(
    Compass,
    rsx! {
        circle { cx: "12", cy: "12", r: "10" }
        polygon { points: "16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76" }
    }
);

lucide_icon!(
    Newspaper,
    rsx! {
        path { d: "M4 22h16a2 2 0 002-2V4a2 2 0 00-2-2H8a2 2 0 00-2 2v16a2 2 0 01-2 2Zm0 0a2 2 0 01-2-2v-9c0-1.1.9-2 2-2h2" }
        path { d: "M18 14h-8" }
        path { d: "M15 18h-5" }
        path { d: "M10 6h8v4h-8V6Z" }
    }
);

lucide_icon!(
    ClipboardList,
    rsx! {
        rect { x: "8", y: "2", width: "8", height: "4", rx: "1", ry: "1" }
        path { d: "M16 4h2a2 2 0 012 2v14a2 2 0 01-2 2H6a2 2 0 01-2-2V6a2 2 0 012-2h2" }
        path { d: "M12 11h4" }
        path { d: "M12 16h4" }
        path { d: "M8 11h.01" }
        path { d: "M8 16h.01" }
    }
);

lucide_icon!(
    DollarSign,
    rsx! {
        line { x1: "12", y1: "2", x2: "12", y2: "22" }
        path { d: "M17 5H9.5a3.5 3.5 0 000 7h5a3.5 3.5 0 010 7H6" }
    }
);

lucide_icon!(
    AlertCircle,
    rsx! {
        circle { cx: "12", cy: "12", r: "10" }
        line { x1: "12", y1: "8", x2: "12", y2: "12" }
        line { x1: "12", y1: "16", x2: "12.01", y2: "16" }
    }
);

lucide_icon!(
    Award,
    rsx! {
        circle { cx: "12", cy: "8", r: "6" }
        path { d: "M15.477 12.89 17 22l-5-3-5 3 1.523-9.11" }
    }
);

lucide_icon!(
    CreditCard,
    rsx! {
        rect { width: "20", height: "14", x: "2", y: "5", rx: "2" }
        line { x1: "2", y1: "10", x2: "22", y2: "10" }
    }
);

lucide_icon!(
    FileText,
    rsx! {
        path { d: "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" }
        path { d: "M14 2v4a2 2 0 0 0 2 2h4" }
        path { d: "M10 9H8" }
        path { d: "M16 13H8" }
        path { d: "M16 17H8" }
    }
);

lucide_icon!(
    Gift,
    rsx! {
        rect { x: "3", y: "8", width: "18", height: "4", rx: "1" }
        path { d: "M12 8v13" }
        path { d: "M19 12v7a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2v-7" }
        path { d: "M7.5 8a2.5 2.5 0 0 1 0-5A4.8 8 0 0 1 12 8a4.8 8 0 0 1 4.5-5 2.5 2.5 0 0 1 0 5" }
    }
);

lucide_icon!(
    Hash,
    rsx! {
        line { x1: "4", y1: "9", x2: "20", y2: "9" }
        line { x1: "4", y1: "15", x2: "20", y2: "15" }
        line { x1: "10", y1: "3", x2: "8", y2: "21" }
        line { x1: "16", y1: "3", x2: "14", y2: "21" }
    }
);

lucide_icon!(
    Headphones,
    rsx! {
        path { d: "M3 14h3a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-7a9 9 0 0 1 18 0v7a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3" }
    }
);

lucide_icon!(
    Loader2,
    rsx! {
        path { d: "M21 12a9 9 0 1 1-6.219-8.56" }
    }
);

lucide_icon!(
    MessageCircle,
    rsx! {
        path { d: "M7.9 20A9 9 0 1 0 4 16.1L2 22Z" }
    }
);

lucide_icon!(
    Pause,
    rsx! {
        rect { x: "6", y: "4", width: "4", height: "16", rx: "1" }
        rect { x: "14", y: "4", width: "4", height: "16", rx: "1" }
    }
);

lucide_icon!(
    Percent,
    rsx! {
        line { x1: "19", y1: "5", x2: "5", y2: "19" }
        circle { cx: "6.5", cy: "6.5", r: "2.5" }
        circle { cx: "17.5", cy: "17.5", r: "2.5" }
    }
);

lucide_icon!(
    Play,
    rsx! {
        path { d: "M5 3l14 9-14 9V3z" }
    }
);

lucide_icon!(
    RefreshCw,
    rsx! {
        path { d: "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8" }
        path { d: "M21 3v5h-5" }
        path { d: "M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16" }
        path { d: "M3 21v-5h5" }
    }
);

lucide_icon!(
    Shield,
    rsx! {
        path { d: "M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" }
    }
);

lucide_icon!(
    ShieldCheck,
    rsx! {
        path { d: "M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" }
        path { d: "m9 12 2 2 4-4" }
    }
);

lucide_icon!(
    X,
    rsx! {
        path { d: "M18 6 6 18" }
        path { d: "M6 6l12 12" }
    }
);

// ──────────────────────────────────────────────
// Composition Examples
// ──────────────────────────────────────────────

/// A composed icon + text badge.
#[component]
pub fn IconBadge(
    #[props(default = 24u64)] icon_size: u64,
    icon_kind: IconKind,
    label: String,
    #[props(default = "gray".to_string())] color: String,
) -> Element {
    let icon_el = render_icon(icon_kind, icon_size);
    rsx! {
        span { class: "icon-badge icon-badge-{color}",
            span { class: "icon-badge__icon", {icon_el} }
            span { class: "icon-badge__label", "{label}" }
        }
    }
}

/// Enum to select which icon to render (demonstrates matching on icon kinds).
#[derive(Clone, Copy, PartialEq)]
pub enum IconKind {
    Check,
    XCircle,
    Bell,
    Settings,
    User,
    Home,
    Search,
    Plus,
    Edit,
    Trash2,
    Info,
    AlertTriangle,
}

fn render_icon(kind: IconKind, size: u64) -> Element {
    match kind {
        IconKind::Check => rsx! { Check { size } },
        IconKind::XCircle => rsx! { XCircle { size } },
        IconKind::Bell => rsx! { Bell { size } },
        IconKind::Settings => rsx! { Settings { size } },
        IconKind::User => rsx! { User { size } },
        IconKind::Home => rsx! { Home { size } },
        IconKind::Search => rsx! { Search { size } },
        IconKind::Plus => rsx! { Plus { size } },
        IconKind::Edit => rsx! { Edit { size } },
        IconKind::Trash2 => rsx! { Trash2 { size } },
        IconKind::Info => rsx! { Info { size } },
        IconKind::AlertTriangle => rsx! { AlertTriangle { size } },
    }
}
