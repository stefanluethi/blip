#[cfg(all(test, feature = "screenshots"))]
mod screenshots;

use blip_kit::store as model;
use blip_kit::widgets::{memory, theme, time, view};
use blip_kit::workbench::{connections, files, layout, opening, presets, toasts};

use eframe::Frame;
use egui::{Context, Key, KeyboardShortcut, Modifiers};
use model::session::Session;
use std::collections::HashSet;
use theme::TokensExt;
use view::{ViewContext, Viewable};

const OPEN_RECORDING: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
const SAVE_RECORDING: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
const RECORD: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::R);
const GO_LIVE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::L);
const PLAY_PAUSE: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Space);
const RELEASE_CURSOR: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Escape);
const SEARCH: KeyboardShortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::F);
const RENAME_VIEW: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::F2);
const DELETE_VIEW: KeyboardShortcut = KeyboardShortcut::new(Modifiers::NONE, Key::Delete);

/// The keyboard shortcuts listed under Help › Keyboard shortcuts, with what they do.
const SHORTCUTS: [(&str, KeyboardShortcut); 9] = [
    ("Record or stop", RECORD),
    ("Play or pause", PLAY_PAUSE),
    ("Go live", GO_LIVE),
    ("Release the time cursor", RELEASE_CURSOR),
    ("Search the traces", SEARCH),
    ("Rename the selected view", RENAME_VIEW),
    ("Delete the selected view", DELETE_VIEW),
    ("Open a recording", OPEN_RECORDING),
    ("Save the recording", SAVE_RECORDING),
];

/// The question asked before an unsaved recording is dropped.
const DISCARD_QUESTION: &str = "Discard the unsaved recording?";

/// The room around the views and groups of the layout, the same on every side: the views
/// are cards on the canvas, with a gap around them.
const CENTRE_MARGIN: egui::Margin = egui::Margin::same(theme::GAP as i8);

/// What native blip is asked to show at start, by its options.
#[derive(Default)]
pub struct Start {
    /// The presets of a file: they replace the kept presets of the same names, and the
    /// first one becomes the active one.
    pub layout: Option<Vec<presets::Preset>>,
    /// A recording to open, once the user has chosen to discard an unsaved one if there
    /// is one.
    pub recording: Option<opening::Opening>,
}

/// What waits for the user to answer whether to discard the unsaved recording.
enum Asked {
    /// Start a recording, which clears the data.
    Record,
    /// Clear the data.
    Clear,
    /// Open a recording, which replaces the data once it is read.
    Open(Box<opening::Opening>),
    /// Close the native window. The web asks the browser instead, see `main.rs`.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Quit,
}

#[derive(serde::Deserialize, serde::Serialize, Default)]
#[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct State {
    time: time::TimeRange,

    /// The store, the invoker and whether the samples received are recorded.
    #[serde(skip)]
    session: Session,
}

impl State {
    /// Removes the received data, see [`Session::clear_data`].
    fn clear_data(&mut self) {
        self.session.clear_data();
    }

    /// Starts or stops recording. A recording starts only while `connected`, clears the
    /// data and follows it live.
    fn set_recording(&mut self, recording: bool, connected: bool) {
        if self.session.set_recording(recording, connected) {
            self.time.go_live();
        }
    }

    /// Starts or stops recording, as the record button does, unless starting would drop
    /// an unsaved recording. Returns whether it did not for that, so the user is asked
    /// first.
    fn toggle_recording(&mut self, connected: bool) -> bool {
        let start = !self.session.recording;
        if start && connected && self.session.is_unsaved() {
            return true;
        }
        self.set_recording(start, connected);
        false
    }

    /// The bottom panel: the record button and the time range. Returns whether Record
    /// was pressed while the data is an unsaved recording, which it does not clear, so
    /// the user is asked first.
    fn bottom_ui(&mut self, ui: &mut egui::Ui, connected: bool) -> bool {
        // larger controls than elsewhere, as the bar is used all the time
        ui.spacing_mut().interact_size.y = theme::BAR_HEIGHT;
        ui.spacing_mut().button_padding = egui::vec2(theme::PADDING, theme::GAP_SMALL);
        let recording = self.session.recording;
        let waiting = self.session.waiting_for_record();
        self.time.set_connected(connected);
        let clicked = self.time.ui(ui, &self.session.store, recording, |ui| {
            record_button(ui, recording, connected, waiting)
        });
        clicked && self.toggle_recording(connected)
    }
}

/// A button showing whether `recording`, which can be started only while `connected`.
/// It is inverted while connected and not recording, as the samples that arrive are
/// dropped until then, and says so on hover while `waiting` for it with no data shown.
/// Returns whether it was clicked, to switch.
fn record_button(ui: &mut egui::Ui, recording: bool, connected: bool, waiting: bool) -> bool {
    // red like a record key and filled with a tint of it while recording, inverted while
    // it could record, plain and disabled while it cannot
    let tokens = ui.tokens();
    let red = tokens.error;
    let emphasised = connected && !recording;
    let color = if recording {
        red
    } else if emphasised {
        ui.visuals().panel_fill
    } else {
        ui.visuals().text_color()
    };
    let dot = egui::IdSalt::new("record dot");
    let text = egui::RichText::new("Record").color(color);
    let mut button = egui::Button::new((egui::Atom::custom(dot, egui::vec2(9.0, 9.0)), text))
        .selected(recording);
    if recording {
        // the red edge tells a state, not a control: it stays
        let tint = ui.visuals().panel_fill.lerp_to_gamma(red, 0.2);
        button = button.fill(tint).stroke(egui::Stroke::new(1.0, red));
    }
    let hint = if recording {
        "Recording the received samples, click to stop"
    } else if waiting {
        "Press Record to capture the incoming data, it is dropped until then"
    } else {
        "Click to clear the data and record the received samples"
    };
    let hint = format!("{hint} ({})", ui.ctx().format_shortcut(&RECORD));
    let enabled = recording || connected;
    let shown = ui
        .add_enabled_ui(enabled, |ui| {
            if emphasised {
                theme::invert_buttons(ui);
            }
            button.atom_ui(ui)
        })
        .inner;
    if let Some(rect) = shown.rect(dot) {
        // a dot, like the key of a recorder
        let alpha = if enabled {
            1.0
        } else {
            ui.visuals().disabled_alpha
        };
        ui.painter()
            .circle_filled(rect.center(), 4.5, color.gamma_multiply(alpha));
    }
    shown
        .response
        .on_hover_text(hint)
        .on_disabled_hover_text("Connect to record")
        .clicked()
}

