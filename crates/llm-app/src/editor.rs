use crate::model_picker::{Model, items};
use gpui::{prelude::*, *};
use gpui_kit::component::{
    IndexPath,
    select::{Select, SelectEvent, SelectState},
};
use llm_core::profile::{Profile, discover};

struct Editor {
    profile: Profile,
    models: Vec<String>,
    picker: Entity<SelectState<Vec<Model>>>,
    focus: FocusHandle,
    editing: bool,
    replace: bool,
    status: String,
}

pub fn run() {
    gpui_platform::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            let bounds = Bounds::centered(None, size(px(720.), px(510.)), cx);
            gpui_kit::open_window(
                WindowOptions {
                    window_background: if cfg!(target_os = "macos") {
                        WindowBackgroundAppearance::Blurred
                    } else if cfg!(target_os = "windows") {
                        WindowBackgroundAppearance::MicaBackdrop
                    } else {
                        WindowBackgroundAppearance::Opaque
                    },
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(560.), px(450.))),
                    ..Default::default()
                },
                cx,
                |window, cx| {
                    window.set_window_title("mimiLLMConf");
                    cx.new(|cx| {
                        cx.observe_window_appearance(window, |_, _, cx| cx.notify())
                            .detach();
                        let focus = cx.focus_handle();
                        focus.focus(window, cx);
                        let mut models = discover();
                        let mut status = String::new();
                        let profile = Profile::load()
                            .unwrap_or_else(|e| {
                                status = format!("Cannot read profile: {e}");
                                None
                            })
                            .unwrap_or_else(|| Profile {
                                model: models.first().cloned().unwrap_or_default(),
                                context: "8192".into(),
                            });
                        if !profile.model.is_empty() && !models.contains(&profile.model) {
                            models.push(profile.model.clone());
                        }
                        let selected = models
                            .iter()
                            .position(|p| p == &profile.model)
                            .map(IndexPath::new);
                        let picker =
                            cx.new(|cx| SelectState::new(items(&models), selected, window, cx));
                        cx.subscribe(
                            &picker,
                            |this: &mut Editor, _, event: &SelectEvent<Vec<Model>>, cx| {
                                if let SelectEvent::Confirm(Some(path)) = event {
                                    this.profile.model = path.clone();
                                    this.editing = false;
                                    this.status.clear();
                                    cx.notify();
                                }
                            },
                        )
                        .detach();
                        Editor {
                            picker,
                            profile,
                            models,
                            focus,
                            editing: false,
                            replace: false,
                            status,
                        }
                    })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

impl Editor {
    fn choose(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editing = false;
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose GGUF".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            let result = paths.await;
            this.update_in(cx, |this, window, cx| {
                match result {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.first().and_then(|p| p.to_str()) {
                            if !this.models.iter().any(|m| m == path) {
                                this.models.push(path.into());
                            }
                            this.profile.model = path.into();
                            this.picker.update(cx, |state, cx| {
                                state.set_items(items(&this.models), window, cx);
                                state.set_selected_value(&this.profile.model, window, cx);
                            });
                            this.status.clear();
                        } else {
                            this.status = "Choose a UTF-8 path".into();
                        }
                    }
                    Ok(Ok(None)) => (),
                    _ => this.status = "Cannot open file picker".into(),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.modifiers.platform && key.key == "w" {
            window.remove_window();
            return;
        }
        if !self.editing || !self.focus.is_focused(window) {
            return;
        }
        let text = &mut self.profile.context;
        match key.key.as_str() {
            "enter" | "escape" => self.editing = false,
            "a" if key.modifiers.platform || key.modifiers.control => {
                self.replace = true;
                cx.notify();
                return;
            }
            "backspace" | "delete" => {
                if self.replace {
                    text.clear();
                } else {
                    text.pop();
                }
            }
            digit if digit.len() == 1 && digit.as_bytes()[0].is_ascii_digit() => {
                if self.replace {
                    text.clear();
                }
                if text.len() < 6 {
                    text.push_str(digit);
                }
            }
            _ => return,
        }
        self.replace = false;
        self.status.clear();
        cx.notify();
    }
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let args = self.profile.arguments();
        let valid = args.is_ok();
        let preview = args
            .map(|args| {
                let mut text = String::from("llama-server");
                for arg in args {
                    text.push_str(match arg.as_str() {
                        "-m" | "-c" => "\n  ",
                        _ => " ",
                    });
                    if arg.contains(' ') {
                        text.push_str(&format!("\"{arg}\""));
                    } else {
                        text.push_str(&arg);
                    }
                }
                text
            })
            .unwrap_or_else(String::from);
        let dark = matches!(
            window.appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        );
        let color = |light, night| if dark { rgba(night) } else { rgba(light) };
        let ink = color(0x1c1c1eff, 0xf5f5f7ff);
        let secondary = color(0x595961ff, 0xbfbfc6ff);
        let separator = color(0x39394026, 0xffffff22);
        let accent = color(0x0066d6ff, 0x459fffff);
        let surface = color(0xffffffea, 0x343437ed);

        let row = || div().flex().items_center().gap_3();
        let card = || {
            div()
                .rounded(px(15.))
                .border_1()
                .border_color(separator)
                .bg(surface)
                .overflow_hidden()
        };
        let section = |text: &'static str| {
            div()
                .pl_1()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(text)
        };
        let pill = |id: &'static str, title: &'static str| {
            div()
                .id(id)
                .rounded_full()
                .border_1()
                .border_color(separator)
                .bg(surface)
                .shadow_sm()
                .px_4()
                .py_2()
                .cursor_pointer()
                .font_weight(FontWeight::MEDIUM)
                .child(title)
        };
        let header = row()
            .justify_between()
            .child(
                div()
                    .text_size(px(22.))
                    .font_weight(FontWeight::BOLD)
                    .child("Local model profile"),
            )
            .child(
                pill("choose", "Choose GGUF…")
                    .hover(|s| s.bg(color(0xffffffff, 0x525255ff)))
                    .on_click(cx.listener(|this, _, window, cx| this.choose(window, cx))),
            );
        let models = card().child(
            row()
                .px_4()
                .py_2()
                .child(div().flex_1().child("Model"))
                .child(
                    div().w(px(340.)).child(
                        Select::new(&self.picker)
                            .accessibility_label("GGUF model")
                            .placeholder("Choose a GGUF file…")
                            .cleanable(false),
                    ),
                ),
        );
        let context = row()
            .id("context")
            .justify_center()
            .w(px(100.))
            .py_1()
            .bg(color(0x76768012, 0x00000033))
            .rounded(px(8.))
            .border_2()
            .border_color(if self.editing { accent } else { separator })
            .cursor_text()
            .child(
                div()
                    .when(self.editing && self.replace, |s| {
                        s.bg(color(0x007aff38, 0x007aff88))
                    })
                    .child(format!(
                        "{}{}",
                        self.profile.context,
                        if self.editing && !self.replace {
                            "│"
                        } else {
                            ""
                        }
                    )),
            )
            .on_click(cx.listener(|this, _, window, cx| {
                this.focus.focus(window, cx);
                this.editing = true;
                this.replace = true;
                cx.notify();
            }));
        let settings = card().child(
            row()
                .px_4()
                .py_2()
                .child(div().flex_1().child("Context size"))
                .child(
                    div()
                        .text_color(secondary)
                        .text_size(px(12.))
                        .child("512 – 131,072 tokens"),
                )
                .child(context),
        );
        let output = card()
            .px_4()
            .py_3()
            .text_size(px(13.))
            .when(valid, |s| {
                s.font_family(if cfg!(target_os = "macos") {
                    "Menlo"
                } else if cfg!(windows) {
                    "Consolas"
                } else {
                    "monospace"
                })
            })
            .when(!valid, |s| s.text_color(color(0xae4200ff, 0xffb56bff)))
            .child(preview);
        let save = pill("save", "Save profile")
            .when(!valid, |s| s.cursor_default().text_color(secondary))
            .when(valid, |s| {
                s.bg(rgb(0x006fe6))
                    .text_color(rgb(0xffffff))
                    .hover(|s| s.bg(rgb(0x005ec9)))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.editing = false;
                        this.status = match this.profile.save() {
                            Ok(()) => "Profile saved".into(),
                            Err(e) => e.to_string(),
                        };
                        cx.notify();
                    }))
            });
        let footer = row()
            .child(
                div()
                    .flex_1()
                    .text_color(secondary)
                    .child(self.status.clone()),
            )
            .child(save);
        div()
            .id("editor")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .size_full()
            .overflow_y_scroll()
            .bg(color(0xf1f1f5dd, 0x1c1c1edb))
            .text_color(ink)
            .text_size(px(14.))
            .child(
                div()
                    .mx_auto()
                    .max_w(px(800.))
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(header)
                    .child(models)
                    .child(settings)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(section("llama-server preview"))
                            .child(output),
                    )
                    .child(footer),
            )
    }
}
