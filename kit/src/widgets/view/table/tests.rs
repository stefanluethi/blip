use super::*;
use crate::store::MemoryStore;
use crate::store::testing::append;
use crate::store::traces::Samples;
use crate::widgets::testing::harness_builder;

#[test]
fn collapsed_branches_hide_their_rows() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_TABLE_COLUMNS, REQ_VIS_TABLE_ROWS
    let traces = [
        Trace::leaked("motor.speed", Some(5), Samples::Empty(0)),
        Trace::leaked("motor.state", Some(5), Samples::Empty(0)),
        Trace::leaked("sensor/temperature", None, Samples::Empty(0)),
    ];
    let tree = TraceTree::build(traces.iter().copied());
    let labels = |collapsed: &BTreeSet<String>| {
        let mut out = vec![];
        rows(&tree, "", 0, collapsed, &mut out);
        out.iter()
            .map(|row| format!("{}{}", " ".repeat(row.depth), row.label))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        labels(&BTreeSet::new()),
        ["motor", " speed", " state", "sensor", " temperature"]
    );
    let collapsed = BTreeSet::from(["/motor".to_owned()]);
    assert_eq!(labels(&collapsed), ["motor", "sensor", " temperature"]);
}

#[test]
fn records_have_a_column_per_field_in_the_chosen_order() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_TABLE_COLUMNS, REQ_VIS_TABLE_COLUMNS
    let mut model = MemoryStore::default();
    for (path, fields) in [("dev/a", ["temp", "volt"]), ("dev/b", ["temp", "fw"])] {
        append(
            &mut model.traces,
            0,
            path,
            proto::Data::Record(
                fields
                    .iter()
                    .map(|field| (field.to_string(), proto::Data::Uint(1)))
                    .collect(),
            ),
        );
    }
    let mut table = Table {
        layout: TableLayout::Records,
        traces: BTreeSet::from(["dev/a".to_owned(), "dev/b".to_owned(), "gone".to_owned()]),
        ..Table::default()
    };
    let paths: Vec<&str> = records(&model, &table.traces)
        .iter()
        .map(|record| record.path)
        .collect();
    assert_eq!(paths, ["dev/a", "dev/b"]);
    let columns = |table: &Table| -> Vec<String> {
        let records = records(&model, &table.traces);
        table
            .columns(&records)
            .into_iter()
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(columns(&table), ["fw", "temp", "volt"]);
    // columns missing from the order, like new fields, follow it
    table.column_order = vec!["volt".to_owned(), "gone".to_owned(), "fw".to_owned()];
    assert_eq!(columns(&table), ["volt", "fw", "temp"]);

    // the layout turns records into their fields and back
    // the layout turns records into their fields and back, other traces stay
    table.traces.remove("gone");
    table.traces.insert("cpu".to_owned());
    table.change_layout(&model, TableLayout::Traces);
    assert_eq!(
        table.traces,
        ["cpu", "dev/a.temp", "dev/a.volt", "dev/b.fw", "dev/b.temp"]
            .map(str::to_owned)
            .into()
    );
    table.traces.remove("dev/b.fw");
    table.traces.remove("dev/b.temp");
    table.change_layout(&model, TableLayout::Records);
    assert_eq!(table.traces, ["cpu", "dev/a"].map(str::to_owned).into());
}

#[test]
fn columns_move_before_or_after_the_one_dropped_on() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_TABLE_COLUMNS, REQ_VIS_TABLE_COLUMNS
    let columns = ["a", "b", "c", "d"];
    assert_eq!(moved(&columns, 0, 2), ["b", "c", "a", "d"]);
    assert_eq!(moved(&columns, 3, 1), ["a", "d", "b", "c"]);
}