//--------------------------------------------------------------------------------------------------

#[derive(serde::Deserialize, serde::Serialize, Default)]
#[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct App {
    state: State,
    /// The presets, kept apart from the app state in their own versioned format. The
    /// layout and the connections are those of the active one.
    #[serde(skip)]
    presets: presets::Presets,
    #[serde(skip)]
    connections: connections::Connections,
    #[serde(skip)]
    layout: layout::Layout,
    /// The search of the traces panel.
    #[serde(skip)]
    trace_search: String,
    /// Where the traces panel searches, kept like the search.
    #[serde(skip)]
    trace_scope: view::trace_selection::Scope,
    /// Counts the fresh starts of the traces panel. The state of its widgets, e.g.
    /// which branches of the tree are open, is kept apart per start, see
    /// [`Self::reset_traces_panel`].
    traces_generation: u64,
    /// Whether the left panel, with the traces, is collapsed.
    left_collapsed: bool,
    /// Whether the right panel, with the properties, is collapsed.
    right_collapsed: bool,
    /// The bytes the data in memory may take. Saved with the app state, not in the
    /// presets.
    memory_limit: MemoryLimit,
    #[serde(skip)]
    files: files::Files,
    /// The file eframe keeps the state in, which other windows of blip write too.
    #[cfg(not(target_arch = "wasm32"))]
    #[serde(skip)]
    state_file: Option<std::path::PathBuf>,
    /// The recording being opened, read a part in each frame.
    #[serde(skip)]
    opening: Option<opening::Opening>,
    /// The notices for the user, e.g. why a file could not be opened.
    #[serde(skip)]
    toasts: toasts::Toasts,
    /// How many messages the connections receive, shown in the title bar.
    #[serde(skip)]
    rate: MessageRate,
    /// Whether the list of connections is open below the status chip.
    #[serde(skip)]
    connections_shown: bool,
    /// What waits for the user to answer whether to discard the unsaved recording.
    #[serde(skip)]
    asked: Option<Asked>,
    /// Whether a connection was active when the recording being opened started to be
    /// read. If none was, one that opens while it is read cancels it.
    #[serde(skip)]
    opening_connected: bool,
    /// Whether the user chose to discard the unsaved recording for the recording being
    /// opened. If not, what is recorded while it is read is asked about.
    #[serde(skip)]
    opening_discards: bool,
    /// The name of the file of the opened recording shown, until other data replaces
    /// it.
    #[serde(skip)]
    opened: Option<String>,
    /// Whether the user chose to quit and discard the unsaved recording.
    #[serde(skip)]
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    quitting: bool,
    /// The title last given to the native window.
    #[serde(skip)]
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    title: String,
    /// Whether a widget had the focus at the end of the last frame, so that Escape went
    /// to it, e.g. to cancel an edit, and not to the shortcut.
    #[serde(skip)]
    focused_before: bool,
    /// The question the question whether to quit replaced, asked again if the quit is
    /// cancelled.
    #[serde(skip)]
    asked_before_quit: Option<Asked>,
    /// The number of the delete the toast offers to undo, see [`Self::undo_toast_ui`].
    #[serde(skip)]
    undo_toast: Option<u64>,
}

/// The memory limit as it is saved, `MemoryStore::DEFAULT_MEMORY_LIMIT` until the user
/// chooses one.
#[derive(Clone, Copy, PartialEq, Debug, serde::Deserialize, serde::Serialize)]
#[serde(transparent)]
struct MemoryLimit(u64);

impl Default for MemoryLimit {
    fn default() -> Self {
        Self(model::MemoryStore::DEFAULT_MEMORY_LIMIT)
    }
}

/// The limits the memory gauge offers.
#[cfg(not(target_arch = "wasm32"))]
const MEMORY_SIZES: [u64; 5] = [1 << 30, 2 << 30, 4 << 30, 8 << 30, 16 << 30];
/// The browser has 32-bit addresses: 4 GiB is all it can take.
#[cfg(target_arch = "wasm32")]
const MEMORY_SIZES: [u64; 3] = [1 << 30, 2 << 30, 4 << 30];

/// The number of messages received per second, measured second by second.
#[derive(Default)]
struct MessageRate {
    /// When the second being measured started, and the messages received since.
    start: Option<f64>,
    count: usize,
    /// The rate of the last measured second.
    per_second: Option<f64>,
}

impl MessageRate {
    /// Counts `received` messages at the time `now` in seconds, and ends the second
    /// being measured when it is over.
    fn update(&mut self, now: f64, received: usize) {
        let start = *self.start.get_or_insert(now);
        self.count += received;
        let elapsed = now - start;
        if elapsed >= 1.0 {
            self.per_second = Some(self.count as f64 / elapsed);
            self.start = Some(now);
            self.count = 0;
        }
    }
}

