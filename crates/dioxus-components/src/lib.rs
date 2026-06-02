//! # Dioxus Components
//!
//! Reusable, idiomatic Dioxus 0.7 UI component patterns.
//! Each component demonstrates a different pattern: props, rsx, event handling,
//! conditional rendering, fragments, children, hooks, and signals.
//!
//! Components include Button, Card, Modal, DataTable, Form, Navbar, Tabs,
//! Toast, Dropdown, SearchInput, Pagination, Skeleton, Badge, Tooltip,
//! Accordion, and Breadcrumb.

#![allow(unused_imports, dead_code)]

use dioxus::prelude::*;

// ──────────────────────────────────────────────
// 1. Basic Components
// ──────────────────────────────────────────────

/// Primary action button with optional loading state.
///
/// Demonstrates: optional props, conditional classes, event handler passthrough.
#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default = false)] loading: bool,
    #[props(default = false)] disabled: bool,
    #[props(default = "button".to_string())] r#type: String,
    #[props(default)] class: String,
    on_click: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let classes = format!("btn btn-{variant}{}", if loading { " btn--loading" } else { "" },);
    let classes = if class.is_empty() { classes } else { format!("{classes} {class}") };

    rsx! {
        button {
            class: "{classes}",
            disabled: disabled || loading,
            r#type: r#type,
            onclick: move |ev| {
                if let Some(handler) = &on_click {
                    handler.call(ev);
                }
            },
            if loading {
                span { class: "btn__spinner", "⟳" }
            }
            {children}
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Ghost,
    Danger,
}

impl std::fmt::Display for ButtonVariant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Primary => write!(f, "primary"),
            Self::Secondary => write!(f, "secondary"),
            Self::Ghost => write!(f, "ghost"),
            Self::Danger => write!(f, "danger"),
        }
    }
}

/// Simple badge / tag pill.
#[component]
pub fn Badge(
    #[props(default = "gray".to_string())] color: String,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let class = if class.is_empty() { format!("badge badge-{color}") } else { format!("badge badge-{color} {class}") };
    rsx! {
        span { class: "{class}", {children} }
    }
}

/// Card container with optional header and footer slots.
#[component]
pub fn Card(
    #[props(default)] header: Option<Element>,
    #[props(default)] footer: Option<Element>,
    #[props(default = false)] padded: bool,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let class = if class.is_empty() { "card".to_string() } else { format!("card {class}") };
    rsx! {
        div { class: "{class}",
            if let Some(h) = header {
                div { class: "card__header", {h} }
            }
            div {
                class: if padded { "card__body card__body--padded" } else { "card__body" },
                {children}
            }
            if let Some(f) = footer {
                div { class: "card__footer", {f} }
            }
        }
    }
}

// ──────────────────────────────────────────────
// 2. Form Components
// ──────────────────────────────────────────────

/// Text input with label, validation state, and adornments.
#[component]
pub fn Input(
    #[props(default)] label: Option<String>,
    #[props(default)] value: String,
    #[props(default)] placeholder: String,
    #[props(default)] help_text: Option<String>,
    #[props(default)] error: Option<String>,
    #[props(default = "text".to_string())] r#type: String,
    #[props(default = false)] disabled: bool,
    #[props(default = false)] required: bool,
    on_input: Option<EventHandler<String>>,
) -> Element {
    let classes = if error.is_some() { "input input--error" } else { "input" };

    rsx! {
        div { class: "field",
            if let Some(l) = label {
                label { class: "field__label",
                    "{l}"
                    if required { span { class: "field__required", " *" } }
                }
            }
            input {
                class: "{classes}",
                r#type: r#type,
                value: "{value}",
                placeholder: "{placeholder}",
                disabled: disabled,
                required: required,
                oninput: move |ev| {
                    if let Some(handler) = &on_input {
                        handler.call(ev.value());
                    }
                },
            }
            if let Some(e) = error {
                p { class: "field__error", "{e}" }
            } else if let Some(h) = help_text {
                p { class: "field__help", "{h}" }
            }
        }
    }
}

