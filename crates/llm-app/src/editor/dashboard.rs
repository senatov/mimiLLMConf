use super::*;
use gpui_kit::component::{Disableable, button::Button};
use llm_core::local_qwen::Preset;
use llm_core::monitor::{Server, State};
use std::path::Path;
use theme::Theme;

fn row() -> Div {
    div().flex().items_center().gap_3()
}
fn col() -> Div {
    div().flex().flex_col().gap_3()
}
fn icon(name: &str) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(theme::ICON_SIZE))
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
        .text_size(px(theme::FONT_SIZE_SM))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

// UI building helpers that were previously methods on Theme

fn card(t: &Theme) -> Div {
    div()
        .rounded(px(theme::CARD_RADIUS))
        .border_1()
        .border_color(t.line)
        .bg(t.panel)
}

fn note(t: &Theme, text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(theme::FONT_SIZE_XS))
        .text_color(t.muted)
        .child(text.into())
}

fn metric(t: &Theme, name: &str, title: &'static str, value: String) -> Div {
    card(t)
        .flex_1()
        .p_4()
        .child(
            row()
                .text_color(t.blue)
                .child(icon(name).text_color(t.blue))
                .child(note(t, title)),
        )
        .child(
            div()
                .mt_2()
                .text_size(px(theme::FONT_SIZE_METRIC))
                .font_weight(FontWeight::SEMIBOLD)
                .child(value),
        )
}

fn server_card(t: &Theme, s: &Server) -> Div {
    let state_label = match s.state {
        State::Ready => "Ready",
        State::Sleeping => "Sleeping",
        State::Stopped => "Stopped",
        State::Loading => "Loading",
        State::Unavailable => "Unavailable",
        State::Unauthorized => "Access denied",
        State::Mismatch => "Model mismatch",
    };
    let tint = t.state_color(state_label);
    let field = |key: &'static str, value: Option<String>| {
        div().flex_1().child(note(t, key)).child(
            div()
                .mt_1()
                .font_weight(FontWeight::MEDIUM)
                .child(value.unwrap_or_else(|| "—".into())),
        )
    };
    let p = s.process.as_ref();
    card(t)
        .p_4()
        .child(
            row()
                .child(
                    div()
                        .rounded(px(10.))
                        .p_2()
                        .bg(t.highlight)
                        .text_color(t.blue)
                        .child(icon("box").text_color(t.blue)),
                )
                .child(
                    div()
                        .flex_1()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(s.name))
                        .child(note(
                            t,
                            format!(
                                "local-qwen {}   ·   127.0.0.1:{}",
                                s.role, s.port
                            ),
                        )),
                )
                .child(
                    row()
                        .gap_2()
                        .rounded_full()
                        .px_3()
                        .py_1()
                        .bg(t.base)
                        .child(div().size(px(theme::STATUS_DOT_SIZE)).rounded_full().bg(tint))
                        .child(label(state_label)),
                ),
        )
        .child(
            row()
                .mt_3()
                .pt_3()
                .border_t_1()
                .border_color(t.line)
                .child(field("PID", p.map(|v| v.pid.to_string())))
                .child(field("Memory (RSS)", p.map(|v| bytes(v.rss))))
                .child(field("CPU", p.map(|v| format!("{:.1}%", v.cpu))))
                .child(field("Context", s.context.map(|v| v.to_string())))
                .child(field("Slots", s.slots.map(|v| v.to_string()))),
        )
}

impl Editor {
    fn header(&self, t: &Theme) -> TitleBar {
        TitleBar::new()
            .h(px(theme::HEADER_HEIGHT))
            .bg(t.rail)
            .border_color(t.line)
            .text_color(t.ink)
            .child(
                row()
                    .gap_2()
                    .child(
                        img(assets::APP_ICON)
                            .size(px(theme::APP_ICON_SIZE))
                            .flex_shrink_0(),
                    )
                    .child(label("mimiLLMConf").text_size(px(theme::FONT_SIZE_LG))),
            )
            .child(
                note(
                    t,
                    concat!(
                        "Version ",
                        env!("APP_VERSION"),
                        "  ·  Built ",
                        env!("APP_BUILD_DATE"),
                        " UTC"
                    ),
                )
                .pr_4(),
            )
    }

    fn sidebar(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
        let mut rail = col()
            .gap_1()
            .w(px(theme::SIDEBAR_WIDTH))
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
            .child(note(t, "Local monitoring").px_2())
            .child(
                note(
                    t,
                    format!(
                        "Refresh every {} s",
                        llm_core::constants::MONITOR_POLL_INTERVAL_SECS
                    ),
                )
                .px_2()
                .mb_2(),
            )
    }

    fn dashboard(&self, t: &Theme, cx: &mut Context<Self>) -> Div {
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
                    .text_size(px(theme::FONT_SIZE_XXL))
                    .font_weight(FontWeight::BOLD)
                    .child("Dashboard"),
            )
            .child(note(
                t,
                if pending {
                    "Checking…".to_string()
                } else {
                    format!("Updated {}", self.updated)
                },
            ));
        if pending {
            return col().child(title);
        }
        let stats = row()
            .child(metric(t, "layers", "Installed models", installed.clone().count().to_string()))
            .child(metric(t, "hard-drive", "GGUF on disk", bytes(installed.sum())))
            .child(metric(
                t,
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
            page = page.child(note(
                t,
                format!("Model inventory is incomplete: {error}"),
            ));
        }
        if self.snapshot.servers.is_empty() {
            page = page.child(card(t).p_4().child(
                "No local-qwen integration detected. Open Models to inspect local GGUF files.",
            ));
        } else {
            for server in &self.snapshot.servers {
                let mut card = server_card(t, server);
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
            page = page.child(note(
                t,
                "Sleeping servers keep their process running with model weights unloaded.",
            ));
        }
        page.when(!self.model_status.is_empty(), |page| {
            page.child(note(t, self.model_status.clone()))
        })
    }

    pub(super) fn inventory(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let t = Theme::new(is_dark_mode(window));
        let mut list = card(&t).overflow_hidden();
        if let Some(error) = &self.snapshot.discovery_error {
            list = list.child(
                note(&t, format!("Model inventory is incomplete: {error}"))
                    .p_4(),
            );
        } else if self.snapshot.files.is_empty() {
            return list
                .p_4()
                .child(note(&t, "Choose a local GGUF file to add it to the list."));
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
                            .child(note(&t, path.clone()).truncate()),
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

pub(super) fn is_dark_mode(window: &Window) -> bool {
    matches!(
        window.appearance(),
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::new(is_dark_mode(window));
        let (id, body) = match self.page {
            Page::Dashboard => ("dashboard-scroll", self.dashboard(&t, cx)),
            Page::Models => ("models-scroll", self.form(window, cx)),
            Page::Tasks => ("tasks-scroll", self.tasks(cx)),
        };
        col()
            .gap_0()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::handle_key_event))
            .size_full()
            .text_color(t.ink)
            .text_size(px(theme::FONT_SIZE_MD))
            .child(self.header(&t))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.sidebar(&t, cx))
                    .child(
                        div()
                            .id(id)
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .bg(t.base)
                            .child(body.p_6().max_w(px(theme::CONTENT_MAX_WIDTH)).mx_auto()),
                    ),
            )
    }
}