impl App {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>, start: Start) -> Self {
        theme::install(&cc.egui_ctx);

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        let mut app = match cc.storage {
            None => Self::default(),
            Some(storage) => {
                let mut app: Self = eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default();
                app.presets = presets::Presets::load(|key| storage.get_string(key));
                if let Some(problem) = app.presets.take_problem() {
                    app.toasts.warning(problem);
                }
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(folder) = eframe::storage_dir("blip") {
                    let file = folder.join("app.ron");
                    if let Some(problem) = put_unread_aside(storage, &file) {
                        app.toasts.warning(problem);
                    }
                    app.state_file = Some(file);
                }
                app.show_preset();
                app
            }
        };
        app.set_memory_limit(app.memory_limit.0);
        app.start(start);
        app
    }

    /// Applies the memory limit to the store, and to the recording being opened.
    fn set_memory_limit(&mut self, bytes: u64) {
        self.memory_limit = MemoryLimit(bytes);
        self.state.session.store.set_memory_limit(bytes);
        if let Some(opening) = &mut self.opening {
            opening.set_memory_limit(bytes);
        }
    }

    /// Shows what the options of the start ask for.
    fn start(&mut self, start: Start) {
        if let Some(first) = start.layout.as_deref().and_then(<[_]>::first) {
            let first = first.name.clone();
            self.presets.import(start.layout.unwrap_or_default());
            if let Some(index) = self.presets.names().iter().position(|name| *name == first) {
                self.presets.switch(index);
            }
            self.show_preset();
        }
        if let Some(opening) = start.recording {
            self.ask(Asked::Open(Box::new(opening)));
        }
    }

    /// Stores the shown layout and connections in the active preset.
    fn store_preset(&mut self) {
        let (layout, connections) = (self.layout.to_saved(), self.connections.saved());
        self.presets.store(layout, connections);
    }

    /// Shows the layout and the connections of the active preset; the open connections
    /// it has too, by name and address, stay open.
    fn show_preset(&mut self) {
        let preset = self.presets.active();
        self.layout = layout::Layout::from_saved(preset.layout.clone());
        self.connections
            .set_saved(preset.connections.clone(), &mut self.state.session);
    }

    /// Applies a change of the presets asked for in their menu or a dialog. Those that
    /// change the active preset are not offered while recording.
    fn apply_preset(&mut self, action: presets::Action, ctx: &Context) {
        use presets::Action;
        self.store_preset();
        match action {
            Action::Switch(index) => self.presets.switch(index),
            Action::New { name, from } => self.presets.add_new(name, from),
            Action::Delete => self.presets.delete(),
            Action::Import => {
                self.files.open(files::Kind::Presets, ctx);
                return;
            }
            Action::Export(indices) => {
                let bytes = self.presets.export(&indices);
                if let Err(error) = files::save(files::Kind::Presets, "blip-presets.json", &bytes) {
                    self.toasts.error(error);
                }
                return;
            }
            Action::Imported(presets) => {
                if !self.presets.import(presets) {
                    return;
                }
            }
        }
        self.show_preset();
    }

    fn menu_ui(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            logo_ui(ui);
            ui.label(egui::RichText::new("blip").size(15.0).strong());
            ui.add_space(theme::GAP_MEDIUM);
            menu_entry(ui, "File", |ui| {
                let ctx = ui.ctx().clone();
                let shortcut = |text, shortcut| {
                    egui::Button::new(text).shortcut_text(ctx.format_shortcut(shortcut))
                };
                if ui
                    .add(shortcut("Open recording…", &OPEN_RECORDING))
                    .clicked()
                {
                    self.files.open(files::Kind::Recording, ui.ctx());
                }
                let recorded = self.state.session.store.has_samples();
                let messages = self.state.session.recorder.messages();
                let save_label = files::save_label("Save recording");
                let save = shortcut(save_label.as_str(), &SAVE_RECORDING);
                if ui
                    .add_enabled(recorded, save)
                    .on_hover_text(format!("{messages} messages received"))
                    .clicked()
                {
                    self.save_recording();
                }
                if ui
                    .add_enabled(recorded, egui::Button::new("Clear recording"))
                    .on_hover_text("Remove all recorded data")
                    .clicked()
                {
                    self.ask(Asked::Clear);
                }
            });
            menu_entry(ui, "View", |ui| {
                ui.menu_button("Add view", |ui| {
                    for view_type in view::ViewType::all() {
                        let text = format!("{} {}", view_type.icon(), view_type.name());
                        if ui.button(text).clicked() {
                            self.layout.add_view(view_type);
                        }
                    }
                });
                let undo = egui::Button::new("Undo delete");
                if ui
                    .add_enabled(self.layout.can_undo_delete(), undo)
                    .on_hover_text("Bring back the view, tab or layout deleted last")
                    .clicked()
                {
                    self.layout.undo_delete();
                }
                if ui
                    .button("Clear layout")
                    .on_hover_text("Delete all views and tabs of the active preset")
                    .clicked()
                {
                    self.layout.clear();
                }
                ui.separator();
                zoom_menu_ui(ui);
                ui.separator();
                panels_menu_ui(ui, &mut self.left_collapsed, &mut self.right_collapsed);
                ui.separator();
                theme_menu_ui(ui);
            });
            let preset = format!("Presets: {}", self.presets.active().name);
            let preset = egui::RichText::new(preset);
            let presets = egui::containers::menu::MenuButton::from_button(
                egui::Button::new(preset).truncate(),
            );
            let (presets, _) = ui
                .scope(|ui| {
                    ui.set_max_width(PRESET_WIDTH);
                    presets.ui(ui, |ui| {
                        if let Some(action) = self.presets.menu_ui(ui, self.state.session.recording)
                        {
                            self.apply_preset(action, ui.ctx());
                        }
                    })
                })
                .inner;
            presets.on_hover_text("The active preset: the layout and the connections");
            menu_entry(ui, "Help", |ui| {
                // the Pages build sets BLIP_VERSION to tell main from the release
                let version = option_env!("BLIP_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"));
                ui.label(format!("blip {version}"));
                // underlined, as links are in the text colour
                let documentation = egui::Hyperlink::from_label_and_url(
                    egui::RichText::new("Documentation").underline(),
                    "https://blip.embedded-systems.io/docs/",
                )
                .open_in_new_tab(true);
                ui.add(documentation);
                ui.menu_button("Keyboard shortcuts", shortcuts_ui);
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let open = self.state.session.open_sources();
                let newer = self.connections.newer();
                let status = self.connections.status();
                let shown = Shown {
                    connecting: matches!(status, connections::Status::Connecting),
                    opened: self.opened.as_deref(),
                };
                let chip = status_chip(ui, &open, &newer, status, self.rate.per_second, shown);
                if chip.clicked() {
                    self.connections_shown = !self.connections_shown;
                }
                if self.connections_shown {
                    self.connections_ui(ui, &chip);
                }
                ui.add_space(theme::GAP_MEDIUM - ui.spacing().item_spacing.x);
                if let Some(bytes) = memory::gauge(ui, &self.state.session.store, &MEMORY_SIZES) {
                    self.set_memory_limit(bytes);
                }
                egui::warn_if_debug_build(ui);
            });
        });
    }

    /// Shows the list of connections below the status `chip`. It stays open to connect
    /// several or to type an address, also while the menu of a connection is used, and
    /// closes on a click into the window or on Escape.
    fn connections_ui(&mut self, ui: &egui::Ui, chip: &egui::Response) {
        // Escape first ends editing an address
        let editing = self.connections.is_editing();
        let area = egui::Area::new(egui::Id::unique("connections list"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::RIGHT_TOP)
            .fixed_pos(chip.rect.right_bottom() + egui::vec2(0.0, 4.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(theme::POPUP_WIDTH);
                    self.connections.ui(ui, &mut self.state.session);
                });
            });
        let pressed = ui.input(|input| {
            input
                .pointer
                .any_pressed()
                .then(|| input.pointer.press_origin())
                .flatten()
        });
        // menus opened from the list are popups in front, like the list
        let into_window = pressed.is_some_and(|pos| {
            !area.response.rect.contains(pos)
                && !chip.rect.contains(pos)
                && ui
                    .ctx()
                    .layer_id_at(pos)
                    .is_none_or(|layer| layer.order < egui::Order::Foreground)
        });
        let escape = !editing && ui.input(|input| input.key_pressed(egui::Key::Escape));
        if into_window || escape {
            self.connections_shown = false;
        }
    }

    /// Handles the keyboard shortcuts, see [`SHORTCUTS`]. None fires while a text field
    /// has the focus or a dialog is open.
    fn shortcuts(&mut self, ctx: &Context) {
        let modal = ctx.memory(|memory| memory.top_modal_layer().is_some());
        if self.asked.is_some() || modal || ctx.text_edit_focused() {
            return;
        }
        // a menu or a combo box takes the keys while it is open
        let popup = egui::Popup::is_any_open(ctx);
        let pressed = |shortcut| ctx.input_mut(|input| input.consume_shortcut(shortcut));
        if pressed(&OPEN_RECORDING) {
            self.files.open(files::Kind::Recording, ctx);
        }
        if pressed(&SAVE_RECORDING) {
            if self.state.session.store.has_samples() {
                self.save_recording();
            } else {
                self.toasts.info("Nothing recorded to save");
            }
        }
        if pressed(&RECORD) {
            let connected = self.connections.is_connected();
            if self.state.toggle_recording(connected) {
                self.asked = Some(Asked::Record);
            }
        }
        if pressed(&GO_LIVE) {
            self.state.time.go_live();
        }
        // a focused button takes the space bar itself
        if !popup && ctx.memory(|memory| memory.focused().is_none()) && pressed(&PLAY_PAUSE) {
            self.state.time.toggle_play();
        }
        if pressed(&SEARCH) {
            self.left_collapsed = false;
            view::trace_selection::request_search_focus(ctx);
        }
        if pressed(&RENAME_VIEW) {
            self.layout.rename_selected();
        }
        if !popup && pressed(&DELETE_VIEW) {
            self.layout.delete_selected();
        }
    }

    /// Whether Escape may release the cursor in this frame: nothing took it in the last
    /// frame, no widget had the focus and no popup, dialog or the list of connections
    /// was open, as each of those closes or cancels on Escape first. Called at the
    /// start of the frame, before they close.
    fn escape_free(&self, ctx: &Context) -> bool {
        let modal = ctx.memory(|memory| memory.top_modal_layer().is_some());
        !self.focused_before
            && !modal
            && !egui::Popup::is_any_open(ctx)
            && !self.connections_shown
            && self.asked.is_none()
    }

    /// Releases the cursor on Escape if `free`, see [`Self::escape_free`], at the end of
    /// the frame, and notes whether a widget has the focus for the next one.
    fn escape(&mut self, ctx: &Context, free: bool) {
        if free
            && self.state.time.cursor_is_set()
            && ctx.input_mut(|input| input.consume_shortcut(&RELEASE_CURSOR))
        {
            self.state.time.release_cursor();
        }
        self.focused_before = ctx.memory(|memory| memory.focused().is_some());
    }

    /// Does what `asked` stands for, after asking whether to discard the unsaved
    /// recording if there is one.
    fn ask(&mut self, asked: Asked) {
        if self.state.session.is_unsaved() {
            self.asked = Some(asked);
        } else {
            self.proceed(asked);
        }
    }

    /// Does what `asked` stands for, also if that drops an unsaved recording.
    fn proceed(&mut self, asked: Asked) {
        match asked {
            Asked::Record => {
                let connected = self.connections.is_connected();
                self.state.set_recording(true, connected);
            }
            Asked::Clear => {
                self.state.clear_data();
                self.opened = None;
            }
            Asked::Open(mut opening) => {
                opening.set_memory_limit(self.memory_limit.0);
                self.opening_connected = !self.connections.is_idle();
                // unsaved here only once the user chose to discard it, see `ask`
                self.opening_discards = self.is_unsaved();
                self.opening = Some(*opening);
            }
            Asked::Quit => self.quitting = true,
        }
    }

    /// Asks whether to discard the unsaved recording for what waits for the answer, if
    /// anything does. Enter discards, Escape or a click beside it cancels.
    fn question_ui(&mut self, ctx: &Context) {
        let Some(asked) = self.asked.take() else {
            return;
        };
        let question = match asked {
            Asked::Quit => "Quit and discard the unsaved recording?",
            _ => DISCARD_QUESTION,
        };
        let modal = egui::Modal::new(egui::Id::unique("discard question")).show(ctx, |ui| {
            ui.set_width(theme::DIALOG_WIDTH);
            ui.heading("Unsaved recording");
            ui.add_space(theme::GAP_SMALL);
            ui.label(question);
            ui.add_space(theme::GAP_SMALL);
            let mut answer = None;
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let discard = egui::RichText::new("Discard").color(ui.tokens().error);
                if ui.button(discard).clicked() {
                    answer = Some(true);
                }
                if ui.button("Cancel").clicked() {
                    answer = Some(false);
                }
            });
            // Enter discards, unless it pressed a button that has the focus
            let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
            if answer.is_none() && enter && ui.memory(|memory| memory.focused().is_none()) {
                answer = Some(true);
            }
            answer
        });
        let cancelled = match modal.inner {
            Some(true) => {
                self.proceed(asked);
                false
            }
            Some(false) => true,
            None if modal.should_close() => true,
            None => {
                self.asked = Some(asked);
                false
            }
        };
        if cancelled {
            self.asked = self.asked_before_quit.take();
        }
    }

    /// Asks before the native window closes while the data is an unsaved recording,
    /// and closes it once the user chose to discard it.
    #[cfg(not(target_arch = "wasm32"))]
    fn guard_close(&mut self, ctx: &Context) {
        if self.quitting {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        let requested = ctx.input(|input| input.viewport().close_requested());
        if requested && self.state.session.is_unsaved() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            // the question asked before comes back if the quit is cancelled
            match self.asked.replace(Asked::Quit) {
                Some(Asked::Quit) | None => {}
                earlier => self.asked_before_quit = earlier,
            }
        }
    }

    /// Whether the data is a recording not saved since it changed, which a reload of
    /// the page would drop.
    pub fn is_unsaved(&self) -> bool {
        self.state.session.is_unsaved()
    }

    /// Shows the name of the opened recording in the title of the native window.
    #[cfg(not(target_arch = "wasm32"))]
    fn update_title(&mut self, ctx: &Context) {
        let title = match &self.opened {
            Some(name) => format!("{name} – blip"),
            None => "blip".to_owned(),
        };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    /// Starts the traces panel anew for other traces, e.g. of an opened recording: the
    /// search is cleared, its scope is All and the tree is scrolled to the top with its
    /// branches open.
    fn reset_traces_panel(&mut self) {
        self.trace_search.clear();
        self.trace_scope = view::trace_selection::Scope::All;
        self.traces_generation += 1;
    }

    /// The traces panel, with the state of its widgets apart from that of other
    /// generations.
    fn traces_panel_ui(&mut self, ui: &mut egui::Ui) {
        ui.push_id(self.traces_generation, |ui| self.traces_ui(ui));
    }

    /// Does the session's work of the frame at the time `now`: receives from the
    /// connections, which then show what they told, and updates the invoker. The first
    /// connection to open starts afresh with no data, unless recording or the data is an
    /// unsaved recording.
    fn receive(&mut self, now: f64) {
        let update = self.state.session.update(now);
        self.connections.observe(&self.state.session);
        self.rate.update(now, update.messages);
        if update.started_fresh {
            self.opened = None;
            self.reset_traces_panel();
        }
    }

    /// Saves the recording, and tells the file it was saved as.
    fn save_recording(&mut self) {
        let name = format!("{}.blip", chrono::Local::now().format("%Y-%m-%d-%H%M%S"));
        let file = self.state.session.recorder.to_file();
        match files::save(files::Kind::Recording, &name, &file) {
            Ok(Some(saved)) => {
                self.state.session.mark_saved();
                self.toasts.info(format!("Saved {saved}"));
            }
            Ok(None) => {}
            Err(error) => self.toasts.error(error),
        }
    }

    /// Opens a recording or a presets file, as which the contents of `file` tell. A
    /// recording is read over the next frames, see [`Self::continue_opening`], replacing
    /// one still being read, once the user chose to discard the unsaved recording if
    /// there is one. The connections and the recording go on until it is read, so the
    /// data shown while it is read is what it replaces. Of a presets file, the user
    /// chooses which presets to import.
    fn open(&mut self, file: files::File) -> Result<(), String> {
        if model::recording::is_recording(&file.bytes) {
            let opening = opening::Opening::new(file.name, file.bytes)?;
            self.ask(Asked::Open(Box::new(opening)));
        } else if presets::is_presets(&file.bytes) {
            let presets = presets::read(&file.name, &file.bytes)?;
            self.presets.start_import(file.name, presets)?;
        } else {
            return Err(format!(
                "{} is no blip recording or presets file",
                file.name
            ));
        }
        Ok(())
    }

    /// Reads the next part of the recording being opened, and shows it once all is
    /// read: the connections close, recording stops and the views start afresh with its
    /// data. Connecting while it is read, when none was connected before, cancels it, so
    /// that its data does not replace that of the connection, as recording does.
    fn continue_opening(&mut self, ctx: &Context) {
        let Some(opening) = &mut self.opening else {
            return;
        };
        if !self.opening_connected && !self.connections.is_idle() {
            self.cancel_opening("connecting");
            return;
        }
        // what was recorded while it was read is asked about, after a question already asked
        let ask = self.state.session.is_unsaved() && !self.opening_discards;
        if !opening.step() || (ask && self.asked.is_some()) {
            ctx.request_repaint();
            return;
        }
        if let Some(opening) = self.opening.take() {
            if ask {
                self.asked = Some(Asked::Open(Box::new(opening)));
            } else {
                self.show_opened(opening);
            }
        }
    }

    /// Offers to undo the last delete of the layout in a toast, and undoes it on a
    /// click. Only the toast of the delete that can be undone stays, as each delete
    /// forgets the one before.
    fn undo_toast_ui(&mut self) {
        if let Some(name) = self.layout.take_deleted() {
            let text = format!("Deleted {name}");
            if let Some(number) = self.layout.undo_number() {
                self.toasts
                    .with_action(toasts::Level::Info, text, "Undo", number);
            }
        }
        let undo = self.layout.undo_number();
        if self
            .toasts
            .take_actions()
            .into_iter()
            .any(|clicked| Some(clicked) == undo)
        {
            self.layout.undo_delete();
        }
        // the toasts of the deletes that can no longer be undone go
        if self.undo_toast != self.layout.undo_number()
            && let Some(old) = self.undo_toast
        {
            self.toasts.dismiss(old);
        }
        self.undo_toast = self.layout.undo_number();
    }

    /// Cancels reading the recording being opened, if one is, as `by` started, e.g.
    /// "recording", so that its data does not replace the new data, and tells so.
    fn cancel_opening(&mut self, by: &str) {
        if let Some(opening) = self.opening.take() {
            self.toasts
                .warning(format!("Opening {} was cancelled by {by}", opening.name));
        }
    }

    /// Cancels reading the recording being opened if a recording started since it was
    /// not `was_recording`, by the button, the key or the answer to the question.
    fn recording_started(&mut self, was_recording: bool) {
        if !was_recording && self.state.session.recording {
            self.cancel_opening("recording");
        }
    }

    /// Shows the recording read by `opening`.
    fn show_opened(&mut self, opening: opening::Opening) {
        let name = opening.name.clone();
        self.connections.disconnect_all(&mut self.state.session);
        // the chip names the file, not why a connection ended
        self.connections.clear_failures();
        self.state.set_recording(false, false);
        let loaded = opening.finish(&mut self.state.session);
        self.opened = Some(file_name(&name).to_owned());
        self.reset_traces_panel();
        self.state.time.fit(&self.state.session.store);
        self.warn_if_trimmed();
        if let Some(problem) = loaded.problem {
            self.toasts.warning(format!(
                "{name} was opened up to message {}, {problem}",
                loaded.messages
            ));
        }
    }

    /// Warns that the store dropped the oldest data of what was opened.
    fn warn_if_trimmed(&mut self) {
        let store = &self.state.session.store;
        if let (Some(_), Some((first, _))) = (store.dropped_before(), store.time_span()) {
            let from = store.time_base().unwrap_or_default().format(first, 0);
            self.toasts.warning(format!(
                "Only the newest part fits the memory limit: shown from {from}."
            ));
        }
    }

    /// Opens `file` and reads all of a recording at once.
    #[cfg(test)]
    fn open_all(&mut self, file: files::File) -> Result<(), String> {
        self.open(file)?;
        if let Some(mut opening) = self.opening.take() {
            while !opening.read_while(|| true) {}
            self.show_opened(opening);
        }
        Ok(())
    }

    /// Sends the invocations the views queued to their sources, unless the source no
    /// longer announces the action.
    fn send_invocations(&mut self) {
        self.state.session.send_invocations();
    }

    /// The tree of the traces and actions, to choose those of the selected view.
    fn traces_ui(&mut self, ui: &mut egui::Ui) {
        // a distribution linked to a plot shows the traces of the plot
        let linked = (self.layout.selected_link())
            .map(|plot| format!("Shows the traces of the linked plot {plot}"));
        let view = self.layout.selected_view_mut();
        // a custom view may show no traces, actions or logs, and has nothing to choose
        let nothing = view.as_ref().is_some_and(|view| !view.has_selection());
        theme::section_header(ui, "Traces, actions and logs", |ui| {
            if !nothing {
                view::trace_selection::folders_menu(ui);
            }
        });
        if nothing {
            theme::panel_hint(ui, "The selected view shows no traces, actions or logs");
            return;
        }
        if let Some(linked) = &linked {
            theme::panel_hint(ui, linked);
        }
        let name = view.as_ref().map(|view| view.name.as_str());
        view::trace_selection::search_ui(ui, &mut self.trace_search, &mut self.trace_scope, name);
        let model = &self.state.session.store;
        let colored = (view.as_ref()).map_or_else(Vec::new, |view| view.colored_paths(model));
        let selection = view.and_then(|view| view.selection_mut());
        let filter = view::trace_selection::TreeFilter {
            search: &self.trace_search,
            scope: self.trace_scope,
        };
        // a linked view shows its checks, which the user cannot change
        view::trace_selection::show(ui, model, filter, selection, &colored, linked.is_none());
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &Context, raw_input: &mut egui::RawInput) {
        view::zoom_with_wheel(ctx, raw_input);
        time::take_wheel(ctx, raw_input);
    }

    fn logic(&mut self, ctx: &Context, _frame: &mut Frame) {
        let now = ctx.input(|input| input.time);
        // before receiving, which may find a connection broken
        self.connections.set_recording(self.state.session.recording);
        self.receive(now);
        for (level, text) in self.state.session.take_notices() {
            self.toasts.notice(level, text);
        }
        for warning in self.connections.take_warnings() {
            self.toasts.warning(warning);
        }
        self.files.receive_dropped(ctx);
        while let Some(file) = self.files.try_recv() {
            if let Err(error) = file.and_then(|file| self.open(file)) {
                self.toasts.error(error);
            }
        }
        self.continue_opening(ctx);
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.guard_close(ctx);
            self.update_title(ctx);
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(&mut *self)
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let escape_free = self.escape_free(ui.ctx());
        let was_recording = self.state.session.recording;
        self.shortcuts(ui.ctx());
        // before the traces panel shows what a linked distribution shows
        self.layout.take_linked_traces();
        // the areas are told apart by their fills, no panel has a line at its edge; the
        // top and the bottom bar share their margins, the top one is the darker band
        let bar_frame = egui::Frame::side_top_panel(ui.style()).inner_margin(
            egui::Margin::symmetric(theme::PADDING as i8, theme::GAP as i8),
        );
        egui::Panel::top("top panel")
            .frame(bar_frame.fill(ui.tokens().band))
            .show_separator_line(false)
            .show(ui, |ui| self.menu_ui(ui));

        let now = ui.input(|input| input.time);
        self.state.time.update(&self.state.session.store, now);

        egui::Panel::bottom("bottom panel")
            .frame(bar_frame)
            .show_separator_line(false)
            .show(ui, |ui| {
                let connected = self.connections.is_connected();
                if self.state.bottom_ui(ui, connected) {
                    self.asked = Some(Asked::Record);
                }
            });

        // the side panels leave the room at their sides to their sections, so that the
        // sections go from edge to edge
        let side_frame = egui::Frame::side_top_panel(ui.style())
            .inner_margin(egui::Margin::symmetric(0, theme::GAP_TIGHT as i8));
        let section_frame = egui::Frame::NONE.inner_margin(egui::Margin::symmetric(
            theme::PADDING as i8,
            theme::GAP_SMALL as i8,
        ));
        let rest_frame =
            egui::Frame::NONE.inner_margin(egui::Margin::symmetric(theme::PADDING as i8, 0));
        let mut left_open = !self.left_collapsed;
        egui::Panel::left("left panel")
            .resizable(true)
            .default_size(220.0)
            .frame(side_frame)
            .show_separator_line(false)
            .show_collapsible(ui, &mut left_open, |ui| {
                section_frame.show(ui, |ui| self.traces_panel_ui(ui));
            });
        // dragging its edge past the smallest size collapses a panel too
        self.left_collapsed = !left_open;

        let mut right_open = !self.right_collapsed;
        egui::Panel::right("properties panel")
            .resizable(true)
            .default_size(264.0)
            .frame(side_frame)
            .show_separator_line(false)
            .show_collapsible(ui, &mut right_open, |ui| {
                ui.add_space(theme::GAP_SMALL);
                let context = view::PropertiesContext {
                    store: &self.state.session.store,
                    connected: &self.state.session.invoker.connected,
                    // the layout lists its plots
                    plots: &view::NO_PLOTS,
                };
                rest_frame.show(ui, |ui| self.layout.properties_ui(ui, &context));
            });
        self.right_collapsed = !right_open;

        let central = egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(ui.style())
                    .fill(ui.tokens().canvas)
                    .inner_margin(CENTRE_MARGIN),
            )
            .show(ui, |ui| {
                let mut context = ViewContext::new(
                    &self.state.session.store,
                    &mut self.state.time,
                    &mut self.state.session.invoker,
                );
                self.layout.ui(ui, &mut context);
            });
        self.undo_toast_ui();
        self.send_invocations();
        if let Some(seconds) = self.state.session.invoker.repaint_after(now) {
            ui.ctx().request_repaint_after_secs(seconds as f32);
        }

        let progress = self.opening.as_ref().map(|opening| toasts::Progress {
            text: format!("Opening {}", opening.name),
            fraction: opening.progress(),
        });
        if self.toasts.ui(ui.ctx(), central.response.rect, progress) {
            self.opening = None;
        }
        if let Some(action) = self
            .presets
            .dialog_ui(ui.ctx(), self.state.session.recording)
        {
            self.apply_preset(action, ui.ctx());
        }
        self.question_ui(ui.ctx());
        drop_overlay_ui(ui.ctx());
        self.escape(ui.ctx(), escape_free);
        self.recording_started(was_recording);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
        self.store_preset();
        // eframe reads its file only at the start
        #[cfg(not(target_arch = "wasm32"))]
        let kept = (self.state_file.as_deref())
            .and_then(kept_in)
            .unwrap_or_default();
        #[cfg(target_arch = "wasm32")]
        let kept = std::collections::HashMap::<String, String>::new();
        let get = |key: &str| kept.get(key).cloned().or_else(|| storage.get_string(key));
        for (key, value) in self.presets.save(get) {
            storage.set_string(key, value);
        }
    }
}

