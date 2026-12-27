use super::*;
use gpui_kit::component::{Disableable, button::Button};
use llm_core::local_qwen::Preset;
use llm_core::monitor::{Server, State};
use std::path::Path;

fn row() -> Div {
    div().flex().items_center().gap_3()
}
fn col() -> Div {
    div().flex().flex_col().gap_3()
}
fn icon(name: &str) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(18.))
        .flex_shrink_0()
}
fn bytes(n: u64) -> String {
    if n >= 1 << 30 {
        format!("{:.2} GiB", n as f64 / 1073741824.)
    } else {
        format!("{:.1} MiB", n as f64 / 1048576.)
    }
}
fn label(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}
#[derive(Clone, Copy)]
struct Theme {
    ink: Rgba,
    muted: Rgba,
    line: Rgba,
    panel: Rgba,
    base: Rgba,
    rail: Rgba,
    blue: Rgba,
    highlight: Rgba,
}
impl Theme {
    fn new(window: &Window) -> Self {
        let dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        let shade = |l, d| if dark { rgba(d) } else { rgba(l) };
        Self {
            ink: shade(0x1c1c1eff, 0xf5f5f7ff),
            muted: shade(0x62626aff, 0xbfbfc6ff),
            line: shade(0x39394020, 0xffffff22),
            panel: shade(0xffffffff, 0x303033ff),
            base: shade(0xf5f5f7ff, 0x1c1c1eff),
            rail: shade(0xe4e9f1b5, 0x242530bb),
            blue: shade(0x0065d6ff, 0x62acffff),
            highlight: shade(0x007aff1c, 0x459fff33),
        }
    }
    fn card(self) -> Div {
        div()
            .rounded(px(15.))
            .border_1()
            .border_color(self.line)
            .bg(self.panel)
    }
    fn note(self, text: impl Into<SharedString>) -> Div {
        div()
            .text_size(px(12.))
            .text_color(self.muted)
            .child(text.into())
    }
    fn metric(self, name: &str, title: &'static str, value: String) -> Div {
        self.card()
            .flex_1()
            .p_4()
            .child(
                row()
                    .text_color(self.blue)
                    .child(icon(name).text_color(self.blue))
                    .child(self.note(title)),
            )
            .child(
                div()
                    .mt_2()
                    .text_size(px(23.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(value),
            )
    }
    fn server(self, s: &Server) -> Div {
        let (state, tint) = match s.state {
            State::Ready => ("Ready", 0x25b36c),
            State::Sleeping => ("Sleeping", 0xf4a21a),
            State::Stopped => ("Stopped", 0x92929b),
            State::Loading => ("Loading", 0x378df7),
            State::Unavailable => ("Unavailable", 0xe76552),
            State::Unauthorized => ("Access denied", 0xe76552),
            State::Mismatch => ("Model mismatch", 0xe76552),
        };
        let field = |key: &'static str, value: Option<String>| {
            div().flex_1().child(self.note(key)).child(
                div()
                    .mt_1()
                    .font_weight(FontWeight::MEDIUM)
                    .child(value.unwrap_or_else(|| "—".into())),
            )
        };
        let p = s.process.as_ref();
        self.card()
            .p_4()
            .child(
                row()
                    .child(
                        div()
                            .rounded(px(10.))
                            .p_2()
                            .bg(self.highlight)
                            .text_color(self.blue)
                            .child(icon("box").text_color(self.blue)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(s.name))
                            .child(
                                self.note(format!(
                                    "local-qwen {}   ·   127.0.0.1:{}",
                                    s.role, s.port
                                )),
                            ),
                    )
                    .child(
                        row()
                            .gap_2()
                            .rounded_full()
                            .px_3()
                            .py_1()
                            .bg(self.base)
                            .child(div().size(px(8.)).rounded_full().bg(rgb(tint)))
                            .child(label(state)),
                    ),
            )
            .child(
                row()
                    .mt_3()
                    .pt_3()
                    .border_t_1()
                    .border_color(self.line)
                    .child(field("PID", p.map(|v| v.pid.to_string())))
                    .child(field("Memory (RSS)", p.map(|v| bytes(v.rss))))
                    .child(field("CPU", p.map(|v| format!("{:.1}%", v.cpu))))
                    .child(field("Context", s.context.map(|v| v.to_string())))
                    .child(field("Slots", s.slots.map(|v| v.to_string()))),
            )
    }
}

impl Editor {
    fn header(t: Theme) -> Div {
        row()
            .h(px(64.))
            .flex_shrink_0()
            .px_5()
            .text_color(t.ink)
            .bg(t.rail)
            .border_b_1()
            .border_color(t.line)
            .child(img(assets::APP_ICON).size(px(44.)).flex_shrink_0())
            .child(
                div()
                    .flex_1()
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(17.))
                    .child("mimiLLMConf"),
            )
            .child(t.note(concat!(
                "Version ",
                env!("CARGO_PKG_VERSION"),
                "  ·  Built ",
                env!("APP_BUILD_DATE"),
                " UTC"
            )))
    }

    fn sidebar(&self, t: Theme, cx: &mut Context<Self>) -> Div {
        let mut rail = col()
            .gap_1()
            .w(px(208.))
            .flex_shrink_0()
            .h_full()
            .bg(t.rail)
            .p_3()
            .border_r_1()
            .border_color(t.line);
        for (page, name, symbol) in [
            (Page::Dashboard, "Dashboard", "layout-dashboard"),
            (Page::Models, "Models", "layers"),
            (Page::Tasks, "Tasks", "terminal"),
        ] {
            let active = self.page == page;
            rail = rail.child(
                row()
                    .id(name)
                    .rounded(px(10.))
                    .px_3()
                    .py_2()
                    .cursor_pointer()
                    .when(active, |s| {
                        s.bg(t.highlight).font_weight(FontWeight::SEMIBOLD)
                    })
                    .when(!active, |s| s.hover(|s| s.bg(t.line)))
                    .child(icon(symbol).text_color(t.blue))
                    .child(name)
                    .on_click(cx.listener(move |editor, _, window, cx| {
                        editor.page = page;
                        editor.editing = false;
                        editor.focus.focus(window, cx);
                        cx.notify();
                    })),
            );
        }
        rail.child(div().flex_1())
            .child(t.note("Local monitoring").px_2())
            .child(t.note("Refresh every 5 s").px_2().mb_2())
    }

