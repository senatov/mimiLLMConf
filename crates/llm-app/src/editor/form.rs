use super::*;
use super::dashboard::is_dark_mode;
use theme::Theme;

impl Editor {
    pub(super) fn form(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let args = self.profile.arguments();
        let valid = args.is_ok();
        let preview = args
            .map(|args| format!("llama-server arguments:\n{args:#?}"))
            .unwrap_or_else(|error| error);
        let dark = is_dark_mode(window);
        let t = Theme::new(dark);

        let row = || div().flex().items_center().gap_3();
        let card = || {
            div()
                .rounded(px(theme::CARD_RADIUS))
                .border_1()
                .border_color(t.separator)
                .bg(t.surface)
                .overflow_hidden()
        };
        let section = |text: &'static str| {
            div()
                .pl_1()
                .text_size(px(theme::FONT_SIZE_SM))
                .font_weight(FontWeight::SEMIBOLD)
                .child(text)
        };
        let pill = |id: &'static str, title: &'static str| {
            div()
                .id(id)
                .rounded_full()
                .border_1()
                .border_color(t.separator)
                .bg(t.surface)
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
                    .text_size(px(theme::FONT_SIZE_XL))
                    .font_weight(FontWeight::BOLD)
                    .child("Models"),
            )
            .child(
                pill("choose", "Choose GGUF…")
                    .hover(|s| s.bg(t.pill_hover(dark)))
                    .on_click(cx.listener(|this, _, window, cx| this.choose_gguf_file(window, cx))),
            );
        let models = card().child(
            row()
                .px_4()
                .py_2()
                .child(div().flex_1().child("Model"))
                .child(
                    div().w(px(theme::SELECT_DROPDOWN_WIDTH)).child(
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
            .w(px(theme::CONTEXT_INPUT_WIDTH))
            .py_1()
            .bg(t.context_input_bg(dark))
            .rounded(px(8.))
            .border_2()
            .border_color(if self.editing { t.accent } else { t.separator })
            .cursor_text()
            .child(
                div()
                    .when(self.editing && self.replace, |s| {
                        s.bg(t.replace_highlight(dark))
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
                        .text_color(t.secondary)
                        .text_size(px(theme::FONT_SIZE_XS))
                        .child(format!(
                            "{} – {} tokens",
                            llm_core::MIN_CONTEXT,
                            llm_core::MAX_CONTEXT
                        )),
                )
                .child(context),
        );
        let output = card()
            .px_4()
            .py_3()
            .text_size(px(theme::FONT_SIZE_SM))
            .when(valid, |s| s.font_family(t.mono_font()))
            .when(!valid, |s| s.text_color(t.error))
            .child(preview);
        let (primary_bg, primary_hover) = t.primary_button();
        let save = pill("save", "Save profile")
            .when(!valid, |s| s.cursor_default().text_color(t.secondary))
            .when(valid, |s| {
                s.bg(primary_bg)
                    .text_color(rgb(0xffffff))
                    .hover(|s| s.bg(primary_hover))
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
                    .text_color(t.secondary)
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