/// The strings by key in the `file` of the storage of eframe.
#[cfg(not(target_arch = "wasm32"))]
fn kept_in(file: &std::path::Path) -> Option<std::collections::HashMap<String, String>> {
    ron::from_str(&std::fs::read_to_string(file).ok()?).ok()
}

/// Puts the `file` of the storage of eframe aside if eframe could not read it, e.g. as
/// it was cut off: eframe then starts with an empty `storage` and overwrites it with the
/// next save. Returns what to tell the user.
#[cfg(not(target_arch = "wasm32"))]
fn put_unread_aside(storage: &dyn eframe::Storage, file: &std::path::Path) -> Option<String> {
    // every save writes the state of the app
    if storage.get_string(eframe::APP_KEY).is_some() || !file.exists() {
        return None;
    }
    let problem = "The kept presets cannot be read: blip starts with the default preset";
    // renamed, not copied, as the disk may be full
    let renamed = std::fs::rename(file, file.with_extension("ron.unread"));
    Some(match renamed {
        Ok(()) => format!("{problem} and keeps the unread presets aside in app.ron.unread"),
        Err(error) => format!("{problem}, {} cannot be kept: {error}", file.display()),
    })
}

/// The widest the Presets menu button with the name of the active preset gets, longer
/// names are cut.
const PRESET_WIDTH: f32 = 200.0;

