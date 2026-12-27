use super::*;
use llm_core::local_qwen::Preset;

impl Editor {
    pub(super) fn manage_model(
        &mut self,
        model: Preset,
        uninstall: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.tasks.busy || self.managing_model {
            return;
        }
        let answer = if uninstall {
            let path = match model.model_path() {
                Ok(path) => path,
                Err(error) => {
                    self.model_status = error.to_string();
                    cx.notify();
                    return;
                }
            };
            Some(window.prompt(
                PromptLevel::Critical,
                "Uninstall model?",
                Some(&format!(
                    "Stop local-qwen {} and permanently delete this GGUF file?\n{}",
                    model.role(),
                    path.display()
                )),
                &[
                    PromptButton::cancel("Cancel"),
                    PromptButton::ok("Uninstall"),
                ],
                cx,
            ))
        } else {
            None
        };
        self.managing_model = true;
        self.model_status.clear();
        cx.notify();
        cx.spawn_in(window, async move |editor, cx| {
            let confirmed = match answer {
                Some(answer) => is_confirmation_response(answer.await.ok()),
                None => true,
            };
            let result = if confirmed {
                Some(
                    cx.background_spawn(async move {
                        if uninstall {
                            model.uninstall()
                        } else {
                            model.stop()
                        }
                    })
                    .await,
                )
            } else {
                None
            };
            editor
                .update_in(cx, |editor, _, cx| {
                    editor.managing_model = false;
                    editor.model_status = match result {
                        Some(Ok(())) if uninstall => format!("{} uninstalled", model.name()),
                        Some(Ok(())) => format!("local-qwen {} stopped", model.role()),
                        Some(Err(error)) => error.to_string(),
                        None => String::new(),
                    };
                    cx.notify();
                })
                .ok();
        })
        .detach();
    }
}
