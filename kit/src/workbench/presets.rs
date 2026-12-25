//! Presets: named sets of the layout of the views and the connections, to switch
//! between, e.g. one per project or target. One preset is active: the layout and the
//! connections shown are its own, and changing them changes it. blip keeps the presets
//! across restarts, and exports them to and imports them from JSON files that hold one
//! or more presets.
//!
//! The kept presets and the files share one versioned format, [`PresetsFile`]: when it
//! changes, [`read`] migrates older versions.

use super::connections::Connection;
use super::layout::{Group, Node};
use crate::widgets::theme::{self, TokensExt};

/// Version of the format of the presets, written by `write`. Version 2 adds the
/// number format Labels and the Fit to of plots and XY views; version 1 reads as it is.
/// Version 3 saves the layout as what it holds, see [`Preset::layout`]; versions 1 and 2
/// are migrated.
pub const VERSION: u32 = 3;

/// Storage key of the presets, in the format of the files.
const PRESETS_KEY: &str = "presets";
/// Storage key of the name of the active preset.
const ACTIVE_KEY: &str = "active preset";
/// Storage key of kept presets that could not be read, kept aside, see
/// [`Presets::load`].
const UNREAD_KEY: &str = "unread presets";

/// The name of the preset blip starts with.
const DEFAULT_NAME: &str = "Default";

/// Why the active preset cannot change while recording.
const RECORDING_HINT: &str = "Stop recording to switch presets";

/// What the Presets menu says while the kept presets are of a newer blip.
const NOT_KEPT: &str = "Changes to presets are not kept";
/// Why, as the hint of [`NOT_KEPT`].
const NOT_KEPT_HINT: &str = "The kept presets are of a newer version of blip, which this \
                             one leaves as they are";

/// A preset as it is kept and exported.
#[derive(serde::Deserialize, serde::Serialize, Clone)]
pub struct Preset {
    /// The name of the preset, the names of the presets differ and are not blank.
    pub name: String,
    /// The connections, connected to none.
    #[serde(default)]
    pub connections: Vec<Connection>,
    /// The layout of the views, see [`super::layout::Layout::to_saved`]: nothing if it
    /// is empty.
    #[serde(default)]
    pub layout: Option<Node>,
}

impl Preset {
    /// A preset with an empty layout and the default connections.
    fn new(name: String) -> Self {
        Self {
            name,
            connections: Connection::defaults(),
            layout: None,
        }
    }
}

/// A preset of the versions 1 and 2, whose layout is a group shown as tabs.
#[derive(serde::Deserialize)]
struct PresetV2 {
    name: String,
    #[serde(default)]
    connections: Vec<Connection>,
    #[serde(default)]
    layout: Option<Group>,
}

/// The presets of a file of the versions 1 and 2.
#[derive(serde::Deserialize)]
struct PresetsFileV2 {
    presets: Vec<PresetV2>,
}

impl From<PresetV2> for Preset {
    /// The group of tabs is kept as an ordinary group, unless it holds no view at all,
    /// which was the empty layout.
    fn from(preset: PresetV2) -> Self {
        Self {
            name: preset.name,
            connections: preset.connections,
            layout: preset.layout.map(Node::Group).filter(holds_view),
        }
    }
}

/// Whether `node` is a view or holds one at any depth.
fn holds_view(node: &Node) -> bool {
    match node {
        Node::View(_) => true,
        Node::Group(group) => group.children.iter().any(holds_view),
    }
}

/// The saved form of presets, in a file or kept by blip.
#[derive(serde::Deserialize, serde::Serialize)]
pub struct PresetsFile {
    pub version: u32,
    pub presets: Vec<Preset>,
}

/// Just the version of a [`PresetsFile`], read before the rest, whose format depends
/// on it.
#[derive(serde::Deserialize)]
struct Versioned {
    version: u32,
    /// The tree of a layout file of the development versions before presets, which
    /// had a version too.
    #[serde(default)]
    root: Option<serde::de::IgnoredAny>,
}

impl Versioned {
    fn of(bytes: &[u8]) -> serde_json::Result<Self> {
        serde_json::from_slice(bytes)
    }
}