/// The name of the file at `path`, without the folders.
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Covers the window with "Drop to open" while files are dragged over it.
fn drop_overlay_ui(ctx: &Context) {
    if ctx.input(|input| input.raw.hovered_files.is_empty()) {
        return;
    }
    let tokens = theme::tokens(&ctx.global_style().visuals);
    let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("drop overlay"));
    let painter = ctx.layer_painter(layer);
    let rect = ctx.content_rect();
    painter.rect_filled(rect, 0.0, tokens.canvas.gamma_multiply(0.9));
    let frame = rect.shrink(theme::GAP);
    let stroke = theme::drop_stroke(&ctx.global_style().visuals, 2.0);
    painter.rect_stroke(frame, theme::CARD_RADIUS, stroke, egui::StrokeKind::Inside);
    let font = egui::TextStyle::Heading.resolve(&ctx.global_style());
    let color = ctx.global_style().visuals.text_color();
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "Drop to open",
        font,
        color,
    );
}

/// The items of the View menu that zoom the whole UI, with the current zoom in the item
/// that resets it.
fn zoom_menu_ui(ui: &mut egui::Ui) {
    use egui::gui_zoom::{kb_shortcuts, zoom_in, zoom_out};
    let ctx = ui.ctx().clone();
    let keys = ctx.options(|options| options.zoom_with_keyboard);
    let item = |text: String, shortcut: &KeyboardShortcut| {
        let button = egui::Button::new(text);
        if keys {
            button.shortcut_text(ctx.format_shortcut(shortcut))
        } else {
            button
        }
    };
    let zoom = ctx.zoom_factor();
    // the limits of egui's zoom
    let (min, max) = (0.2, 5.0);
    let zoom_in_item = item("Zoom in".to_owned(), &kb_shortcuts::ZOOM_IN);
    if ui.add_enabled(zoom < max, zoom_in_item).clicked() {
        zoom_in(&ctx);
    }
    let zoom_out_item = item("Zoom out".to_owned(), &kb_shortcuts::ZOOM_OUT);
    if ui.add_enabled(zoom > min, zoom_out_item).clicked() {
        zoom_out(&ctx);
    }
    let reset = format!("Reset zoom ({:.0} %)", zoom * 100.0);
    let reset = item(reset, &kb_shortcuts::ZOOM_RESET);
    if ui.add_enabled(zoom != 1.0, reset).clicked() {
        ctx.set_zoom_factor(1.0);
    }
}