#[test]
fn columns_are_hidden_and_formatted_in_the_properties() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_TABLE_COLUMNS, REQ_META_PROPS, REQ_VIS_TABLE_COLUMNS
    use egui_kittest::kittest::Queryable;

    let mut model = MemoryStore::default();
    append(
        &mut model.traces,
        0,
        "dev/a",
        proto::Data::Record(vec![
            ("temp".to_owned(), proto::Data::Uint(1)),
            ("name".to_owned(), proto::Data::String("x".to_owned())),
        ]),
    );
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "dev/a.temp".to_owned(),
        range: Some(proto::ExpectedRange {
            min: -10.0,
            max: 85.0,
        }),
        ..Default::default()
    });
    let table = Table {
        layout: TableLayout::Records,
        traces: BTreeSet::from(["dev/a".to_owned()]),
        ..Table::default()
    };
    let mut harness = harness_builder(egui::vec2(300.0, 300.0)).build_ui_state(
        move |ui, (table, formats): &mut (Table, Formats)| {
            table.columns_ui(ui, &model, formats);
        },
        (table, Formats::default()),
    );
    harness.run();
    // the range the target declares shows under the column
    harness.get_by_label("Expected -10 to 85");
    harness.get_by_label("temp").click();
    harness.run();
    assert_eq!(harness.state().0.hidden_columns, ["temp".to_owned()].into());
    // the string has no number format
    harness
        .get_by(|node| node.role() == egui::accesskit::Role::ComboBox && !node.is_disabled())
        .click();
    harness.run();
    harness.get_by_label("Hex").click();
    harness.run();
    assert_eq!(
        harness.state().1.of("*.temp"),
        crate::store::numbers::DisplayFormat::Hex
    );
}

#[test]
fn traces_are_listed_by_path_or_name_without_empty_ones() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_TABLE_COLUMNS, REQ_VIS_TABLE_ROWS
    let mut model = MemoryStore::default();
    for (seconds, path) in [(1, "cpu"), (1, "left/speed"), (3, "right/speed")] {
        append(
            &mut model.traces,
            seconds * 1_000_000_000,
            path,
            proto::Data::Float(1.0),
        );
    }
    let mut table = Table {
        traces: BTreeSet::from(["left/speed".to_owned(), "right/speed".to_owned()]),
        rows: TableRows::Paths,
        ..Table::default()
    };
    let labels = |table: &Table, t| {
        table
            .table_rows(&model, model.all_traces(), t)
            .iter()
            .map(|row| row.label.to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        labels(&table, Some(2_000_000_000)),
        ["left/speed", "right/speed"]
    );
    table.rows = TableRows::Names;
    assert_eq!(
        labels(&table, Some(2_000_000_000)),
        ["left/speed", "right/speed"]
    );
    table.show_empty = false;
    assert_eq!(labels(&table, Some(2_000_000_000)), ["speed"]);
}

#[test]
fn labelled_cells_write_the_label_until_the_default_is_chosen() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_TABLE_COLUMNS, REQ_META_LABELS
    use crate::store::numbers::DisplayFormat;
    use egui_kittest::kittest::Queryable;

    let mut model = MemoryStore::default();
    append(&mut model.traces, 0, "m", proto::Data::Uint(0));
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "m".into(),
        labels: [(0, "Idle".to_owned())].into(),
        ..Default::default()
    });
    let table = Table {
        traces: BTreeSet::from(["m".to_owned()]),
        ..Table::default()
    };
    let mut harness = harness_builder(egui::vec2(300.0, 200.0)).build_ui_state(
        move |ui, (table, formats): &mut (Table, Formats)| {
            table.show_table(ui, &model, formats, Some(0), &mut Invoker::default());
        },
        (table, Formats::default()),
    );
    harness.run();
    harness.get_by_label("Idle");
    harness
        .state_mut()
        .1
        .choose("m", DisplayFormat::Default, true);
    harness.run();
    harness.get_by_label("0");
    assert!(harness.query_by_label("Idle").is_none());
}

#[test]
fn a_sample_has_the_unit_of_its_trace_unless_it_is_null() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_TABLE_COLUMNS
    use proto::Data;
    let mut model = MemoryStore::default();
    let samples = [
        ("state", Data::String("null".to_owned())),
        ("state", Data::Null),
        ("u", Data::Float(1.5)),
        ("u", Data::Null),
    ];
    for (timestamp, (path, value)) in samples.into_iter().enumerate() {
        append(&mut model.traces, timestamp as u64, path, value);
        model.traces.set_metadata(&proto::TraceMetadata {
            path: path.into(),
            unit: "V".into(),
            ..Default::default()
        });
    }
    let written = |path: &str, t| {
        let value = sample_at(&model, path, Some(t)).unwrap().value;
        let text = value.format(&[], 4, None, Default::default(), None);
        with_unit_of(&model, path, &value, text)
    };
    // a text that reads null is a value
    assert_eq!(written("state", 0), "null V");
    assert_eq!(written("state", 1), "null");
    assert_eq!(written("u", 2), "1.5 V");
    assert_eq!(written("u", 3), "null");
}