/// The JSON of a presets file with `presets`.
pub fn write<'a>(presets: impl IntoIterator<Item = &'a Preset>) -> Vec<u8> {
    let file = PresetsFile {
        version: VERSION,
        presets: presets.into_iter().cloned().collect(),
    };
    serde_json::to_vec_pretty(&file).expect("presets are JSON")
}

/// Whether `bytes` look like a presets file: a JSON object with a version, whatever
/// else the format of that version holds, so that [`read`] can tell what is wrong.
pub fn is_presets(bytes: &[u8]) -> bool {
    Versioned::of(bytes).is_ok()
}

/// Reads the presets of the file `name` holding `bytes`, of this or an older version
/// of the format. They must have names, which differ; their connections are kept
/// apart as editing keeps them.
pub fn read(name: &str, bytes: &[u8]) -> Result<Vec<Preset>, String> {
    let not_presets = |error| format!("{name} is no blip presets file: {error}");
    let Versioned { version, root } = Versioned::of(bytes).map_err(not_presets)?;
    if root.is_some() {
        return Err(format!(
            "{name} is a layout file of an earlier version of blip, which presets replace"
        ));
    }
    if version > VERSION {
        return Err(format!("{name} holds presets of a newer version of blip"));
    }
    // version 1 reads as version 2
    let mut presets = if version < 3 {
        let file: PresetsFileV2 = serde_json::from_slice(bytes).map_err(not_presets)?;
        file.presets.into_iter().map(Preset::from).collect()
    } else {
        let file: PresetsFile = serde_json::from_slice(bytes).map_err(not_presets)?;
        file.presets
    };
    if presets.is_empty() {
        return Err(format!("{name} holds no presets"));
    }
    for index in 0..presets.len() {
        let trimmed = presets[index].name.trim().to_owned();
        if trimmed.is_empty() {
            return Err(format!("{name} holds a preset without a name"));
        }
        if presets[..index].iter().any(|preset| preset.name == trimmed) {
            return Err(format!("{name} holds two presets named {trimmed}"));
        }
        let preset = &mut presets[index];
        preset.name = trimmed;
        preset.connections = Connection::sanitized(std::mem::take(&mut preset.connections));
    }
    Ok(presets)
}

/// A change of the presets asked for in the menu or a dialog, which also changes what
/// is shown, applied by the app.
pub enum Action {
    /// Makes the preset at this index the active one.
    Switch(usize),
    /// Adds a preset named `name`, a copy of the preset at index `from` or an empty
    /// one, and makes it the active one.
    New { name: String, from: Option<usize> },
    /// Deletes the active preset, a neighbour becomes the active one.
    Delete,
    /// Lets the user choose a presets file to import.
    Import,
    /// Saves the presets at these indices to a file.
    Export(Vec<usize>),
    /// Adds these presets, replacing those of the same names.
    Imported(Vec<Preset>),
}

/// The dialog being shown.
enum Dialog {
    New {
        /// The index of the preset to copy, `None` for an empty one.
        from: Option<usize>,
        name: String,
        /// Whether the field took the focus, see [`Dialog::Rename`].
        focused: bool,
    },
    Rename {
        name: String,
        /// Whether the field took the focus, which it does once, as the dialog opens.
        focused: bool,
    },
    Delete {
        /// Whether the dialog was shown before this frame, so an Enter that opened it
        /// does not confirm it.
        shown: bool,
    },
    Export {
        /// Whether each preset is exported.
        chosen: Vec<bool>,
    },
    Import {
        file: String,
        presets: Vec<Preset>,
        /// Whether each preset of the file is imported.
        chosen: Vec<bool>,
    },
}

/// What a dialog asked for once it is shown.
enum Outcome {
    Open,
    Close,
    Apply(Action),
}

/// Which of the buttons of a dialog was clicked, see [`buttons_ui`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pressed {
    Nothing,
    Cancel,
    Apply,
}

impl Preset {
    fn json(&self) -> String {
        serde_json::to_string(self).expect("presets are JSON")
    }

    /// The JSON without the paths of the views with wildcards, which add to them what
    /// arrives: what the user arranged.
    fn arranged(&self) -> String {
        fn clear(node: &mut Node) {
            match node {
                Node::Group(group) => group.children.iter_mut().for_each(clear),
                Node::View(view) => {
                    if let Some(selection) = view.selection_mut()
                        && !selection.wildcards.is_empty()
                    {
                        selection.paths.clear();
                    }
                }
            }
        }
        let mut arranged = self.clone();
        arranged.layout.iter_mut().for_each(clear);
        arranged.json()
    }
}

