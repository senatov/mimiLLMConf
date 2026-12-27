mod assets;
mod dashboard;
mod form;
mod model_actions;
mod tasks;
mod theme;

use llm_core::monitor::Snapshot;
use std::time::Duration;

use crate::model_picker::{Model, items};
use gpui::{prelude::*, *};
use gpui_kit::component::{
    IndexPath, TitleBar,
    select::{Select, SelectEvent, SelectState},
};
use llm_core::profile::{Profile, discover};

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Dashboard,
    Models,
    Tasks,
}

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
            let bounds = Bounds::centered(
                None,
                size(px(theme::WINDOW_WIDTH), px(theme::WINDOW_HEIGHT)),
                cx,
            );
            gpui_kit::open_window(
                build_window_options(bounds),
                cx,
                |window, cx| {
                    window.set_window_title("mimiLLMConf");
                    cx.new(|cx| create_editor(window, cx))
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

fn build_window_options(bounds: Bounds<Pixels>) -> WindowOptions {
    WindowOptions {
        window_background: if cfg!(target_os = "macos") {
            WindowBackgroundAppearance::Blurred
        } else if cfg!(target_os = "windows") {
            WindowBackgroundAppearance::MicaBackdrop
        } else {
            WindowBackgroundAppearance::Opaque
        },
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(
            px(theme::MIN_WINDOW_WIDTH),
            px(theme::MIN_WINDOW_HEIGHT),
        )),
        titlebar: Some(TitlebarOptions {
            traffic_light_position: Some(point(px(12.), px(17.))),
            ..TitleBar::title_bar_options()
        }),
        window_decorations: Some(WindowDecorations::Client),
        ..TitleBar::window_options()
    }
}

fn create_editor(window: &mut Window, cx: &mut Context<Editor>) -> Editor {
    cx.observe_window_appearance(window, |_, _, cx| cx.notify())
        .detach();
    let focus = cx.focus_handle();
    focus.focus(window, cx);

    let (profile, models, status) = load_initial_state();
    let selected = models
        .iter()
        .position(|p| p == &profile.model)
        .map(IndexPath::new);
    let picker = cx.new(|cx| SelectState::new(items(&models), selected, window, cx));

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
        _poll: Editor::start_polling(window, cx),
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
}

fn load_initial_state() -> (Profile, Vec<String>, String) {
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
    (profile, models, status)
}

/// Returns true when the prompt response indicates confirmation.
/// GPUI's AppKit backend can return the NSAlert button response directly.
fn is_confirmation_response(choice: Option<usize>) -> bool {
    choice == Some(1) || (cfg!(target_os = "macos") && choice == Some(1001))
}

impl Editor {
    fn select_model(&mut self, path: String) {
        self.profile.model = path;
        self.editing = false;
        self.status.clear();
    }

    fn start_polling(window: &Window, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn_in(window, async move |this, cx| loop {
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
                    editor.apply_snapshot(snapshot, window, cx);
                    cx.notify();
                })
                .is_err()
            {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_secs(llm_core::constants::MONITOR_POLL_INTERVAL_SECS))
                .await;
        })
    }

    fn apply_snapshot(&mut self, snapshot: Snapshot, window: &mut Window, cx: &mut Context<Self>) {
        let mut paths: Vec<_> = snapshot.files.iter().map(|f| f.path.clone()).collect();
        // A file dialog may have completed during sampling.
        for path in self.manual.iter().chain([&self.profile.model]) {
            if !path.is_empty() && !paths.contains(path) {
                paths.push(path.clone());
            }
        }
        if paths != self.models {
            self.models = paths;
            self.picker.update(cx, |state, cx| {
                state.set_items(items(&self.models), window, cx);
                state.set_selected_value(&self.profile.model, window, cx);
            });
        }
        self.snapshot = snapshot;
        let now = time::OffsetDateTime::now_local()
            .unwrap_or_else(|_| time::OffsetDateTime::now_utc());
        self.updated = format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second());
    }

    fn choose_gguf_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
                            this.add_manual_model(path);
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

    fn add_manual_model(&mut self, path: &str) {
        if !self.models.iter().any(|m| m == path) {
            self.models.push(path.into());
            self.manual.push(path.into());
        }
    }

    fn handle_key_event(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.modifiers.platform && key.key == "w" {
            window.remove_window();
            return;
        }
        if !self.editing || !self.focus.is_focused(window) {
            return;
        }
        match self.process_context_input_key(key) {
            KeyResult::Handled => {
                self.replace = false;
                self.status.clear();
                cx.notify();
            }
            KeyResult::Ignored => {}
        }
    }

    fn process_context_input_key(&mut self, key: &Keystroke) -> KeyResult {
        let text = &mut self.profile.context;
        match key.key.as_str() {
            "enter" | "escape" => {
                self.editing = false;
                KeyResult::Handled
            }
            "a" if key.modifiers.platform || key.modifiers.control => {
                self.replace = true;
                KeyResult::Handled
            }
            "backspace" | "delete" => {
                if self.replace {
                    text.clear();
                } else {
                    text.pop();
                }
                KeyResult::Handled
            }
            digit if digit.len() == 1 && digit.as_bytes()[0].is_ascii_digit() => {
                if self.replace {
                    text.clear();
                }
                if text.len() < theme::CONTEXT_INPUT_MAX_LEN {
                    text.push_str(digit);
                }
                KeyResult::Handled
            }
            _ => KeyResult::Ignored,
        }
    }
}

enum KeyResult {
    Handled,
    Ignored,
}