/// The items of the View menu that show or hide the side panels.
fn panels_menu_ui(ui: &mut egui::Ui, left_collapsed: &mut bool, right_collapsed: &mut bool) {
    for (collapsed, text) in [
        (left_collapsed, "Traces panel"),
        (right_collapsed, "Properties panel"),
    ] {
        let mut shown = !*collapsed;
        ui.checkbox(&mut shown, text);
        *collapsed = !shown;
    }
}

/// The items of the View menu that choose the theme, the current one chosen.
fn theme_menu_ui(ui: &mut egui::Ui) {
    use egui::ThemePreference;
    use egui_phosphor::regular::{CIRCLE_HALF, MOON, SUN};
    let current = ui.ctx().options(|options| options.theme_preference);
    for (preference, icon, text) in [
        (ThemePreference::Light, SUN, "Light theme"),
        (ThemePreference::Dark, MOON, "Dark theme"),
        (ThemePreference::System, CIRCLE_HALF, "System theme"),
    ] {
        let item = ui.radio(current == preference, format!("{icon} {text}"));
        if item.clicked() {
            ui.ctx().set_theme(preference);
        }
    }
}

/// The list of the keyboard shortcuts, under Help.
fn shortcuts_ui(ui: &mut egui::Ui) {
    egui::Grid::new("keyboard shortcuts")
        .num_columns(2)
        .spacing(egui::vec2(24.0, 6.0))
        .show(ui, |ui| {
            for (action, shortcut) in &SHORTCUTS {
                ui.label(*action);
                ui.weak(ui.ctx().format_shortcut(shortcut));
                ui.end_row();
            }
        });
}

