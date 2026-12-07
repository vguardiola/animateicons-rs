//! Interactive Slint desktop toolbar & icon gallery showcasing AnimateIcons.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use animateicons_slint::{Color, Icon, RenderOptions, render_slint_image};
use slint::{Model, ModelRc, VecModel};

slint::slint! {
    #[edition = "1.19"]
    export struct IconItem {
        id: string,
        image: image,
    }

    export component DemoWindow inherits Window {
        title: "AnimateIcons for Rust / Slint — Desktop Demo";
        width: 780px;
        height: 460px;
        background: #14171f;

        in property <[IconItem]> items;
        in-out property <bool> loop-all: false;
        in-out property <string> status: "Hover any icon to animate";
        callback icon-hovered(int);
        callback icon-clicked(int);

        VerticalLayout {
            padding: 20px;
            spacing: 16px;

            HorizontalLayout {
                spacing: 12px;
                Text {
                    text: "AnimateIcons for Slint (1,500 icons in animateicons-core)";
                    color: #f1f5f9;
                    font-size: 16px;
                    font-weight: 700;
                    vertical-alignment: center;
                }
                Rectangle { horizontal-stretch: 1; }
                Rectangle {
                    width: 110px;
                    height: 30px;
                    border-radius: 6px;
                    background: root.loop-all ? #3b82f6 : #262c3a;
                    Text {
                        text: root.loop-all ? "Loop: ON" : "Loop: OFF";
                        color: white;
                        horizontal-alignment: center;
                        vertical-alignment: center;
                    }
                    TouchArea {
                        clicked => { root.loop-all = !root.loop-all; }
                    }
                }
            }

            GridLayout {
                spacing: 12px;
                for item[idx] in root.items : Rectangle {
                    row: Math.floor(idx / 4);
                    col: Math.mod(idx, 4);
                    background: ta.has-hover ? #252d3f : #1c212e;
                    border-radius: 10px;
                    border-width: 1px;
                    border-color: ta.has-hover ? #63b3ed : #2d3446;

                    ta := TouchArea {
                        changed has-hover => {
                            if (self.has-hover) {
                                root.icon-hovered(idx);
                            }
                        }
                        clicked => {
                            root.icon-clicked(idx);
                        }
                    }

                    VerticalLayout {
                        padding: 12px;
                        spacing: 8px;
                        alignment: center;
                        Image {
                            source: item.image;
                            width: 44px;
                            height: 44px;
                            horizontal-alignment: center;
                        }
                        Text {
                            text: item.id;
                            color: #cbd5e1;
                            font-size: 12px;
                            horizontal-alignment: center;
                        }
                    }
                }
            }

            Text {
                text: root.status;
                color: #94a3b8;
                font-size: 13px;
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let icons = [
        Icon::LuBellRing,
        Icon::LuSettings,
        Icon::LuSearch,
        Icon::LuTrash2,
        Icon::LuDownload,
        Icon::LuHouse,
        Icon::LuFolderOpen,
        Icon::LuRefreshCw,
        Icon::LuCheck,
        Icon::LuCopy,
        Icon::LuSun,
        Icon::LuHeart,
    ];

    let compiled: Vec<_> = icons
        .iter()
        .map(|ic| ic.def().compile())
        .collect::<Result<_, _>>()?;

    let opts = RenderOptions {
        size_px: 88, // 2x HiDPI
        color: Color::from_rgba8(226, 232, 240, 255),
        stroke_scale: 1.0,
        duration_scale: 1.0,
    };

    let model = Rc::new(VecModel::from(
        compiled
            .iter()
            .map(|c| IconItem {
                id: c.id.into(),
                image: render_slint_image(c, false, 0.0, opts),
            })
            .collect::<Vec<_>>(),
    ));

    let starts: Rc<RefCell<Vec<Option<Instant>>>> = Rc::new(RefCell::new(vec![None; icons.len()]));

    let window = DemoWindow::new()?;
    window.set_items(ModelRc::from(model.clone()));

    {
        let starts = Rc::clone(&starts);
        window.on_icon_hovered(move |idx| {
            if let Some(slot) = starts.borrow_mut().get_mut(idx as usize) {
                *slot = Some(Instant::now());
            }
        });
    }

    {
        let starts = Rc::clone(&starts);
        let weak = window.as_weak();
        window.on_icon_clicked(move |idx| {
            if let Some(slot) = starts.borrow_mut().get_mut(idx as usize) {
                *slot = Some(Instant::now());
            }
            if let (Some(w), Some(ic)) = (weak.upgrade(), icons.get(idx as usize)) {
                w.set_status(format!("Clicked: {}", ic.id()).into());
            }
        });
    }

    let loop_origin = Instant::now();
    let timer = slint::Timer::default();
    let weak = window.as_weak();
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(16), move || {
        let Some(w) = weak.upgrade() else {
            return;
        };
        let loop_all = w.get_loop_all();
        let now = Instant::now();
        let mut starts = starts.borrow_mut();

        for (i, c) in compiled.iter().enumerate() {
            if loop_all {
                let cycle = (c.total_duration + 0.35).max(0.1);
                let elapsed = now.duration_since(loop_origin).as_secs_f32() % cycle;
                model.set_row_data(
                    i,
                    IconItem {
                        id: c.id.into(),
                        image: render_slint_image(c, true, elapsed, opts),
                    },
                );
            } else if let Some(start) = starts[i] {
                let elapsed = now.duration_since(start).as_secs_f32();
                if elapsed < c.total_duration {
                    model.set_row_data(
                        i,
                        IconItem {
                            id: c.id.into(),
                            image: render_slint_image(c, true, elapsed, opts),
                        },
                    );
                } else {
                    starts[i] = None;
                    model.set_row_data(
                        i,
                        IconItem {
                            id: c.id.into(),
                            image: render_slint_image(c, false, 0.0, opts),
                        },
                    );
                }
            }
        }
    });

    window.run()?;
    Ok(())
}
