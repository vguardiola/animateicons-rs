//! Searchable `egui` gallery of all 1,500 AnimateIcons (999 Lucide + 501 Huge).

use animateicons_egui::{AnimatedIcon, Icon, Library, Trigger};
use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1024.0, 720.0])
            .with_title("AnimateIcons for Rust / egui — All 1,500 Icons"),
        ..Default::default()
    };

    eframe::run_native(
        "AnimateIcons egui Gallery",
        options,
        Box::new(|_cc| Ok(Box::new(DemoApp::default()))),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LibraryFilter {
    All,
    Lucide,
    Huge,
}

struct DemoApp {
    query: String,
    filter: LibraryFilter,
    page: usize,
    icon_size: f32,
    duration_scale: f32,
    stroke_scale: f32,
    loop_all: bool,
    dark_mode: bool,
    accent: egui::Color32,
    last_clicked: Option<&'static str>,
}

impl Default for DemoApp {
    fn default() -> Self {
        Self {
            query: String::new(),
            filter: LibraryFilter::All,
            page: 0,
            icon_size: 36.0,
            duration_scale: 1.0,
            stroke_scale: 1.0,
            loop_all: false,
            dark_mode: true,
            accent: egui::Color32::from_rgb(99, 179, 237),
            last_clicked: None,
        }
    }
}

impl eframe::App for DemoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_visuals(if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });

        // Desktop app toolbar preview
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.strong("Toolbar:");
                ui.separator();

                let toolbar_icons = [
                    Icon::LuHouse,
                    Icon::LuFolderOpen,
                    Icon::LuSearch,
                    Icon::LuRefreshCw,
                    Icon::LuDownload,
                    Icon::LuCopy,
                    Icon::LuTrash2,
                    Icon::LuBellRing,
                    Icon::LuSettings,
                ];

                for icon in toolbar_icons {
                    let resp = ui
                        .add(
                            AnimatedIcon::new(icon)
                                .size(22.0)
                                .hover_color(self.accent)
                                .duration_scale(self.duration_scale)
                                .stroke_scale(self.stroke_scale)
                                .id_salt(("toolbar", icon)),
                        )
                        .on_hover_text(icon.id());
                    if resp.clicked() {
                        self.last_clicked = Some(icon.id());
                    }
                    ui.add_space(4.0);
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            AnimatedIcon::new(Icon::LuSun)
                                .size(22.0)
                                .hover_color(egui::Color32::GOLD)
                                .id_salt("theme_toggle"),
                        )
                        .on_hover_text("Toggle Dark / Light theme")
                        .clicked()
                    {
                        self.dark_mode = !self.dark_mode;
                    }
                });
            });
            ui.add_space(6.0);
        });

        // Filtered icons
        let filtered: Vec<Icon> = Icon::search(&self.query)
            .filter(|ic| match self.filter {
                LibraryFilter::All => true,
                LibraryFilter::Lucide => ic.library() == Library::Lucide,
                LibraryFilter::Huge => ic.library() == Library::Huge,
            })
            .collect();

        const PAGE_SIZE: usize = 60;
        let total_pages = filtered.len().div_ceil(PAGE_SIZE).max(1);
        if self.page >= total_pages {
            self.page = 0;
        }
        let start = self.page * PAGE_SIZE;
        let end = (start + PAGE_SIZE).min(filtered.len());
        let page_slice = &filtered[start..end];

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Showing {}–{} of {} matching icons ({} total)",
                    if filtered.is_empty() { 0 } else { start + 1 },
                    end,
                    filtered.len(),
                    Icon::ALL.len()
                ));
                ui.separator();
                if ui.add_enabled(self.page > 0, egui::Button::new("◀ Prev")).clicked() {
                    self.page -= 1;
                }
                ui.label(format!("Page {} / {}", self.page + 1, total_pages));
                if ui
                    .add_enabled(self.page + 1 < total_pages, egui::Button::new("Next ▶"))
                    .clicked()
                {
                    self.page += 1;
                }
                if let Some(id) = self.last_clicked {
                    ui.separator();
                    ui.label(format!("Clicked: {id}"));
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("Search:");
                if ui
                    .add(egui::TextEdit::singleline(&mut self.query).hint_text("bell, arrow, trash..."))
                    .changed()
                {
                    self.page = 0;
                }
                ui.separator();
                if ui.selectable_value(&mut self.filter, LibraryFilter::All, "All (1500)").changed()
                    || ui.selectable_value(&mut self.filter, LibraryFilter::Lucide, "Lucide (999)").changed()
                    || ui.selectable_value(&mut self.filter, LibraryFilter::Huge, "Huge (501)").changed()
                {
                    self.page = 0;
                }
                ui.separator();
                ui.add(egui::Slider::new(&mut self.icon_size, 18.0..=72.0).text("px"));
                ui.add(egui::Slider::new(&mut self.duration_scale, 0.4..=2.0).text("dur"));
                ui.checkbox(&mut self.loop_all, "Loop");
                ui.color_edit_button_srgba(&mut self.accent);
            });

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(8.0);

            let trigger = if self.loop_all {
                Trigger::Loop
            } else {
                Trigger::Hover
            };

            egui::ScrollArea::vertical().show(ui, |ui| {
                let card_w = (self.icon_size + 84.0).max(136.0);
                let cols = ((ui.available_width() / (card_w + 10.0)).floor() as usize).max(1);

                egui::Grid::new("icon_grid")
                    .spacing([10.0, 10.0])
                    .show(ui, |ui| {
                        for (idx, &icon) in page_slice.iter().enumerate() {
                            egui::Frame::group(ui.style())
                                .corner_radius(8.0)
                                .inner_margin(egui::Margin::same(10))
                                .show(ui, |ui| {
                                    ui.set_min_width(card_w - 20.0);
                                    ui.vertical_centered(|ui| {
                                        let resp = ui.add(
                                            AnimatedIcon::new(icon)
                                                .size(self.icon_size)
                                                .hover_color(self.accent)
                                                .duration_scale(self.duration_scale)
                                                .stroke_scale(self.stroke_scale)
                                                .trigger(trigger)
                                                .id_salt(("grid", icon)),
                                        );
                                        if resp.clicked() {
                                            self.last_clicked = Some(icon.id());
                                        }
                                        ui.add_space(6.0);
                                        ui.small(icon.id());
                                    });
                                });

                            if (idx + 1) % cols == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });
        });
    }
}