/// Shows the app icon at the start of the menu bar.
fn logo_ui(ui: &mut egui::Ui) {
    let texture = logo_texture(ui.ctx());
    ui.add(egui::Image::new(&texture).fit_to_exact_size(egui::vec2(20.0, 20.0)));
}

/// The app icon as a texture, decoded on first use and then kept in the memory of
/// `ctx`.
fn logo_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::unique("logo_texture");
    if let Some(texture) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return texture;
    }
    let png = include_bytes!("../assets/icon-64.png");
    let image = image::load_from_memory(png)
        .expect("the icon is a valid PNG")
        .into_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    // mipmaps keep it smooth when shrunk at low pixel densities
    let options = egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear));
    let texture = ctx.load_texture("logo", image, options);
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    texture
}

/// What the [`status_chip`] tells while no connection is open.
#[derive(Clone, Copy, Default)]
struct Shown<'a> {
    /// Whether a connection is being opened.
    connecting: bool,
    /// The name of the file of the opened recording shown.
    opened: Option<&'a str>,
}

/// The longest name of an opened recording the chip shows, longer ones are cut.
const OPENED_CHARS: usize = 32;

/// `text` cut to `chars` characters with an ellipsis, if it is longer.
fn shortened(text: &str, chars: usize) -> String {
    if text.chars().count() <= chars {
        return text.to_owned();
    }
    let kept: String = text.chars().take(chars.saturating_sub(1)).collect();
    format!("{kept}…")
}

