mod assets;
mod dashboard;
mod form;
mod model_actions;
mod tasks;
use llm_core::monitor::Snapshot;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Dashboard,
    Models,
    Tasks,
}

use crate::model_picker::{Model, items};
use gpui::{prelude::*, *};
use gpui_kit::component::{
    IndexPath, TitleBar,
    select::{Select, SelectEvent, SelectState},
};
use llm_core::profile::{Profile, discover};

struct Editor {
    page: Page,
    snapshot: Snapshot,
    updated: String,
    manual: Vec<String>,
    _poll: Task<()>,
    profile: Profile,
    models: Vec<String>,
    picker: Entity<SelectState<Vec<Model>>>,
    focus: FocusHandle,
    editing: bool,
    replace: bool,
    status: String,
    tasks: tasks::Tasks,
    managing_model: bool,
    model_status: String,
}

pub fn run() {
    gpui_platform::application()
        .with_assets(assets::AppAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            cx.on_window_closed(|cx, _| cx.quit()).detach();
            let bounds = Bounds::centered(None, size(px(1030.), px(710.)), cx);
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
                    window_min_size: Some(size(px(814.), px(510.))),
                    titlebar: Some(TitlebarOptions {
                        traffic_light_position: Some(point(px(12.), px(17.))),
                        ..TitleBar::title_bar_options()
                    }),
                    window_decorations: Some(WindowDecorations::Client),
                    ..TitleBar::window_options()
                },
                cx,
                |window, cx| {
                    window.set_window_title("mimiLLMConf");
                    cx.new(|cx| {
                        cx.observe_window_appearance(window, |_, _, cx| cx.notify())
                            .detach();
                        let focus = cx.focus_handle();
                        focus.focus(window, cx);
                        let mut models = discover().unwrap_or_default();
                        let mut status = String::new();
                        let profile = Profile::load()
                            .unwrap_or_else(|e| {
                                status = format!("Cannot read profile: {e}");
                                None
                            })
                            .unwrap_or_else(|| Profile {
                                model: models.first().cloned().unwrap_or_default(),
                                context: llm_core::DEFAULT_CONTEXT.to_string(),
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
                                    this.select_model(path.clone());
                                    cx.notify();
                                }
                            },
                        )
                        .detach();
                        Editor {
                            page: Page::Dashboard,
                            snapshot: Snapshot::default(),
                            updated: String::new(),
                            manual: Vec::new(),
                            _poll: Editor::poll(window, cx),
                            picker,
                            profile,
                            models,
                            focus,
                            editing: false,
                            replace: false,
                            status,
                            tasks: tasks::Tasks::new(window, cx),
                            managing_model: false,
                            model_status: String::new(),
                        }
                    })
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

fn confirmed(choice: Option<usize>) -> bool {
    // GPUI's AppKit backend can return the NSAlert button response directly.
    choice == Some(1) || (cfg!(target_os = "macos") && choice == Some(1001))
}

impl Editor {
    fn select_model(&mut self, path: String) {
        self.profile.model = path;
        self.editing = false;
        self.status.clear();
    }

    fn poll(window: &Window, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| {
            loop {
                let Ok(extra) = this.read_with(cx, |editor, _| {
                    let mut paths = editor.manual.clone();
                    paths.push(editor.profile.model.clone());
                    paths
                }) else {
                    break;
                };
                let snapshot = cx
                    .background_spawn(async move { Snapshot::collect(extra) })
                    .await;
                if this
                    .update_in(cx, |editor, window, cx| {
                        let mut paths: Vec<_> =
                            snapshot.files.iter().map(|f| f.path.clone()).collect();
                        // A file dialog may have completed during sampling.
                        for path in editor.manual.iter().chain([&editor.profile.model]) {
                            if !path.is_empty() && !paths.contains(path) {
                                paths.push(path.clone());
                            }
                        }
                        if paths != editor.models {
                            editor.models = paths;
                            editor.picker.update(cx, |state, cx| {
                                state.set_items(items(&editor.models), window, cx);
                                state.set_selected_value(&editor.profile.model, window, cx);
                            });
                        }
                        editor.snapshot = snapshot;
                        let now = time::OffsetDateTime::now_local()
                            .unwrap_or_else(|_| time::OffsetDateTime::now_utc());
                        editor.updated =
                            format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second());
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
                cx.background_executor().timer(Duration::from_secs(5)).await;
            }
        })
    }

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
                                this.manual.push(path.into());
                            }
                            this.select_model(path.into());
                            this.picker.update(cx, |state, cx| {
                                state.set_items(items(&this.models), window, cx);
                                state.set_selected_value(&this.profile.model, window, cx);
                            });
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