#[test]
fn a_column_of_the_application_invokes_an_action_for_its_row() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_TABLE_COLUMNS
    use egui_kittest::kittest::Queryable as _;
    let mut model = MemoryStore::default();
    for path in ["pump/a", "pump/b"] {
        append(&mut model.traces, 0, path, proto::Data::Uint(1));
    }
    let table =
        crate::widgets::view::showing::<Table>(["pump/a", "pump/b"]).column("Reset", |ui, cell| {
            if ui.button(format!("Reset {}", cell.trace.path)).clicked() {
                let args = vec![("pump".to_owned(), proto::Data::from(cell.trace.path))];
                cell.invoke("sim", "reset", args);
            }
        });
    let mut harness = harness_builder(egui::vec2(500.0, 200.0)).build_ui_state(
        move |ui, (table, invoker): &mut (Table, Invoker)| {
            table.show_table(ui, &model, &Formats::default(), Some(0), invoker);
        },
        (table, Invoker::default()),
    );
    harness.run();
    // the column has its title and a cell for each trace
    harness.get_by_label("Reset");
    harness.get_by_label("Reset pump/a");
    harness.get_by_label("Reset pump/b").click();
    harness.run();

    let requests = harness.state_mut().1.take_outbox();
    let [(source, proto::Request::Invoke(invocation))] = requests.as_slice() else {
        panic!("one invocation, got {requests:?}");
    };
    assert_eq!(source, "sim");
    assert_eq!(invocation.path, "reset");
    assert_eq!(
        invocation.args,
        proto::Data::Record(vec![("pump".to_owned(), proto::Data::from("pump/b"))])
    );
}

#[test]
fn the_columns_of_the_application_are_not_saved() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_TABLE_COLUMNS
    let table = Table::default().column("Reset", |_, _| {});
    let saved = serde_json::to_value(&table).expect("a saved table");
    assert!(saved.get("custom").is_none());
    assert_eq!(table.clone().custom.len(), 1);
}

#[test]
fn the_name_of_a_declared_trace_says_it_has_no_samples_yet() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_TABLE_COLUMNS, REQ_META_HOVER, REQ_SEL_DECLARED_ROW
    use crate::widgets::testing::view_harness;
    use egui_kittest::kittest::Queryable;
    let mut model = MemoryStore::default();
    model.traces.set_metadata(&proto::TraceMetadata {
        path: "volt".to_owned(),
        description: "Supply".to_owned(),
        ..Default::default()
    });
    let table = Table {
        traces: BTreeSet::from(["volt".to_owned()]),
        ..Table::default()
    };
    let mut harness = view_harness(table, model, egui::vec2(400.0, 200.0), false);
    harness.run();
    // the mark of the tree in place of the type
    assert!(
        harness
            .query_by_label(egui_phosphor::regular::CIRCLE_DASHED)
            .is_some()
    );
    assert!(
        harness
            .query_by_label(egui_phosphor::regular::HASH)
            .is_none()
    );
    let at = harness.get_by_label("volt").rect().center();
    crate::widgets::testing::hover_tooltip(&mut harness, at);
    assert!(
        harness
            .query_by_label("volt\nNo samples yet\nSupply")
            .is_some()
    );
}

#[test]
fn ctrl_c_copies_the_row_under_the_pointer() {
    // verifies REQ_LIB_ACTIONS, REQ_LIB_TABLE_COLUMNS, REQ_VIS_HEATMAP, REQ_VIS_STATES
    // verifies REQ_VIS_TABLE, REQ_VIS_XY
    use egui_kittest::kittest::Queryable as _;
    let mut model = MemoryStore::default();
    for path in ["pump/a", "pump/b"] {
        append(&mut model.traces, 0, path, proto::Data::Uint(1));
    }
    let mut table = crate::widgets::view::showing::<Table>(["pump/a", "pump/b"]);
    let mut harness = harness_builder(egui::vec2(500.0, 200.0)).build_ui(move |ui| {
        table.show_table(
            ui,
            &model,
            &Formats::default(),
            Some(0),
            &mut Invoker::default(),
        );
    });
    harness.run();
    harness.get_by_label("b").hover();
    harness.run();
    harness.event(egui::Event::Copy);
    harness.step();
    let copied = &harness.output().platform_output.commands;
    assert_eq!(copied, &[egui::OutputCommand::CopyText("b\t1".to_owned())]);
}