/// Whether `json` holds presets of a newer version of blip.
fn is_newer(json: &str) -> bool {
    Versioned::of(json.as_bytes()).is_ok_and(|versioned| versioned.version > VERSION)
}

/// The preset called `name` of `presets`.
fn named<'a>(presets: &'a [Preset], name: &str) -> Option<&'a Preset> {
    presets.iter().find(|preset| preset.name == name)
}

/// Why the kept presets were not read, see [`Presets::load`].
enum Unread {
    /// They are of a newer version of blip, so they are left as they are.
    Newer,
    /// They are damaged, these are kept aside.
    Damaged(String),
}

pub struct Presets {
    /// The presets in the order they were added. The active one holds what it held
    /// when it was last stored, see [`Self::store`].
    list: Vec<Preset>,
    /// The index of the active preset in `list`.
    active: usize,
    /// The presets as last loaded or kept, to tell what changed here since.
    kept: Vec<Preset>,
    /// What the last save read as the kept presets, and what it kept instead.
    last_save: Option<(Option<String>, String)>,
    dialog: Option<Dialog>,
    /// Why the kept presets were not read, if they were not.
    unread: Option<Unread>,
    /// What to tell the user about the kept presets, see [`Self::take_problem`].
    problem: Option<String>,
}

impl Default for Presets {
    fn default() -> Self {
        let list = vec![Preset::new(DEFAULT_NAME.to_owned())];
        Self {
            kept: list.clone(),
            list,
            active: 0,
            last_save: None,
            dialog: None,
            unread: None,
            problem: None,
        }
    }
}

impl Presets {
    /// The presets kept between runs, with the one that was active, or the default
    /// preset if there are none. `get` gives the string kept for a key, e.g. from the
    /// storage of eframe. Kept presets that cannot be read start the default
    /// preset too, without losing them: those of a newer version of blip are not
    /// overwritten by [`Self::save`], damaged ones are kept aside.
    pub fn load(get: impl Fn(&str) -> Option<String>) -> Self {
        let Some(saved) = get(PRESETS_KEY) else {
            return Self::default();
        };
        let list = match read("The kept presets", saved.as_bytes()) {
            Ok(list) => list,
            Err(error) => {
                log::warn!("{error}, starting with the default preset");
                let (unread, problem) = if is_newer(&saved) {
                    let problem = "The kept presets are of a newer version of blip: \
                                   blip starts with the default preset and keeps them \
                                   as they are, changes to presets are not kept";
                    (Unread::Newer, problem.to_owned())
                } else {
                    let problem = format!(
                        "{error}: blip starts with the default preset and keeps the \
                         unread presets aside"
                    );
                    (Unread::Damaged(saved), problem)
                };
                return Self {
                    unread: Some(unread),
                    problem: Some(problem),
                    ..Self::default()
                };
            }
        };
        let active = get(ACTIVE_KEY);
        let active = (list.iter())
            .position(|preset| Some(&preset.name) == active.as_ref())
            .unwrap_or(0);
        Self {
            kept: list.clone(),
            list,
            active,
            ..Self::default()
        }
    }

    /// The strings to keep, each with its key: the presets as last stored, or those of a
    /// newer version of blip as they are. Damaged kept presets are kept aside. `get`
    /// gives the string kept for a key now: what another window kept since is taken
    /// over, except for the presets that changed here too.
    pub fn save(&mut self, get: impl Fn(&str) -> Option<String>) -> Vec<(&'static str, String)> {
        let now = get(PRESETS_KEY);
        if now.as_deref().is_some_and(is_newer) {
            self.unread = Some(Unread::Newer);
        }
        let mut strings = match &self.unread {
            Some(Unread::Newer) => {
                return now.map(|json| (PRESETS_KEY, json)).into_iter().collect();
            }
            Some(Unread::Damaged(json)) => vec![(UNREAD_KEY, json.clone())],
            None => vec![],
        };
        // when it reads as before the last save, that one did not get there, e.g. as the
        // disk is full
        let lost = (self.last_save.as_ref())
            .is_some_and(|(before, kept)| *before == now && now.as_ref() != Some(kept));
        let others = (now.as_ref().filter(|_| !lost))
            .and_then(|json| read("The kept presets", json.as_bytes()).ok());
        let merged = (others.map(|others| self.merged(&others)))
            // each window deleted what the other left as it was
            .filter(|merged| !merged.is_empty());
        let json = write(merged.as_ref().unwrap_or(&self.list));
        // an open dialog refers to the presets by their index: the next save takes over
        // what changed
        if let Some(mut merged) = merged.filter(|_| self.dialog.is_none()) {
            let active = self.active().clone();
            // the shown preset stays as it is shown
            match merged.iter_mut().find(|preset| preset.name == active.name) {
                Some(preset) => *preset = active.clone(),
                None => merged.push(active.clone()),
            }
            self.list = merged;
            self.active = self.index_of(&active.name).expect("the active preset");
        }
        self.kept.clone_from(&self.list);
        let json = String::from_utf8(json).expect("JSON is UTF-8");
        self.last_save = Some((now, json.clone()));
        strings.push((PRESETS_KEY, json));
        strings.push((ACTIVE_KEY, self.active().name.clone()));
        strings
    }