    fn dashboard(&self, t: Theme, cx: &mut Context<Self>) -> Div {
        let installed = self.snapshot.files.iter().filter_map(|f| f.bytes);
        let running = self
            .snapshot
            .servers
            .iter()
            .filter_map(|s| s.process.as_ref());
        let rss = running.clone().map(|p| p.rss).sum();
        let pending = self.updated.is_empty();
        let title = row()
            .justify_between()
            .child(
                div()
                    .text_size(px(24.))
                    .font_weight(FontWeight::BOLD)
                    .child("Dashboard"),
            )
            .child(t.note(if pending {
                "Checking…".to_string()
            } else {
                format!("Updated {}", self.updated)
            }));
        if pending {
            return col().child(title);
        }
        let stats = row()
            .child(t.metric(
                "layers",
                "Installed models",
                installed.clone().count().to_string(),
            ))
            .child(t.metric("hard-drive", "GGUF on disk", bytes(installed.sum())))
            .child(t.metric(
                "memory-stick",
                "Server RSS",
                if running.count() == 0 {
                    "—".into()
                } else {
                    bytes(rss)
                },
            ));
        let mut page = col()
            .gap_4()
            .child(title)
            .child(stats)
            .child(label("Local servers").mt_2());
        if let Some(error) = &self.snapshot.discovery_error {
            page = page.child(t.note(format!("Model inventory is incomplete: {error}")));
        }
        if self.snapshot.servers.is_empty() {
            page = page.child(t.card().p_4().child(
                "No local-qwen integration detected. Open Models to inspect local GGUF files.",
            ));
        } else {
            for server in &self.snapshot.servers {
                let mut card = t.server(server);
                if let Some(model) = Preset::ALL
                    .into_iter()
                    .find(|model| model.role() == server.role)
                {
                    let busy = self.tasks.busy || self.managing_model;
                    let installed = model.model_path().ok().is_some_and(|path| {
                        self.snapshot
                            .files
                            .iter()
                            .any(|file| file.bytes.is_some() && Path::new(&file.path) == path)
                    });
                    card = card.child(
                        row()
                            .mt_3()
                            .child(
                                Button::new(("stop-model", usize::from(server.port)))
                                    .label("Stop")
                                    .disabled(busy || server.state == State::Stopped)
                                    .on_click(cx.listener(move |editor, _, window, cx| {
                                        editor.manage_model(model, false, window, cx)
                                    })),
                            )
                            .child(
                                Button::new(("uninstall-model", usize::from(server.port)))
                                    .label("Uninstall…")
                                    .disabled(busy || !installed)
                                    .on_click(cx.listener(move |editor, _, window, cx| {
                                        editor.manage_model(model, true, window, cx)
                                    })),
                            ),
                    );
                }
                page = page.child(card);
            }
            page = page.child(
                t.note("Sleeping servers keep their process running with model weights unloaded."),
            );
        }
        page.when(!self.model_status.is_empty(), |page| {
            page.child(t.note(self.model_status.clone()))
        })
    }

    pub(super) fn inventory(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = Theme::new(window);
        let mut list = t.card().overflow_hidden();
        if let Some(error) = &self.snapshot.discovery_error {
            list = list.child(
                t.note(format!("Model inventory is incomplete: {error}"))
                    .p_4(),
            );
        } else if self.snapshot.files.is_empty() {
            return list
                .p_4()
                .child(t.note("Choose a local GGUF file to add it to the list."));
        }
        for (index, file) in self.snapshot.files.iter().enumerate() {
            let path = file.path.clone();
            let name = Path::new(&path)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let selected = path == self.profile.model;
            list = list.child(
                row()
                    .id(("file", index))
                    .px_4()
                    .py_3()
                    .cursor_pointer()
                    .when(index > 0, |s| s.border_t_1().border_color(t.line))
                    .hover(|s| s.bg(t.highlight))
                    .child(
                        icon(if selected { "circle-check" } else { "file-box" })
                            .text_color(if selected { t.blue } else { t.muted }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().font_weight(FontWeight::MEDIUM).child(name))
                            .child(t.note(path.clone()).truncate()),
                    )
                    .child(label(
                        file.bytes
                            .map(bytes)
                            .unwrap_or_else(|| "Unavailable".into()),
                    ))
                    .on_click(cx.listener(move |editor, _, window, cx| {
                        editor.select_model(path.clone());
                        editor
                            .picker
                            .update(cx, |state, cx| state.set_selected_value(&path, window, cx));
                        cx.notify();
                    })),
            );
        }
        list
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::new(window);
        let (id, body) = match self.page {
            Page::Dashboard => ("dashboard-scroll", self.dashboard(t, cx)),
            Page::Models => ("models-scroll", self.form(window, cx)),
            Page::Tasks => ("tasks-scroll", self.tasks(cx)),
        };
        col()
            .gap_0()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .size_full()
            .text_color(t.ink)
            .text_size(px(14.))
            .child(Self::header(t))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.sidebar(t, cx))
                    .child(
                        div()
                            .id(id)
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .bg(t.base)
                            .child(body.p_6().max_w(px(1020.)).mx_auto()),
                    ),
            )
    }
}
