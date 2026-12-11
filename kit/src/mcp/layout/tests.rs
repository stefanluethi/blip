use super::*;
use crate::workbench::connections::Connection;
use crate::workbench::layout::{Layout, Node};
use crate::workbench::presets::{self, Presets};

const TYPES: [(&str, &str, &str, &str); 8] = [
    ("plot", "Plot", "traces", "Plot"),
    ("states", "States", "traces", "States"),
    ("table", "Table", "traces", "Table"),
    ("xy", "Xy", "traces", "XY"),
    ("distribution", "Distribution", "traces", "Distribution"),
    ("heatmap", "Heatmap", "traces", "Heatmap"),
    ("logs", "Logs", "paths", "Logs"),
    ("actions", "Actions", "shown", "Actions"),
];

fn views() -> Vec<ViewArg> {
    let views = (TYPES.iter().enumerate())
        .map(|(i, (kind, ..))| json!({"type": kind, "paths": [format!("p{i}")]}));
    serde_json::from_value(Value::Array(views.collect())).unwrap()
}

fn read(file: &Value) -> Vec<presets::Preset> {
    presets::read("f", &serde_json::to_vec(file).unwrap()).unwrap()
}

#[test]
fn written_layouts_load_in_the_workbench() {
    // verifies REQ_LIB_MCP_LAYOUT
    let connections = [("sim", "ws://sim:1/ws")];
    for (arrange, kind) in [
        (Arrange::Tabs, "Tabs"),
        (Arrange::Rows, "Vertical"),
        (Arrange::Columns, "Horizontal"),
    ] {
        let file = presets_file("p", &views(), arrange, &connections);
        assert_eq!(file["version"], 3);
        let mut loaded = read(&file);
        assert_eq!(loaded.len(), 1);
        let preset = loaded.remove(0);
        assert_eq!(
            preset.connections,
            [Connection {
                name: "sim".into(),
                address: "ws://sim:1/ws".into()
            }]
        );
        let Some(Node::Group(group)) = &preset.layout else {
            panic!("a group");
        };
        assert_eq!(group.kind.name(), kind);
        assert_eq!(group.children.len(), 8);
        for (i, (child, (.., variant, field, name))) in group.children.iter().zip(TYPES).enumerate()
        {
            let Node::View(view) = child else {
                panic!("a view")
            };
            assert_eq!(view.name, name);
            assert_eq!(
                serde_json::to_value(&view.kind).unwrap()[variant][field],
                json!([format!("p{i}")])
            );
        }
        assert!(Layout::from_saved(preset.layout).to_saved().is_some());
    }
}

#[test]
fn one_view_is_the_layout_and_the_preset_joins_the_others() {
    // verifies REQ_LIB_MCP_LAYOUT
    let one = &views()[..1];
    let file = presets_file("Agent", one, Arrange::Tabs, &[]);
    let loaded = read(&file);
    assert!(matches!(loaded[0].layout, Some(Node::View(_))));
    let mut presets = Presets::default();
    presets.import(loaded);
    assert_eq!(presets.names(), ["Default", "Agent"]);
}