    /// The presets with what another window that kept `others` added, changed and
    /// deleted since this one last kept its own.
    fn merged(&self, others: &[Preset]) -> Vec<Preset> {
        let own = self.list.iter().filter_map(|preset| {
            let other = named(others, &preset.name);
            let Some(kept) = named(&self.kept, &preset.name) else {
                return Some(preset);
            };
            let changed_there = other.is_none_or(|other| other.json() != kept.json());
            if changed_there && kept.arranged() == preset.arranged() {
                other
            } else {
                Some(preset)
            }
        });
        let added = (others.iter()).filter(|other| {
            named(&self.kept, &other.name).is_none() && named(&self.list, &other.name).is_none()
        });
        own.chain(added).cloned().collect()
    }

    /// What to tell the user about the kept presets once, e.g. why they were not read.
    pub fn take_problem(&mut self) -> Option<String> {
        self.problem.take()
    }

    pub fn active(&self) -> &Preset {
        &self.list[self.active]
    }

    /// The names of the presets, in their order.
    pub fn names(&self) -> Vec<&str> {
        self.list
            .iter()
            .map(|preset| preset.name.as_str())
            .collect()
    }

    /// Whether a dialog is shown.
    #[cfg(any(test, feature = "test-util"))]
    pub fn has_dialog(&self) -> bool {
        self.dialog.is_some()
    }

    /// Stores the shown `layout` and `connections` in the active preset.
    pub fn store(&mut self, layout: Option<Node>, connections: Vec<Connection>) {
        let preset = &mut self.list[self.active];
        preset.layout = layout;
        preset.connections = connections;
    }

    /// Makes the preset at `index` the active one.
    pub fn switch(&mut self, index: usize) {
        if index < self.list.len() {
            self.active = index;
        }
    }

    /// Adds a preset named `name`, a copy of the preset at index `from` or, without, one
    /// with an empty layout and the default connections, and makes it the active one.
    pub fn add_new(&mut self, name: String, from: Option<usize>) {
        let preset = match from {
            Some(index) => Preset {
                name,
                ..self.list[index].clone()
            },
            None => Preset::new(name),
        };
        self.list.push(preset);
        self.active = self.list.len() - 1;
    }

    /// Deletes the active preset, unless it is the only one. The next one becomes the
    /// active one, the one before if it was the last.
    pub fn delete(&mut self) {
        if self.list.len() > 1 {
            self.list.remove(self.active);
            self.active = self.active.min(self.list.len() - 1);
        }
    }

    /// Adds `presets`, each replacing the preset of the same name. Returns whether the
    /// active preset was replaced.
    pub fn import(&mut self, presets: Vec<Preset>) -> bool {
        let mut active_replaced = false;
        for preset in presets {
            match self.index_of(&preset.name) {
                Some(index) => {
                    active_replaced |= index == self.active;
                    self.list[index] = preset;
                }
                None => self.list.push(preset),
            }
        }
        active_replaced
    }

    /// The presets at `indices`, in their order.
    pub fn export(&self, indices: &[usize]) -> Vec<u8> {
        write(indices.iter().filter_map(|&index| self.list.get(index)))
    }

