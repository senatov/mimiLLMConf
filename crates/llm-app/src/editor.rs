use gpui::{prelude::*, *};
use llm_core::profile::{Profile, discover};

struct Editor {
    profile: Profile,
    models: Vec<String>,
    focus: FocusHandle,
    editing: bool,
    replace: bool,
    status: String,
}

pub fn run() {
    gpui_platform::application().run(|cx| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let bounds = Bounds::centered(None, size(px(720.), px(510.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(560.), px(450.))),
                ..Default::default()
            },
            |window, cx| {
                window.set_window_title("mimiLLMConf");
                cx.new(|cx| {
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
                    Editor {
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

fn button(id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .px_3()
        .py_2()
        .rounded_md()
        .bg(rgb(0x263953))
        .text_color(rgb(0xf4f8ff))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(0x385477)))
        .when(!label.is_empty(), |s| s.child(label))
}

impl Editor {
    fn choose(&mut self, cx: &mut Context<Self>) {
        self.editing = false;
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose GGUF".into()),
        });
        cx.spawn(async move |this, cx| {
            let result = paths.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.first().and_then(|p| p.to_str()) {
                            if !this.models.iter().any(|m| m == path) {
                                this.models.push(path.into());
                            }
                            this.profile.model = path.into();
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
        if !self.editing {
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
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let args = self.profile.arguments();
        let valid = args.is_ok();
        let preview = args
            .map(|args| {
                format!(
                    "llama-server {}",
                    args.iter()
                        .map(|arg| if arg.contains(' ') {
                            format!("\"{arg}\"")
                        } else {
                            arg.clone()
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                )
            })
            .unwrap_or_else(String::from);
        let accent = rgb(0x67e3cc);
        let muted = rgb(0xacc0da);
        let row = || div().flex().gap_2().items_center();
        let label = |s: &'static str| div().text_sm().text_color(muted).child(s);
        let mut models = div().flex().flex_wrap().gap_2();
        for (i, path) in self.models.iter().enumerate() {
            let name = std::path::Path::new(path)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            models = models.child(
                div()
                    .id(("model", i))
                    .px_3()
                    .py_2()
                    .rounded_md()
                    .max_w_full()
                    .truncate()
                    .cursor_pointer()
                    .bg(if path == &self.profile.model {
                        rgb(0x14554f)
                    } else {
                        rgb(0x21314a)
                    })
                    .hover(|s| s.bg(rgb(0x326474)))
                    .child(name)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.profile.model = this.models[i].clone();
                        this.status.clear();
                        this.editing = false;
                        cx.notify();
                    })),
            );
        }
        div()
            .id("editor")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .size_full()
            .overflow_y_scroll()
            .bg(rgb(0x101c2e))
            .text_color(rgb(0xf3f7ff))
            .text_sm()
            .child(
                div()
                    .p_6()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        row()
                            .justify_between()
                            .child(
                                div()
                                    .text_2xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Local model profile"),
                            )
                            .child(
                                button("choose", "Choose GGUF…")
                                    .on_click(cx.listener(|this, _, _, cx| this.choose(cx))),
                            ),
                    )
                    .child(label("Model  /  GGUF"))
                    .child(models)
                    .child(
                        row()
                            .child(label("Context (tokens)"))
                            .child(
                                button("context", "")
                                    .bg(if self.editing {
                                        rgb(0x14625e)
                                    } else {
                                        rgb(0x263953)
                                    })
                                    .w(px(95.))
                                    .child(format!(
                                        "{}{}",
                                        self.profile.context,
                                        if self.editing && !self.replace {
                                            "│"
                                        } else {
                                            ""
                                        }
                                    ))
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.focus.focus(window, cx);
                                        this.editing = true;
                                        this.replace = true;
                                        cx.notify();
                                    })),
                            )
                            .child(label("512 – 131,072")),
                    )
                    .child(label("llama-server preview"))
                    .child(
                        div()
                            .p_4()
                            .rounded_lg()
                            .bg(rgb(0x091320))
                            .text_color(if valid { accent } else { rgb(0xffcb93) })
                            .child(preview),
                    )
                    .child(
                        row()
                            .justify_between()
                            .child(div().flex_1().text_color(muted).child(self.status.clone()))
                            .child(button("save", "Save profile").bg(rgb(0x117569)).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.editing = false;
                                    this.status = match this.profile.save() {
                                        Ok(()) => "Profile saved".into(),
                                        Err(e) => e.to_string(),
                                    };
                                    cx.notify();
                                }),
                            )),
                    ),
            )
    }
}
