//! Interactive Iced 0.14 desktop gallery of all 1,500 AnimateIcons.

use std::time::Instant;

use animateicons_iced::{AnimatedIconProgram, Icon, Library};
use iced::widget::{button, checkbox, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Color, Element, Length, Subscription, Theme};

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("AnimateIcons for Rust / Iced — All 1,500 Icons")
        .subscription(App::subscription)
        .theme(Theme::Dark)
        .run()
}

#[derive(Debug, Clone)]
enum Message {
    Tick(Instant),
    QueryChanged(String),
    ToggleLoop(bool),
    SetLibrary(Option<Library>),
    PrevPage,
    NextPage,
    IconClicked(&'static str),
}

struct App {
    now: Instant,
    query: String,
    library: Option<Library>,
    looping: bool,
    page: usize,
    last_clicked: Option<&'static str>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            now: Instant::now(),
            query: String::new(),
            library: None,
            looping: false,
            page: 0,
            last_clicked: None,
        }
    }
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Tick(now) => self.now = now,
            Message::QueryChanged(q) => {
                self.query = q;
                self.page = 0;
            }
            Message::ToggleLoop(v) => self.looping = v,
            Message::SetLibrary(lib) => {
                self.library = lib;
                self.page = 0;
            }
            Message::PrevPage => self.page = self.page.saturating_sub(1),
            Message::NextPage => self.page += 1,
            Message::IconClicked(id) => self.last_clicked = Some(id),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        iced::window::frames().map(Message::Tick)
    }

    fn view(&self) -> Element<'_, Message> {
        let accent = Color::from_rgb(0.39, 0.70, 0.93);
        let filtered: Vec<Icon> = Icon::search(&self.query)
            .filter(|ic| self.library.is_none_or(|lib| ic.library() == lib))
            .collect();

        const PAGE_SIZE: usize = 36;
        let total_pages = filtered.len().div_ceil(PAGE_SIZE).max(1);
        let page = self.page.min(total_pages - 1);
        let start = page * PAGE_SIZE;
        let end = (start + PAGE_SIZE).min(filtered.len());

        let controls = row![
            text_input("Search 1,500 icons...", &self.query)
                .on_input(Message::QueryChanged)
                .width(Length::Fixed(240.0)),
            button("All").on_press(Message::SetLibrary(None)),
            button("Lucide").on_press(Message::SetLibrary(Some(Library::Lucide))),
            button("Huge").on_press(Message::SetLibrary(Some(Library::Huge))),
            checkbox(self.looping)
                .label("Loop")
                .on_toggle(Message::ToggleLoop),
            button("Prev").on_press(Message::PrevPage),
            text(format!("Page {}/{} ({} icons)", page + 1, total_pages, filtered.len())),
            button("Next").on_press(Message::NextPage),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        let mut grid_rows = column![].spacing(12);
        for chunk in filtered[start..end].chunks(6) {
            let mut r = row![].spacing(12);
            for &icon in chunk {
                let card = container(
                    column![
                        AnimatedIconProgram::new(icon, self.now)
                            .size(38.0)
                            .color(Color::WHITE)
                            .hover_color(accent)
                            .looping(self.looping)
                            .on_click(Message::IconClicked(icon.id()))
                            .view(),
                        text(icon.id()).size(11),
                    ]
                    .spacing(6)
                    .align_x(Alignment::Center),
                )
                .padding(12)
                .width(Length::Fill);
                r = r.push(card);
            }
            grid_rows = grid_rows.push(r);
        }

        let status = match self.last_clicked {
            Some(id) => format!("Hover or click any icon — Last clicked: {id}"),
            None => "Hover or click any icon to trigger its animation".to_owned(),
        };

        container(
            column![
                controls,
                scrollable(grid_rows).height(Length::Fill),
                text(status).size(13),
            ]
            .spacing(14),
        )
        .padding(16)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}
