use super::*;
use gpui_kit::component::{
    Disableable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
};
use llm_core::project_check::{CheckResult, ProjectCheck};
use std::sync::Arc;

const CHECK_COMMAND: &str = "check build";

pub(super) struct Tasks {
    command: Entity<InputState>,
    project: Option<ProjectCheck>,
    result: Option<Arc<CheckResult>>,
    status: String,
    analysis: String,
    pub(super) busy: bool,
}

impl Tasks {
    pub(super) fn new(window: &mut Window, cx: &mut Context<Editor>) -> Self {
        Self {
            command: cx.new(|cx| InputState::new(window, cx).default_value(CHECK_COMMAND)),
            project: None,
            result: None,
            status: String::new(),
            analysis: String::new(),
            busy: false,
        }
    }
}

impl Editor {
    pub(super) fn tasks(&self, cx: &mut Context<Self>) -> Div {
        let tasks = &self.tasks;
        let mut page = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_size(px(24.))
                    .font_weight(FontWeight::BOLD)
                    .child("Tasks"),
            )
            .child(
                Button::new("choose-project")
                    .label("Choose Project…")
                    .disabled(tasks.busy)
                    .on_click(
                        cx.listener(|editor, _, window, cx| editor.choose_project(window, cx)),
                    ),
            )
            .child(tasks.project.as_ref().map_or_else(
                || "Choose a project folder containing Script/check.sh.".into(),
                |project| project.root().display().to_string(),
            ))
            .child(
                div()
                    .flex()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .child(Input::new(&tasks.command).disabled(tasks.busy)),
                    )
                    .child(
                        Button::new("run-check")
                            .primary()
                            .label("Run Check…")
                            .disabled(tasks.busy || self.managing_model || tasks.project.is_none())
                            .on_click(cx.listener(|editor, _, window, cx| {
                                editor.confirm_check(window, cx)
                            })),
                    ),
            )
            .child(tasks.status.clone());
        if let Some(result) = &tasks.result {
            let path = result.log_path.clone();
            let title = if result.truncated {
                "End of Build Log (64 KiB)"
            } else {
                "Build Log"
            };
            page = page
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                        .child(
                            Button::new("reveal-check-log")
                                .label("Show Log File")
                                .on_click(move |_, _, cx| cx.reveal_path(&path)),
                        ),
                )
                .child(
                    div()
                        .id("check-output")
                        .border_1()
                        .rounded(px(8.))
                        .p_3()
                        .max_h(px(420.))
                        .overflow_y_scroll()
                        .text_size(px(12.))
                        .child(result.output.clone()),
                );
        }
        if !tasks.analysis.is_empty() {
            page = page
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Qwen Analysis"),
                )
                .child(tasks.analysis.clone());
        }
        page
    }

    fn choose_project(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.tasks.busy = true;
        cx.notify();
        let selection = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose a Project Folder".into()),
        });
        cx.spawn_in(window, async move |editor, cx| {
            let result = match selection.await {
                Ok(Ok(Some(paths))) => {
                    let path = paths.into_iter().next();
                    cx.background_spawn(async move { path.as_deref().map(ProjectCheck::open) })
                        .await
                }
                Ok(Ok(None)) => None,
                _ => Some(Err(std::io::Error::other(
                    "Could not open the folder picker",
                ))),
            };
            editor
                .update_in(cx, |editor, _, cx| {
                    editor.tasks.busy = false;
                    match result {
                        Some(Ok(project)) => {
                            editor.tasks.project = Some(project);
                            editor.tasks.status.clear();
                            editor.tasks.analysis.clear();
                            editor.tasks.result = None;
                        }
                        Some(Err(error)) => {
                            editor.tasks.status = format!("Could not select project: {error}")
                        }
                        None => (),
                    }
                    cx.notify();
                })
                .ok();
        })
        .detach();
    }

    fn confirm_check(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.tasks.busy || self.managing_model {
            return;
        }
        let Some(project) = self.tasks.project.clone() else {
            return;
        };
        let request = self.tasks.command.read(cx).value();
        if request.trim().to_lowercase() != CHECK_COMMAND {
            self.tasks.status = format!("Enter “{CHECK_COMMAND}” to run this check.");
            cx.notify();
            return;
        }

        let detail = format!(
            "Project folder: {}\nCommand: bash Script/check.sh\n\nRun scripts only from projects you trust. A log excerpt will be sent to your local Qwen model.",
            project.root().display()
        );
        let answer = window.prompt(
            PromptLevel::Warning,
            "Run the build check?",
            Some(&detail),
            &[
                PromptButton::cancel("Cancel"),
                PromptButton::ok("Run Check"),
            ],
            cx,
        );
        self.tasks.busy = true;
        cx.notify();
        cx.spawn_in(window, async move |editor, cx| {
            let confirmed = confirmed(answer.await.ok());
            let active = editor
                .update_in(cx, |editor, _, cx| {
                    if confirmed {
                        editor.tasks.status = "Running Script/check.sh…".into();
                        editor.tasks.result = None;
                        editor.tasks.analysis.clear();
                    } else {
                        editor.tasks.busy = false;
                    }
                    cx.notify();
                })
                .is_ok();
            if !confirmed || !active {
                return;
            }

            let result = match cx.background_spawn(async move { project.run() }).await {
                Ok(result) => Arc::new(result),
                Err(error) => {
                    editor
                        .update_in(cx, |editor, _, cx| {
                            editor.tasks.status =
                                format!("Could not run the check or save its log: {error}");
                            editor.tasks.busy = false;
                            cx.notify();
                        })
                        .ok();
                    return;
                }
            };
            if editor
                .update_in(cx, |editor, _, cx| {
                    editor.tasks.status = format!(
                        "Script/check.sh · {} · Waiting for Qwen analysis…",
                        result.status
                    );
                    editor.tasks.result = Some(result.clone());
                    cx.notify();
                })
                .is_err()
            {
                return;
            }
            let analysis = cx.background_spawn(async move { result.analyze() }).await;
            editor
                .update_in(cx, |editor, _, cx| {
                    let tasks = &mut editor.tasks;
                    if let Some(result) = &tasks.result {
                        tasks.status = format!("Script/check.sh · {}", result.status);
                    }
                    tasks.analysis =
                        analysis.unwrap_or_else(|error| format!("Analysis unavailable: {error}"));
                    tasks.busy = false;
                    cx.notify();
                })
                .ok();
        })
        .detach();
    }
}