/// Dropdown select with grouped options.
#[component]
pub fn Select(
    #[props(default)] label: Option<String>,
    #[props(default)] value: String,
    options: Vec<SelectOption>,
    #[props(default = false)] disabled: bool,
    on_change: Option<EventHandler<String>>,
) -> Element {
    rsx! {
        div { class: "field",
            if let Some(l) = label {
                label { class: "field__label", "{l}" }
            }
            select {
                class: "select",
                disabled: disabled,
                value: "{value}",
                onchange: move |ev| {
                    if let Some(handler) = &on_change {
                        handler.call(ev.value());
                    }
                },
                for opt in options {
                    option {
                        value: "{opt.value}",
                        disabled: opt.disabled,
                        selected: opt.value == value,
                        "{opt.label}"
                    }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct SelectOption {
    pub label: String,
    pub value: String,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self { label: label.into(), value: value.into(), disabled: false }
    }
}

/// Toggle / switch component with label.
#[component]
pub fn Toggle(
    #[props(default)] label: Option<String>,
    #[props(default = false)] checked: bool,
    #[props(default = false)] disabled: bool,
    on_toggle: Option<EventHandler<bool>>,
) -> Element {
    rsx! {
        label { class: "toggle",
            input {
                r#type: "checkbox",
                class: "toggle__input",
                checked: checked,
                disabled: disabled,
                onchange: move |ev| {
                    if let Some(handler) = &on_toggle {
                        handler.call(ev.checked());
                    }
                },
            }
            span { class: "toggle__slider" }
            if let Some(l) = label {
                span { class: "toggle__label", "{l}" }
            }
        }
    }
}

// ──────────────────────────────────────────────
// 3. Feedback Components
// ──────────────────────────────────────────────

/// Modal dialog with backdrop, header, and footer actions.
#[component]
pub fn Modal(
    #[props(default = false)] open: bool,
    #[props(default)] title: Option<String>,
    #[props(default = false)] closable: bool,
    on_close: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    if !open {
        return rsx! {};
    }

    rsx! {
        div { class: "modal-overlay",
            onclick: move |ev| {
                if closable {
                    if let Some(handler) = &on_close {
                        handler.call(ev);
                    }
                }
            },
            div { class: "modal",
                onclick: move |ev| ev.stop_propagation(),
                if let Some(t) = title {
                    div { class: "modal__header",
                        h3 { class: "modal__title", "{t}" }
                        if closable {
                            button {
                                class: "modal__close",
                                onclick: move |ev| {
                                    if let Some(handler) = &on_close {
                                        handler.call(ev);
                                    }
                                },
                                "✕"
                            }
                        }
                    }
                }
                div { class: "modal__body", {children} }
            }
        }
    }
}

/// Toast notification for ephemeral feedback.
#[derive(Clone)]
pub struct Toast {
    pub id: String,
    pub message: String,
    pub kind: ToastKind,
    pub duration_ms: u64,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

/// Inline alert banner (info, success, warning, error).
#[component]
pub fn Alert(
    #[props(default)] kind: AlertKind,
    #[props(default)] title: Option<String>,
    #[props(default = false)] dismissible: bool,
    on_dismiss: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "alert alert-{kind}",
            div { class: "alert__icon",
                match kind {
                    AlertKind::Info => rsx! { "ℹ" },
                    AlertKind::Success => rsx! { "✓" },
                    AlertKind::Warning => rsx! { "⚠" },
                    AlertKind::Error => rsx! { "✗" },
                }
            }
            div { class: "alert__content",
                if let Some(t) = title {
                    strong { class: "alert__title", "{t}" }
                }
                div { class: "alert__message", {children} }
            }
            if dismissible {
                button {
                    class: "alert__dismiss",
                    onclick: move |ev| {
                        if let Some(handler) = &on_dismiss {
                            handler.call(ev);
                        }
                    },
                    "✕"
                }
            }
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub enum AlertKind {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl std::fmt::Display for AlertKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Info => write!(f, "info"),
            Self::Success => write!(f, "success"),
            Self::Warning => write!(f, "warning"),
            Self::Error => write!(f, "error"),
        }
    }
}

// ──────────────────────────────────────────────
// 4. Data Display Components
// ──────────────────────────────────────────────

/// Simple data table — non-generic, uses a list of string rows.
#[component]
pub fn Table(
    columns: Vec<TableColumn>,
    rows: Vec<Vec<String>>,
    #[props(default)] caption: Option<String>,
    #[props(default = false)] striped: bool,
    #[props(default = false)] hoverable: bool,
) -> Element {
    let class = format!(
        "table{}{}",
        if striped { " table--striped" } else { "" },
        if hoverable { " table--hoverable" } else { "" },
    );

    rsx! {
        table { class: "{class}",
            if let Some(c) = caption {
                caption { "{c}" }
            }
            thead {
                tr {
                    for col in &columns {
                        th {
                            class: if col.sortable { "th--sortable" } else { "" },
                            "{col.label}"
                        }
                    }
                }
            }
            tbody {
                for row in rows {
                    tr {
                        for cell in row {
                            td { "{cell}" }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct TableColumn {
    pub key: String,
    pub label: String,
    pub sortable: bool,
}

impl TableColumn {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self { key: key.into(), label: label.into(), sortable: false }
    }
}

/// Avatar with fallback to initials.
#[component]
pub fn Avatar(
    #[props(default)] src: Option<String>,
    #[props(default)] alt: Option<String>,
    #[props(default = "md".to_string())] size: String,
    name: String,
) -> Element {
    let initials: String = name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect();

    rsx! {
        div { class: "avatar avatar-{size}",
            if let Some(src) = src {
                img {
                    class: "avatar__img",
                    src: "{src}",
                    alt: alt.as_deref().unwrap_or(&name),
                }
            } else {
                div { class: "avatar__fallback", "{initials}" }
            }
        }
    }
}

/// Breadcrumb trail for navigation hierarchy.
#[component]
pub fn Breadcrumbs(items: Vec<BreadcrumbItem>, #[props(default = "/".to_string())] separator: String) -> Element {
    rsx! {
        nav { class: "breadcrumbs", "aria-label": "breadcrumb",
            ol { class: "breadcrumbs__list",
                for (idx, item) in items.iter().enumerate() {
                    li { class: "breadcrumbs__item",
                        if idx == items.len() - 1 {
                            span { class: "breadcrumbs__current",
                                "aria-current": "page",
                                "{item.label}"
                            }
                        } else if let Some(href) = &item.href {
                            a { class: "breadcrumbs__link", href: "{href}", "{item.label}" }
                            span { class: "breadcrumbs__sep", "{separator}" }
                        } else {
                            span { "{item.label}" }
                            span { class: "breadcrumbs__sep", "{separator}" }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct BreadcrumbItem {
    pub label: String,
    pub href: Option<String>,
}

impl BreadcrumbItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self { label: label.into(), href: None }
    }
}

// ──────────────────────────────────────────────
// 5. Layout & Utility Components
// ──────────────────────────────────────────────

/// Responsive container with max-width constraint.
#[component]
pub fn Container(
    #[props(default = "lg".to_string())] size: String,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let class = if class.is_empty() {
        format!("container container-{size}")
    } else {
        format!("container container-{size} {class}")
    };
    rsx! {
        div { class: "{class}", {children} }
    }
}

/// CSS Grid wrapper with configurable columns and gap.
#[component]
pub fn Grid(
    #[props(default = "3".to_string())] cols: String,
    #[props(default = "1rem".to_string())] gap: String,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "grid",
            style: "grid-template-columns: repeat({cols}, 1fr); gap: {gap};",
            {children}
        }
    }
}

/// Stack (flex column or row) with gap.
#[component]
pub fn Stack(
    #[props(default = "column".to_string())] direction: String,
    #[props(default = "1rem".to_string())] gap: String,
    #[props(default = "stretch".to_string())] align: String,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: "stack",
            style: "display: flex; flex-direction: {direction}; gap: {gap}; align-items: {align};",
            {children}
        }
    }
}

/// Loading spinner placeholder.
#[component]
pub fn Spinner(#[props(default = "md".to_string())] size: String) -> Element {
    rsx! {
        div { class: "spinner spinner-{size}", "aria-label": "Loading",
            div { class: "spinner__ring" }
            div { class: "spinner__ring spinner__ring--offset" }
        }
    }
}

/// Empty state placeholder with icon, message, and optional action.
#[component]
pub fn EmptyState(
    #[props(default = "🔍".to_string())] icon: String,
    title: String,
    #[props(default)] description: Option<String>,
    #[props(default)] action: Option<Element>,
) -> Element {
    rsx! {
        div { class: "empty-state",
            div { class: "empty-state__icon", "{icon}" }
            h3 { class: "empty-state__title", "{title}" }
            if let Some(desc) = description {
                p { class: "empty-state__desc", "{desc}" }
            }
            if let Some(a) = action {
                div { class: "empty-state__action", {a} }
            }
        }
    }
}

/// Confirmation dialog built from Modal.
#[component]
pub fn ConfirmDialog(
    #[props(default = false)] open: bool,
    #[props(default)] title: Option<String>,
    message: String,
    #[props(default = "Cancel".to_string())] cancel_label: String,
    #[props(default = "Confirm".to_string())] confirm_label: String,
    #[props(default = false)] confirm_danger: bool,
    on_cancel: Option<EventHandler<MouseEvent>>,
    on_confirm: Option<EventHandler<MouseEvent>>,
) -> Element {
    rsx! {
        Modal {
            open: open,
            title: title,
            closable: true,
            on_close: move |ev| {
                if let Some(handler) = &on_cancel {
                    handler.call(ev);
                }
            },
            p { "{message}" }
            div { class: "dialog-actions",
                Button {
                    variant: ButtonVariant::Ghost,
                    on_click: move |ev| {
                        if let Some(handler) = &on_cancel {
                            handler.call(ev);
                        }
                    },
                    "{cancel_label}"
                }
                Button {
                    variant: if confirm_danger { ButtonVariant::Danger } else { ButtonVariant::Primary },
                    on_click: move |ev| {
                        if let Some(handler) = &on_confirm {
                            handler.call(ev);
                        }
                    },
                    "{confirm_label}"
                }
            }
        }
    }
}

// ──────────────────────────────────────────────
// 6. Compound / Stateful Components (using hooks)
// ──────────────────────────────────────────────

/// Pagination component with page state management.
#[component]
pub fn Pagination(
    total_pages: usize,
    #[props(default = 1)] current_page: usize,
    #[props(default = 5)] visible_range: usize,
    on_page_change: EventHandler<usize>,
) -> Element {
    let half = visible_range / 2;
    let start = current_page.saturating_sub(half).max(1);
    let end = (start + visible_range - 1).min(total_pages);
    let start = end.saturating_sub(visible_range - 1).max(1);

    let mut pages: Vec<Element> = Vec::new();

    if current_page > 1 {
        pages.push(rsx! {
            button {
                class: "pagination__btn",
                onclick: move |_| on_page_change.call(current_page - 1),
                "‹ Prev"
            }
        });
    }

    if start > 1 {
        pages.push(rsx! {
            button {
                class: "pagination__page",
                onclick: move |_| on_page_change.call(1),
                "1"
            }
        });
        if start > 2 {
            pages.push(rsx! { span { class: "pagination__ellipsis", "…" } });
        }
    }

    for page in start..=end {
        let is_current = page == current_page;
        pages.push(rsx! {
            button {
                class: if is_current { "pagination__page pagination__page--active" } else { "pagination__page" },
                onclick: move |_| on_page_change.call(page),
                "{page}"
            }
        });
    }

    if end < total_pages {
        if end < total_pages - 1 {
            pages.push(rsx! { span { class: "pagination__ellipsis", "…" } });
        }
        pages.push(rsx! {
            button {
                class: "pagination__page",
                onclick: move |_| on_page_change.call(total_pages),
                "{total_pages}"
            }
        });
    }

    if current_page < total_pages {
        pages.push(rsx! {
            button {
                class: "pagination__btn",
                onclick: move |_| on_page_change.call(current_page + 1),
                "Next ›"
            }
        });
    }

    rsx! {
        nav { class: "pagination", {pages.into_iter()} }
    }
}

/// Tabs component with stateful active tab tracking.
#[component]
pub fn Tabs(
    tabs: Vec<TabItem>,
    #[props(default = 0)] active_index: usize,
    on_tab_change: EventHandler<usize>,
) -> Element {
    rsx! {
        div { class: "tabs",
            div { class: "tabs__header", role: "tablist",
                for (idx, tab) in tabs.iter().enumerate() {
                    button {
                        class: if idx == active_index { "tab tab--active" } else { "tab" },
                        role: "tab",
                        "aria-selected": idx == active_index,
                        onclick: move |_| on_tab_change.call(idx),
                        if let Some(icon) = &tab.icon {
                            span { class: "tab__icon", "{icon}" }
                        }
                        span { class: "tab__label", "{tab.label}" }
                        if let Some(ref badge) = tab.badge {
                            Badge { color: "gray".to_string(), "{badge}" }
                        }
                    }
                }
            }
            div { class: "tabs__content", role: "tabpanel",
                {tabs[active_index].content.clone()}
            }
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct TabItem {
    pub label: String,
    pub icon: Option<String>,
    pub badge: Option<String>,
    pub content: Element,
}

impl TabItem {
    pub fn new(label: impl Into<String>, content: Element) -> Self {
        Self { label: label.into(), icon: None, badge: None, content }
    }
}

// ──────────────────────────────────────────────
// 7. Signal-based Stateful Example (use_signal hook)
// ──────────────────────────────────────────────

/// A simple counter component demonstrating `use_signal` for local state.
#[component]
pub fn Counter(
    #[props(default = 0)] initial: i64,
    #[props(default = 1)] step: i64,
    #[props(default)] label: Option<String>,
) -> Element {
    let mut count = use_signal(|| initial);

    rsx! {
        div { class: "counter",
            if let Some(l) = label {
                p { class: "counter__label", "{l}" }
            }
            div { class: "counter__controls",
                button {
                    class: "counter__btn",
                    onclick: move |_| count -= step,
                    "−"
                }
                span { class: "counter__value", "{count}" }
                button {
                    class: "counter__btn",
                    onclick: move |_| count += step,
                    "+"
                }
            }
        }
    }
}

/// A controlled form example showing signal-based input binding.
#[component]
pub fn LoginForm(on_submit: EventHandler<(String, String)>, #[props(default = false)] loading: bool) -> Element {
    let mut email = use_signal(|| String::new());
    let mut password = use_signal(|| String::new());
    let mut error = use_signal(|| None::<String>);

    let do_submit = move |_| {
        if email().trim().is_empty() || password().trim().is_empty() {
            error.set(Some("All fields are required.".to_string()));
            return;
        }
        error.set(None);
        on_submit.call((email(), password()));
    };

    rsx! {
        div { class: "login-form",
            if let Some(e) = error() {
                Alert {
                    kind: AlertKind::Error,
                    dismissible: true,
                    on_dismiss: move |_| error.set(None),
                    "{e}"
                }
            }
            Input {
                label: Some("Email".to_string()),
                r#type: "email".to_string(),
                placeholder: "you@example.com".to_string(),
                value: email(),
                required: true,
                on_input: move |v| email.set(v),
            }
            Input {
                label: Some("Password".to_string()),
                r#type: "password".to_string(),
                placeholder: "••••••••".to_string(),
                value: password(),
                required: true,
                on_input: move |v| password.set(v),
            }
            Button {
                variant: ButtonVariant::Primary,
                r#type: "submit".to_string(),
                loading: loading,
                on_click: do_submit,
                "Sign In"
            }
        }
    }
}