/// A chip with the status of the connections: a green dot (amber while a connection
/// speaks a newer protocol, `newer` has its lines) and the name of the open
/// connection or their number, and the messages received per second, `rate`. While
/// none is open, the `status` of the connections, red when they failed, or what is
/// `shown`: the opened recording. It is a button that opens the list of connections.
fn status_chip(
    ui: &mut egui::Ui,
    open: &HashSet<String>,
    newer: &[String],
    status: connections::Status,
    rate: Option<f64>,
    shown: Shown<'_>,
) -> egui::Response {
    let tokens = ui.tokens();
    let id = ui.scope_id().with("status chip");
    let text = match open.len() {
        0 => match status {
            connections::Status::Connecting => "Connecting…".to_owned(),
            connections::Status::Failed { lost: true } => "Connection lost".to_owned(),
            connections::Status::Failed { lost: false } => "Failed".to_owned(),
            _ => shown.opened.map_or_else(
                || "Not connected".to_owned(),
                |name| shortened(name, OPENED_CHARS),
            ),
        },
        1 => open.iter().next().cloned().unwrap_or_default(),
        count => format!("{count} connections"),
    };
    let response = theme::chip(ui, id, false, |ui| {
        // from the right, as it sits at the right end of the menu bar
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.with_layout(layout, |ui| {
            ui.weak(egui_phosphor::regular::CARET_DOWN);
            if let Some(rate) = rate.filter(|_| !open.is_empty()) {
                let rate = format!("{} msg/s", group_thousands(rate.round() as u64));
                ui.label(egui::RichText::new(rate).monospace().weak());
            }
            ui.weak(text);
            let (dot, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
            if let connections::Status::Failed { .. } = status {
                ui.painter().circle_filled(dot.center(), 3.5, tokens.error);
            } else if open.is_empty() {
                let stroke = egui::Stroke::new(1.0, ui.visuals().weak_text_color());
                ui.painter().circle_stroke(dot.center(), 3.5, stroke);
            } else {
                let problem = status == connections::Status::Open { problem: true };
                let color = if newer.is_empty() && !problem {
                    tokens.ok
                } else {
                    tokens.warn
                };
                ui.painter().circle_filled(dot.center(), 3.5, color);
            }
        });
    });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Connections"));
    let mut hint = String::new();
    if open.len() > 1 {
        let mut names: Vec<&String> = open.iter().collect();
        names.sort();
        let names: Vec<&str> = names.into_iter().map(String::as_str).collect();
        hint = names.join("\n") + "\n\n";
    }
    if let Some(name) = shown
        .opened
        .filter(|_| open.is_empty() && !shown.connecting)
    {
        hint = format!("Shows the opened recording {name}\n\n");
    }
    hint.push_str("Click to show the connections");
    if !newer.is_empty() {
        hint = newer.join("\n") + "\n\n" + &hint;
    }
    response.on_hover_text(hint)
}

/// `number` with its digits in groups of three, split by narrow spaces.
fn group_thousands(number: u64) -> String {
    let digits = number.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push('\u{202f}');
        }
        grouped.push(digit);
    }
    grouped
}

/// A top-level menu button. While its menu is open it looks chosen, the `selected` fill
/// without an edge, which egui does not do for the menu bar.
fn menu_entry(ui: &mut egui::Ui, text: &str, content: impl FnOnce(&mut egui::Ui)) {
    // whether its menu is open, from the previous frame, as the button comes first
    let open = (ui.ctx().read_response(ui.next_auto_id())).is_some_and(|entry| {
        egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&entry))
    });
    let button = egui::Button::new(text).selected(open);
    egui::containers::menu::MenuButton::from_button(button).ui(ui, content);
}

#[cfg(test)]
mod tests;
