//! Native GTK4 desktop gallery showcasing AnimateIcons with Cairo rendering.

use std::cell::Cell;
use std::rc::Rc;

use animateicons_gtk4::{Icon, animated_icon_widget};
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, CheckButton, FlowBox, Label, Orientation,
    ScrolledWindow, SearchEntry,
};

fn main() {
    let app = Application::builder()
        .application_id("dev.animateicons.gtk4demo")
        .build();

    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let looping = Rc::new(Cell::new(false));

    let root = GtkBox::new(Orientation::Vertical, 12);
    root.set_margin_top(16);
    root.set_margin_bottom(16);
    root.set_margin_start(16);
    root.set_margin_end(16);

    let controls = GtkBox::new(Orientation::Horizontal, 12);
    let search = SearchEntry::new();
    search.set_placeholder_text(Some("Search 1,500 icons (showing first 48 matches)..."));
    search.set_hexpand(true);

    let loop_check = CheckButton::with_label("Loop all");
    {
        let looping = Rc::clone(&looping);
        loop_check.connect_toggled(move |btn| {
            looping.set(btn.is_active());
        });
    }

    controls.append(&search);
    controls.append(&loop_check);
    root.append(&controls);

    let flow = FlowBox::new();
    flow.set_valign(gtk4::Align::Start);
    flow.set_max_children_per_line(6);
    flow.set_column_spacing(12);
    flow.set_row_spacing(12);
    flow.set_selection_mode(gtk4::SelectionMode::None);

    let populate = {
        let flow = flow.clone();
        let looping = Rc::clone(&looping);
        move |query: &str| {
            while let Some(child) = flow.first_child() {
                flow.remove(&child);
            }
            for icon in Icon::search(query).take(48) {
                let card = GtkBox::new(Orientation::Vertical, 6);
                card.set_halign(gtk4::Align::Center);
                card.set_margin_top(8);
                card.set_margin_bottom(8);
                card.set_margin_start(8);
                card.set_margin_end(8);

                let widget =
                    animated_icon_widget(icon, 40, (0.39, 0.70, 0.93, 1.0), Rc::clone(&looping));
                let label = Label::new(Some(icon.id()));
                card.append(&widget);
                card.append(&label);
                flow.insert(&card, -1);
            }
        }
    };

    populate("");
    search.connect_search_changed(move |entry| {
        populate(&entry.text());
    });

    let scroller = ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .vexpand(true)
        .child(&flow)
        .build();
    root.append(&scroller);

    let window = ApplicationWindow::builder()
        .application(app)
        .title("AnimateIcons for Rust / GTK4 — All 1,500 Icons")
        .default_width(900)
        .default_height(640)
        .child(&root)
        .build();

    window.present();
}