    /// Shows the dialog to choose the presets of the file `file` to import, unless a
    /// dialog is shown, which it would replace.
    pub fn start_import(&mut self, file: String, presets: Vec<Preset>) -> Result<(), String> {
        if self.dialog.is_some() {
            return Err(format!(
                "{file} is not imported while a dialog of the presets is open"
            ));
        }
        let chosen = vec![true; presets.len()];
        self.dialog = Some(Dialog::Import {
            file,
            presets,
            chosen,
        });
        Ok(())
    }

    fn index_of(&self, name: &str) -> Option<usize> {
        self.list.iter().position(|preset| preset.name == name)
    }

    /// The name a new preset copied from the preset at index `from`, or an empty one,
    /// is offered, which no preset has, see [`super::unused_name`].
    fn new_name(&self, from: Option<usize>) -> String {
        let taken = |name: &str| self.index_of(name).is_some();
        match from {
            Some(index) => {
                super::unused_name(&format!("{} copy", self.list[index].name), false, taken)
            }
            None => super::unused_name("Preset", true, taken),
        }
    }

    /// Shows the presets to switch between and the menu items to manage them. While
    /// `recording`, the active preset stays.
    pub fn menu_ui(&mut self, ui: &mut egui::Ui, recording: bool) -> Option<Action> {
        let mut action = None;
        if matches!(self.unread, Some(Unread::Newer)) {
            let text = format!("{} {NOT_KEPT}", egui_phosphor::regular::WARNING);
            ui.label(egui::RichText::new(text).color(ui.tokens().warn))
                .on_hover_text(NOT_KEPT_HINT);
            ui.separator();
        }
        for (index, preset) in self.list.iter().enumerate() {
            let active = index == self.active;
            let button = theme::selectable(active, preset.name.as_str());
            let clicked = ui
                .add_enabled(active || !recording, button)
                .on_disabled_hover_text(RECORDING_HINT)
                .clicked();
            if clicked && !active {
                action = Some(Action::Switch(index));
            }
        }
        ui.separator();
        let changing = |ui: &mut egui::Ui, text| {
            ui.add_enabled(!recording, egui::Button::new(text))
                .on_disabled_hover_text(RECORDING_HINT)
                .clicked()
        };
        if changing(ui, "New preset…") {
            let name = self.new_name(None);
            let (from, focused) = (None, false);
            self.dialog = Some(Dialog::New {
                from,
                name,
                focused,
            });
        }
        if ui.button("Rename preset…").clicked() {
            let name = self.active().name.clone();
            let focused = false;
            self.dialog = Some(Dialog::Rename { name, focused });
        }
        let deletable = !recording && self.list.len() > 1;
        if ui
            .add_enabled(deletable, egui::Button::new("Delete preset…"))
            .on_disabled_hover_text(if recording {
                RECORDING_HINT
            } else {
                "The only preset cannot be deleted"
            })
            .clicked()
        {
            self.dialog = Some(Dialog::Delete { shown: false });
        }
        ui.separator();
        if ui.button("Import presets…").clicked() {
            action = Some(Action::Import);
        }
        if ui.button("Export presets…").clicked() {
            let chosen = vec![true; self.list.len()];
            self.dialog = Some(Dialog::Export { chosen });
        }
        action
    }

    /// Shows the open dialog, if any. While `recording`, the active preset stays.
    pub fn dialog_ui(&mut self, ctx: &egui::Context, recording: bool) -> Option<Action> {
        let mut dialog = self.dialog.take()?;
        let modal = egui::Modal::new(egui::Id::unique("presets dialog")).show(ctx, |ui| {
            ui.set_width(theme::DIALOG_WIDTH);
            match &mut dialog {
                Dialog::New {
                    from,
                    name,
                    focused,
                } => self.new_ui(ui, from, name, focused),
                Dialog::Rename { name, focused } => self.rename_ui(ui, name, focused),
                Dialog::Delete { shown } => self.delete_ui(ui, recording, shown),
                Dialog::Export { chosen } => self.export_ui(ui, chosen),
                Dialog::Import {
                    file,
                    presets,
                    chosen,
                } => self.import_ui(ui, file, presets, chosen, recording),
            }
        });
        match modal.inner {
            Outcome::Apply(action) => Some(action),
            Outcome::Close => None,
            Outcome::Open if modal.should_close() => None,
            Outcome::Open => {
                self.dialog = Some(dialog);
                None
            }
        }
    }

