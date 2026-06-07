# dioxus-components

A library of reusable [Dioxus 0.7](https://dioxuslabs.com/) UI components — Button, Card, Modal, DataTable, Navbar, and more.

## Features

- **Dioxus 0.7 native**: Uses rsx!, function components, signals, and routing
- **Minimal deps**: Only depends on `dioxus` and `serde` — no heavy CSS frameworks
- **Production-grade**: Built for the UrsaClimb climbing gym management app

## Available components

| Component | Description |
|-----------|-------------|
| `Button` | Styled button with variants (primary, secondary, danger) |
| `Card` | Container card with optional header/footer |
| `Modal` | Overlay dialog with backdrop, close handling, keyboard ESC |
| `DataTable` | Sortable, paginated table with column definitions |
| `Navbar` | Top navigation bar with responsive collapse |
| `Sidebar` | Collapsible sidebar navigation |
| `FormField` | Label + input wrapper with validation state |
| `Dropdown` | Dropdown menu with positioning |
| `Tabs` | Tabbed content panels |
| `Badge` | Small status/count indicator |
| `Toast` | Temporary notification popup |
| `Pagination` | Page navigation controls |
| `Breadcrumbs` | Hierarchical path display |
| `Spinner` | Loading indicator |
| `EmptyState` | Placeholder with icon + message for empty lists |

## Usage

```rust
use dioxus::prelude::*;
use dioxus_components::*;

fn App() -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Primary,
            on_click: move |_| log::info!("clicked!"),
            "Click me"
        }
    }
}
```

## Props pattern

Every component follows the same API pattern:
- Required behaviour props (e.g. `on_click`, `label`)
- Optional style props with sensible defaults (`class`, `style`)
- Children slot for composition

## Dependencies

- `dioxus` 0.7 (web, router, macros, hooks, signals, html features)
- `serde` — for component state serialization
