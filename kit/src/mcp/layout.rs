//! The presets file `write_layout` writes: a preset of views, which blip opens with
//! `--layout` or Import.

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone, Copy, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum Arrange {
    /// One tab per view.
    #[default]
    Tabs,
    /// The views one above the other.
    Rows,
    /// The views side by side.
    Columns,
}

#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum ViewType {
    Plot,
    States,
    Table,
    Xy,
    Distribution,
    Heatmap,
    Logs,
    Actions,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ViewArg {
    /// The type of the view.
    #[serde(rename = "type")]
    kind: ViewType,
    /// The title of the view, its type by default.
    name: Option<String>,
    /// The trace paths it shows, the log paths for `logs`, the action paths for
    /// `actions`.
    paths: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct WriteLayout {
    /// The file to write, on the host of the server.
    pub(super) path: String,
    /// The name of the preset, `blip-mcp` and the time by default.
    pub(super) preset: Option<String>,
    /// The views, at least one.
    pub(super) views: Vec<ViewArg>,
    /// How to arrange several views, `tabs` by default.
    pub(super) arrange: Option<Arrange>,
}

impl ViewArg {
    /// The saved form of the view: its variant, the field that holds the paths and the
    /// default name.
    fn node(&self) -> Value {
        let (variant, field, name) = match self.kind {
            ViewType::Plot => ("Plot", "traces", "Plot"),
            ViewType::States => ("States", "traces", "States"),
            ViewType::Table => ("Table", "traces", "Table"),
            ViewType::Xy => ("Xy", "traces", "XY"),
            ViewType::Distribution => ("Distribution", "traces", "Distribution"),
            ViewType::Heatmap => ("Heatmap", "traces", "Heatmap"),
            ViewType::Logs => ("Logs", "paths", "Logs"),
            ViewType::Actions => ("Actions", "shown", "Actions"),
        };
        let name = self.name.as_deref().unwrap_or(name);
        json!({"View": {"name": name, "kind": {variant: {field: self.paths}}}})
    }
}

/// The presets file with one preset `name` of `views` in `arrange`, and the
/// `connections` as (name, address).
pub(super) fn presets_file(
    name: &str,
    views: &[ViewArg],
    arrange: Arrange,
    connections: &[(&str, &str)],
) -> Value {
    let mut nodes: Vec<Value> = views.iter().map(ViewArg::node).collect();
    let layout = if nodes.len() == 1 {
        nodes.remove(0)
    } else {
        let kind = match arrange {
            Arrange::Tabs => "Tabs",
            Arrange::Rows => "Vertical",
            Arrange::Columns => "Horizontal",
        };
        json!({"Group": {"name": "Views", "kind": kind, "children": nodes}})
    };
    let connections: Vec<Value> = (connections.iter())
        .map(|(name, address)| json!({"name": name, "address": address}))
        .collect();
    json!({
        "version": 3,
        "presets": [{"name": name, "connections": connections, "layout": layout}],
    })
}

#[cfg(all(test, feature = "workbench"))]
mod tests;