    /// The dialog to add a preset named `name`, a copy of the preset at index `from` or
    /// an empty one. The offered name follows `from` until it is edited.
    fn new_ui(
        &self,
        ui: &mut egui::Ui,
        from: &mut Option<usize>,
        name: &mut String,
        focused: &mut bool,
    ) -> Outcome {
        ui.heading("New preset");
        ui.add_space(theme::GAP_SMALL);
        let before = *from;
        ui.horizontal(|ui| {
            let label = ui.label("Start from");
            let shown = from.map_or("Empty", |index| self.list[index].name.as_str());
            egui::ComboBox::from_id_salt("new preset from")
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    theme::selectable_value(ui, from, None, "Empty");
                    for (index, preset) in self.list.iter().enumerate() {
                        theme::selectable_value(ui, from, Some(index), preset.name.as_str());
                    }
                })
                .response
                .labelled_by(label.id);
        });
        if *from != before && *name == self.new_name(before) {
            *name = self.new_name(*from);
        }
        ui.add_space(theme::GAP_SMALL);
        let label = ui.label("Name");
        let pressed = self.name_ui(ui, label.id, "Create", name, focused, None);
        outcome(pressed, || Action::New {
            name: name.trim().to_owned(),
            from: *from,
        })
    }

    /// The dialog to rename the active preset to `name`.
    fn rename_ui(&mut self, ui: &mut egui::Ui, name: &mut String, focused: &mut bool) -> Outcome {
        let heading = ui.heading("Rename preset");
        ui.add_space(theme::GAP_SMALL);
        let pressed = self.name_ui(ui, heading.id, "Rename", name, focused, Some(self.active));
        match pressed {
            Pressed::Nothing => Outcome::Open,
            Pressed::Cancel => Outcome::Close,
            Pressed::Apply => {
                self.list[self.active].name = name.trim().to_owned();
                Outcome::Close
            }
        }
    }

    /// The field of the name of a preset, labelled by `label`, which tells why `name`
    /// cannot be one, and the buttons, with `apply` enabled while it can. The preset at
    /// index `own` may keep its name. The field takes the focus with its text selected
    /// unless it is `focused`, so Tab can move on; Enter applies.
    fn name_ui(
        &self,
        ui: &mut egui::Ui,
        label: egui::Id,
        apply: &str,
        name: &mut String,
        focused: &mut bool,
        own: Option<usize>,
    ) -> Pressed {
        let field = crate::widgets::theme::wide_field(ui.visuals(), name);
        let response = ui.add(field).labelled_by(label);
        if !*focused {
            *focused = true;
            response.request_focus();
            select_all(ui.ctx(), response.id, name);
        }
        let trimmed = name.trim();
        let taken = self
            .index_of(trimmed)
            .is_some_and(|index| Some(index) != own);
        let problem = if trimmed.is_empty() {
            Some("A preset needs a name")
        } else if taken {
            Some("Another preset has this name")
        } else {
            None
        };
        let problem_text = egui::RichText::new(problem.unwrap_or(" ")).color(ui.tokens().error);
        ui.label(problem_text);
        let entered = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let mut pressed = buttons_ui(ui, apply, problem.is_none());
        if entered && problem.is_none() {
            pressed = Pressed::Apply;
        } else if entered {
            // the name is to be fixed
            response.request_focus();
        }
        pressed
    }

    /// The dialog to confirm deleting the active preset, with Enter too once it was
    /// `shown`. Escape closes it, as it does any modal.
    fn delete_ui(&self, ui: &mut egui::Ui, recording: bool, shown: &mut bool) -> Outcome {
        ui.heading("Delete preset");
        ui.add_space(theme::GAP_SMALL);
        ui.label(format!(
            "Delete {} with its layout and connections?",
            self.active().name
        ));
        ui.add_space(theme::GAP_SMALL);
        let delete = egui::RichText::new("Delete").color(ui.tokens().error);
        let mut pressed = buttons_ui(ui, delete, !recording);
        // a focused button takes Enter itself
        let entered = ui.input(|input| input.key_pressed(egui::Key::Enter))
            && ui.memory(|memory| memory.focused().is_none());
        if pressed == Pressed::Nothing && *shown && !recording && entered {
            pressed = Pressed::Apply;
        }
        *shown = true;
        outcome(pressed, || Action::Delete)
    }

    fn export_ui(&self, ui: &mut egui::Ui, chosen: &mut [bool]) -> Outcome {
        ui.heading("Export presets");
        ui.add_space(theme::GAP_SMALL);
        ui.label("The presets to save to one file:");
        egui::ScrollArea::vertical()
            .max_height(240.0)
            .show(ui, |ui| {
                for (preset, chosen) in self.list.iter().zip(chosen.iter_mut()) {
                    ui.checkbox(chosen, preset.name.as_str());
                }
            });
        ui.add_space(theme::GAP_SMALL);
        let indices: Vec<usize> = (chosen.iter().enumerate())
            .filter_map(|(index, &chosen)| chosen.then_some(index))
            .collect();
        let pressed = buttons_ui(ui, "Export…", !indices.is_empty());
        outcome(pressed, || Action::Export(indices))
    }

    fn import_ui(
        &self,
        ui: &mut egui::Ui,
        file: &str,
        presets: &[Preset],
        chosen: &mut [bool],
        recording: bool,
    ) -> Outcome {
        ui.heading("Import presets");
        ui.add_space(theme::GAP_SMALL);
        ui.label(format!("The presets to import from {file}:"));
        // replacing the active preset changes the connections
        let locked =
            |preset: &Preset| recording && self.index_of(&preset.name) == Some(self.active);
        egui::ScrollArea::vertical()
            .max_height(240.0)
            .show(ui, |ui| {
                for (preset, chosen) in presets.iter().zip(chosen.iter_mut()) {
                    let existing = self.index_of(&preset.name);
                    let locked = locked(preset);
                    // a locked preset shows unchecked, and its choice comes back once
                    // recording stops
                    let mut shown = *chosen && !locked;
                    let checked = if locked { &mut shown } else { chosen };
                    ui.horizontal(|ui| {
                        ui.add_enabled(!locked, egui::Checkbox::new(checked, preset.name.as_str()))
                            .on_disabled_hover_text("Stop recording to replace the active preset");
                        if existing.is_some() {
                            let color = ui.tokens().warn;
                            ui.label(egui::RichText::new("replaces the existing one").color(color));
                        }
                    });
                }
            });
        ui.add_space(theme::GAP_SMALL);
        let taken: Vec<&Preset> = (presets.iter().zip(chosen.iter()))
            .filter(|&(preset, &chosen)| chosen && !locked(preset))
            .map(|(preset, _)| preset)
            .collect();
        let replaces = (taken.iter()).any(|preset| self.index_of(&preset.name).is_some());
        let apply = if replaces {
            "Import and replace"
        } else {
            "Import"
        };
        let pressed = buttons_ui(ui, apply, !taken.is_empty());
        outcome(pressed, || {
            Action::Imported(taken.into_iter().cloned().collect())
        })
    }
}

