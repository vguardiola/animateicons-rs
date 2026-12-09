# animateicons-iced

Native `iced::widget::canvas::Program` widget for [`animateicons-core`](https://crates.io/crates/animateicons-core) (1,500 animated vector icons).

## Quick Example

```rust
use std::time::Instant;
use animateicons_iced::{AnimatedIconProgram, Icon};

#[derive(Clone)]
enum Message {
    Clicked,
}

fn view_icon(now: Instant) -> iced::Element<'static, Message> {
    AnimatedIconProgram::new(Icon::LuBellRing, now)
        .size(32.0)
        .color(iced::Color::WHITE)
        .on_click(Message::Clicked)
        .view()
}
```

## Attribution & Licensing

Rust crate licensed under MIT (`iced` is `MIT`). Icon definitions are ported from [AnimateIcons](https://github.com/Avijit07x/animateicons) (MIT), based on Lucide (ISC), Feather (MIT), and Hugeicons Free (MIT).
