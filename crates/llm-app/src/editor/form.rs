use super::*;

impl Editor {
    pub(super) fn form(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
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
                    .child("Models"),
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
            .flex()
            .flex_col()
            .gap_4()
            .child(header)
            .child(self.inventory(window, cx))
            .child(section("Local profile"))
            .child(models)
            .child(settings)
            .child(section("llama-server preview"))
            .child(output)
            .child(footer)
    }
}