/// Selects all of `text` in the text field `id`.
fn select_all(ctx: &egui::Context, id: egui::Id, text: &str) {
    use egui::text::{CCursor, CCursorRange};
    if let Some(mut state) = egui::TextEdit::load_state(ctx, id) {
        let end = CCursor::new(text.chars().count());
        let all = CCursorRange::two(CCursor::new(0), end);
        state.cursor.set_char_range(Some(all));
        egui::TextEdit::store_state(ctx, id, state);
    }
}

/// The buttons at the bottom of a dialog: Cancel and the one that applies it, named
/// `apply` and enabled if `enabled`.
fn buttons_ui(ui: &mut egui::Ui, apply: impl Into<egui::WidgetText>, enabled: bool) -> Pressed {
    let mut pressed = Pressed::Nothing;
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if ui.add_enabled(enabled, egui::Button::new(apply)).clicked() {
            pressed = Pressed::Apply;
        }
        if ui.button("Cancel").clicked() {
            pressed = Pressed::Cancel;
        }
    });
    pressed
}

/// The outcome of a dialog whose button `pressed`, that asks for `action` when
/// applied.
fn outcome(pressed: Pressed, action: impl FnOnce() -> Action) -> Outcome {
    match pressed {
        Pressed::Nothing => Outcome::Open,
        Pressed::Cancel => Outcome::Close,
        Pressed::Apply => Outcome::Apply(action()),
    }
}

#[cfg(test)]
mod tests;
