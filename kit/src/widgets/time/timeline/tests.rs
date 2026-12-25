use super::*;
use crate::store::MemoryStore;
use crate::store::testing::{receive, record, sample};
use crate::widgets::testing::{click_at, drag, harness_builder, hover_tooltip};
use egui_kittest::Harness;

/// The time range, the data and where the timeline was shown.
type State = (TimeRange, MemoryStore, egui::Rect);

/// A harness showing the timeline over values from 0 to 100 seconds and an error at
/// 30 seconds, with a live window of 20 seconds.
fn harness() -> Harness<'static, State> {
    harness_until(100)
}

/// Like [`harness`], with values until `last` seconds.
fn harness_until(last: u64) -> Harness<'static, State> {
    let mut model = MemoryStore::default();
    for second in 0..=last {
        receive_value(&mut model, second);
    }
    receive_log(&mut model, 30_000_000_000, proto::level::ERROR, "oops");
    let mut harness = harness_builder(egui::vec2(1000.0, 60.0)).build_ui_state(
        |ui, (time, model, rect): &mut State| {
            time.update(model, 0.0);
            let top_left = ui.cursor().min;
            show(time, ui, model);
            *rect = egui::Rect::from_min_max(top_left, ui.min_rect().max);
        },
        (TimeRange::default(), model, egui::Rect::NOTHING),
    );
    harness.run();
    harness
}

/// Receives a value of `a` at `second` seconds into `model`.
fn receive_value(model: &mut MemoryStore, second: u64) {
    receive(model, "", &sample(second * 1_000_000_000, "a", 1.0));
}

/// Receives a log record at `timestamp` nanoseconds into `model`.
fn receive_log(model: &mut MemoryStore, timestamp: u64, level: u8, message: &str) {
    receive(model, "", &record(timestamp, "", level, message));
}

/// The x coordinate of `t` seconds while the timeline shows all data, and the y
/// coordinates of the ruler, the middle of the track and the bars of the logs.
fn at(harness: &Harness<'_, State>, t: f64) -> (f32, f32, f32, f32) {
    let rect = harness.state().2;
    let x = rect.left() + (t / 100.0) as f32 * rect.width();
    // the track is as high as the controls, by default 18 points
    let ruler = rect.top() + 4.0;
    let track = rect.bottom() - 9.0;
    let logs = rect.bottom() - 2.0;
    (x, ruler, track, logs)
}

/// Scrolls the mouse wheel by `delta` points at `pos`, passed through
/// [`take_wheel`](super::super::take_wheel) as by the app.
fn wheel(harness: &mut Harness<'_, State>, pos: egui::Pos2, delta: egui::Vec2) {
    harness.hover_at(pos);
    harness.run();
    let ctx = harness.ctx.clone();
    let input = harness.input_mut();
    input.events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta,
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
        source: egui::MouseWheelSource::Wheel,
    });
    super::super::take_wheel(&ctx, input);
    harness.run();
}

fn assert_near(value: f64, expected: f64) {
    // a point of the timeline is about 0.1 seconds
    assert!((value - expected).abs() < 0.5, "{value} is not {expected}");
}

#[test]
fn dragging_the_start_of_the_thumb_lengthens_the_window_and_stays_live() {
    // verifies REQ_VIS_TIMELINE_THUMB
    let mut harness = harness();
    let (from, _, y, _) = at(&harness, 80.0);
    let (to, ..) = at(&harness, 60.0);
    drag(&mut harness, egui::pos2(from, y), egui::pos2(to, y));
    let time = &harness.state().0;
    assert!(time.is_live() && time.is_playing());
    let (start, end) = time.range().unwrap();
    assert_near(start, 60.0);
    assert_eq!(end, 100.0);
}

#[test]
fn dragging_the_end_of_the_thumb_pauses_the_window_there() {
    // verifies REQ_VIS_TIMELINE_THUMB
    let mut harness = harness();
    let (from, _, y, _) = at(&harness, 100.0);
    let (to, ..) = at(&harness, 90.0);
    drag(&mut harness, egui::pos2(from - 1.0, y), egui::pos2(to, y));
    let time = &harness.state().0;
    assert!(!time.is_live() && !time.is_playing());
    let (start, end) = time.range().unwrap();
    assert_near(start, 80.0);
    assert_near(end, 90.0);
}

/// Like [`harness`], recording with a connection open, `quiet` seconds after the newest
/// value.
fn quiet_harness(quiet: f64) -> Harness<'static, State> {
    let mut harness = harness();
    let time = &mut harness.state_mut().0;
    (time.recording, time.connected) = (true, true);
    // the frames are at 0 seconds
    time.run_from = Some((100.0, -quiet));
    harness.run();
    assert_eq!(time_of(&harness), (true, 80.0 + quiet, 100.0 + quiet));
    harness
}

/// Whether the range is live, its start and its end.
fn time_of(harness: &Harness<'_, State>) -> (bool, f64, f64) {
    let time = &harness.state().0;
    let (start, end) = time.range().unwrap();
    (time.is_live(), start, end)
}

#[test]
fn holding_the_end_of_a_live_thumb_past_the_newest_data_keeps_the_window() {
    // verifies REQ_VIS_TIMELINE_THUMB
    // on both sides of the newest data
    for beside in [-1.0, 1.0] {
        let mut harness = quiet_harness(2.0);
        let (x, _, y, _) = at(&harness, 100.0);
        let edge = egui::pos2(x + beside, y);
        harness.hover_at(edge);
        harness.run();
        harness.drag_at(edge);
        harness.run();
        for up in [8.0, 0.0, 8.0, 0.0] {
            harness.hover_at(edge - egui::vec2(0.0, up));
            harness.run();
            assert_eq!(time_of(&harness), (true, 82.0, 102.0), "{beside}");
        }
        // it follows the pointer from there, into the gap too, and is live at its end
        for (t, live, expected) in [
            (90.0, false, 90.0),
            (101.0, false, 101.0),
            (110.0, true, 102.0),
        ] {
            harness.hover_at(egui::pos2(at(&harness, t).0, y));
            harness.run();
            let (is_live, start, end) = time_of(&harness);
            assert_eq!(is_live, live, "{t}");
            assert_near(start, 82.0);
            assert_near(end, expected);
        }
    }

    // a range past the end of the timeline has no edge there to drag
    let mut harness = quiet_harness(30.0);
    let (from, _, y, _) = at(&harness, 100.0);
    let (to, ..) = at(&harness, 95.0);
    drag(&mut harness, egui::pos2(from + 1.0, y), egui::pos2(to, y));
    assert_eq!(time_of(&harness), (true, 110.0, 130.0));
}

#[test]
fn dragging_a_live_thumb_past_the_newest_data_moves_the_window() {
    // verifies REQ_VIS_TIMELINE_THUMB
    let mut harness = quiet_harness(10.0);
    let (from, _, y, _) = at(&harness, 95.0);
    let (to, ..) = at(&harness, 90.0);
    drag(&mut harness, egui::pos2(from, y), egui::pos2(to, y));
    let (live, start, end) = time_of(&harness);
    assert!(!live);
    assert_near(start, 85.0);
    assert_near(end, 105.0);
}

#[test]
fn dragging_the_thumb_moves_the_window() {
    // verifies REQ_VIS_TIMELINE_THUMB
    let mut harness = harness();
    let (from, _, y, _) = at(&harness, 90.0);
    let (to, ..) = at(&harness, 50.0);
    drag(&mut harness, egui::pos2(from, y), egui::pos2(to, y));
    let (start, end) = harness.state().0.range().unwrap();
    assert_near(start, 40.0);
    assert_near(end, 60.0);
}

#[test]
fn pressing_on_the_ruler_sets_the_cursor() {
    // verifies REQ_VIS_TIMELINE_SCRUB
    let mut harness = harness();
    let (x, y, ..) = at(&harness, 50.0);
    click_at(&mut harness, egui::pos2(x, y));
    let time = &harness.state().0;
    assert!(!time.is_live());
    let cursor = time.cursor().unwrap();
    assert_near(cursor, 50.0);
    // the window moves to show the cursor, around it
    let (start, end) = time.range().unwrap();
    assert!(start <= cursor && cursor <= end);
    assert_near(start, 40.0);
}

#[test]
fn pressing_on_the_ruler_within_the_window_keeps_it() {
    // verifies REQ_VIS_TIMELINE
    let mut harness = harness();
    let (x, y, ..) = at(&harness, 90.0);
    click_at(&mut harness, egui::pos2(x, y));
    let time = &harness.state().0;
    assert_near(time.cursor().unwrap(), 90.0);
    assert_eq!(time.range(), Some((80.0, 100.0)));
}

#[test]
fn pressing_the_track_beside_the_thumb_centres_the_window_there() {
    // verifies REQ_VIS_TIMELINE_JUMP
    let mut harness = harness();
    let (x, _, y, _) = at(&harness, 50.0);
    click_at(&mut harness, egui::pos2(x, y));
    let (start, end) = harness.state().0.range().unwrap();
    assert_near(start, 40.0);
    assert_near(end, 60.0);

    // also while the live range has run on past the newest data
    let mut harness = quiet_harness(30.0);
    let (near, ..) = at(&harness, 95.0);
    click_at(&mut harness, egui::pos2(near, y));
    let (live, start, end) = time_of(&harness);
    assert!(!live);
    assert_near(start, 85.0);
    assert_near(end, 105.0);

    // dragging on from there goes on moving it
    let mut harness = self::harness();
    let (to, ..) = at(&harness, 30.0);
    drag(&mut harness, egui::pos2(x, y), egui::pos2(to, y));
    let (start, end) = harness.state().0.range().unwrap();
    assert_near(start, 20.0);
    assert_near(end, 40.0);
}

#[test]
fn scrubbing_along_the_ruler_moves_the_cursor_within_the_data() {
    // verifies REQ_VIS_TIMELINE_SCRUB
    // 101 seconds of data, shown as 120
    let mut harness = harness_until(101);
    let rect = harness.state().2;
    let pos = |t: f64| {
        egui::pos2(
            rect.left() + (t / 120.0) as f32 * rect.width(),
            rect.top() + 4.0,
        )
    };
    harness.hover_at(pos(50.0));
    harness.run();
    harness.drag_at(pos(50.0));
    harness.run();
    // the time at the pointer, and the cursor there within the data
    for (t, cursor) in [(30.0, 30.0), (110.0, 101.0), (-0.5, 0.0), (80.0, 80.0)] {
        harness.hover_at(pos(t));
        harness.run();
        let time = &harness.state().0;
        assert_near(time.cursor().unwrap(), cursor);
        let (start, end) = time.range().unwrap();
        assert!(start <= cursor && cursor <= end, "{start} {end} {cursor}");
    }

    // until the release, data that arrives leaves the scale as it was
    for second in 102..=130 {
        receive_value(&mut harness.state_mut().1, second);
    }
    harness.hover_at(pos(60.0));
    harness.run();
    assert_near(harness.state().0.cursor().unwrap(), 60.0);
    harness.drop_at(pos(60.0));
    harness.run();
    // then the timeline shows 140 seconds
    click_at(&mut harness, pos(60.0));
    assert_near(harness.state().0.cursor().unwrap(), 70.0);
}

#[test]
fn hovering_the_bar_of_log_records_lists_them() {
    // verifies REQ_VIS_TIMELINE_LOGS
    use egui_kittest::kittest::Queryable;
    let mut harness = harness();
    let (x, .., y) = at(&harness, 30.1);
    let hover = |harness: &mut Harness<'_, State>| hover_tooltip(harness, egui::pos2(x, y));
    let assert_shown = |harness: &Harness<'_, State>, label: &str, shown: bool| {
        let found = harness.query_by_label(label).is_some();
        assert_eq!(found, shown, "{label}");
    };
    hover(&mut harness);
    let base = harness.state().1.time_base().unwrap_or_default();
    for label in [
        &base.format(30_000_000_000, 3),
        "ERROR",
        "oops",
        "Click to go there",
    ] {
        assert_shown(&harness, label, true);
    }

    // nine more in the same step, of which it lists the first eight in all
    for record in 1..=9 {
        let timestamp = 30_000_000_000 + record * 10_000_000;
        let message = format!("note {record}");
        receive_log(
            &mut harness.state_mut().1,
            timestamp,
            proto::level::INFO,
            &message,
        );
    }
    hover(&mut harness);
    for (label, shown) in [
        ("oops", true),
        ("note 7", true),
        ("note 8", false),
        ("and 2 more", true),
        ("Click to go to the most severe", true),
    ] {
        assert_shown(&harness, label, shown);
    }
}

#[test]
fn the_empty_timeline_says_how_to_get_data() {
    // verifies REQ_LIB_TIME_API, REQ_VIS_TIMELINE
    let mut time = TimeRange::default();
    assert_eq!(
        empty_hint(&time),
        "Connect to an outpost or open a recording"
    );
    time.set_connected(true);
    assert_eq!(empty_hint(&time), "Press Record to collect data");
    time.recording = true;
    assert_eq!(empty_hint(&time), "Waiting for data");
}

#[test]
fn hovering_a_gap_tells_how_long_it_lasts() {
    // verifies REQ_VIS_TIMELINE
    use egui_kittest::kittest::Queryable;
    let mut model = MemoryStore::default();
    for second in (0..=40).chain(70..=100) {
        receive_value(&mut model, second);
    }
    let mut harness = harness_builder(egui::vec2(1000.0, 60.0)).build_ui_state(
        |ui, (time, model, rect): &mut State| {
            time.update(model, 0.0);
            let top_left = ui.cursor().min;
            show(time, ui, model);
            *rect = egui::Rect::from_min_max(top_left, ui.min_rect().max);
        },
        (TimeRange::default(), model, egui::Rect::NOTHING),
    );
    harness.run();
    let (x, _, y, _) = at(&harness, 55.0);
    harness.hover_at(egui::pos2(x, y));
    harness.run();
    harness.run();
    assert!(
        harness
            .query_all_by_label_contains("No data for")
            .next()
            .is_some(),
        "no hover over the gap"
    );
}

#[test]
fn the_first_label_of_a_new_day_has_the_date() {
    // verifies REQ_VIS_TIMELINE
    assert_eq!(local_day(TimeBase::SinceBoot, 90_000_000_000_000), None);
    // a day apart in local time
    let day = 86_400_000_000_000;
    let noon = 1_700_000_000_000_000_000 / day * day + day / 2;
    let today = local_day(TimeBase::Unix, noon).unwrap();
    assert_eq!(local_day(TimeBase::Unix, noon + day), Some(today + 1));
}

#[test]
fn clicking_the_bar_of_a_log_record_goes_to_it() {
    // verifies REQ_VIS_TIMELINE_LOGS
    let mut harness = harness();
    // just after it, in its bin
    let (x, .., y) = at(&harness, 30.1);
    click_at(&mut harness, egui::pos2(x, y));
    let time = &harness.state().0;
    assert_eq!(time.cursor(), Some(30.0));
    assert_eq!(time.range(), Some((20.0, 40.0)));
}

#[test]
fn scrolling_zooms_the_timeline_and_not_the_window() {
    // verifies REQ_VIS_TIMELINE_ZOOM
    let mut harness = harness();
    let (x, _, y, _) = at(&harness, 50.0);
    wheel(&mut harness, egui::pos2(x, y), egui::vec2(0.0, 100.0));
    let time = &harness.state().0;
    assert_eq!(time.range(), Some((80.0, 100.0)));
    let (start, end) = view(time).unwrap();
    assert!(end - start < 90.0, "{start} {end}");
    // around the pointer
    assert!(start > 0.0 && end < 100.0 && start < 50.0 && end > 50.0);
    assert!(!time.overview.unwrap().follows);

    // scrolling sideways moves it within the data, at the end following it
    wheel(&mut harness, egui::pos2(x, y), egui::vec2(-2000.0, 0.0));
    let time = &harness.state().0;
    assert_eq!(view(time).unwrap().1, 100.0);
    assert!(time.overview.unwrap().follows);

    // zooming out as far as all data shows all of it again
    wheel(&mut harness, egui::pos2(x, y), egui::vec2(0.0, -400.0));
    assert_eq!(harness.state().0.overview, None);
    assert_eq!(view(&harness.state().0), Some((0.0, 100.0)));
}

#[test]
fn scrolling_a_little_at_a_time_zooms_in_from_all_data() {
    // verifies REQ_VIS_TIMELINE_ZOOM
    // 101 seconds of data, shown as 120
    let mut harness = harness_until(101);
    assert_eq!(view(&harness.state().0), Some((0.0, 120.0)));
    let (x, _, y, _) = at(&harness, 50.0);
    for _ in 0..10 {
        wheel(&mut harness, egui::pos2(x, y), egui::vec2(0.0, 5.0));
    }
    let (start, end) = view(&harness.state().0).unwrap();
    assert!(end - start < 101.0 * 0.85, "{start} {end}");
}

#[test]
fn zooming_into_the_shortest_span_does_not_panic() {
    // verifies REQ_VIS_TIMELINE_ZOOM
    // Unix times are too coarse to tell apart the ends of a window of 1 ms exactly
    let first = 1.7e9;
    for extra in [0.0, 1.0e-8, 1.0e-7, 2.0e-7, 5.0e-7, 1.0e-6] {
        let latest = first + MIN_WINDOW + extra;
        let mut time = TimeRange {
            span: Some((first, latest)),
            ..TimeRange::default()
        };
        let scale = Scale {
            x: egui::Rangef::new(0.0, 100.0),
            start: first,
            duration: latest - first,
        };
        for x in [0.0, 50.0, 100.0] {
            zoom(&mut time, &scale, x, 0.5);
            if let Some((start, end)) = view(&time) {
                assert!(start >= first && end <= latest + 1.0e-6, "{start} {end}");
            }
        }
    }
}

#[test]
fn ruler_ticks_are_round_in_the_shown_time() {
    // verifies REQ_VIS_TIMELINE
    // at whole hours since boot
    assert_eq!(first_tick(100.0, 3600.0, 0.0, 0), 3600.0);
    // at whole local hours half an hour ahead of UTC
    assert_eq!(first_tick(100.0, 3600.0, 1800.0, 0), 1800.0);
    assert_eq!(first_tick(1800.0, 3600.0, 1800.0, 0), 1800.0);
    // counting from an origin 10 minutes and 1 ns past a whole hour
    let origin = 1_700_002_800_000_000_000 + 600_000_000_001;
    let tick = first_tick(100.0, 3600.0, 0.0, origin);
    assert!((tick - (3000.0 - 1.0e-9)).abs() < 1.0e-6, "{tick}");
}

#[test]
fn a_zoomed_timeline_follows_the_newest_data_from_its_end() {
    // verifies REQ_VIS_TIMELINE_ZOOM
    let mut time = TimeRange {
        span: Some((0.0, 100.0)),
        ..TimeRange::default()
    };
    time.overview = Some(Overview {
        start: 70.0,
        duration: 30.0,
        follows: true,
    });
    time.span = Some((0.0, 110.0));
    assert_eq!(view(&time), Some((80.0, 110.0)));
    time.overview = Some(Overview {
        start: 20.0,
        duration: 30.0,
        follows: false,
    });
    assert_eq!(view(&time), Some((20.0, 50.0)));
}

#[test]
fn showing_all_data_rescales_in_steps() {
    // verifies REQ_VIS_TIMELINE_ZOOM
    assert_eq!(fit_duration(100.0), 100.0);
    assert_eq!(fit_duration(101.0), 120.0);
    assert_eq!(fit_duration(37.0), 40.0);
    assert_eq!(fit_duration(39.9), 40.0);
}

#[test]
fn the_filling_newest_bin_does_not_rescale_the_bars() {
    // verifies REQ_VIS_TIMELINE_BARS
    let value = |seconds: f64| sample((seconds * 1.0e9).round() as u64, "a", 1.0);
    let mut model = MemoryStore::default();
    // 10 values a second for 10 seconds, in bins of a second
    for tenth in 0..100 {
        receive(&mut model, "", &value(f64::from(tenth) / 10.0));
    }
    let scale = Scale {
        x: egui::Rangef::new(0.0, 11.0 * MIN_BIN_WIDTH),
        start: 0.0,
        duration: 11.0,
    };
    let time = |latest| TimeRange {
        span: Some((0.0, latest)),
        ..TimeRange::default()
    };
    let bins = Bins::of(&model, &time(9.9), &scale);
    assert_eq!(bins.step, 1_000_000_000);
    assert_eq!(bins.newest_bin(), Some(9));
    assert_eq!(bins.scale_max(), (10.0, 0));

    // a burst early in the newest bin neither looks large nor rescales the others
    for thousandth in 0..30 {
        receive(
            &mut model,
            "",
            &value(10.0 + f64::from(thousandth) / 1000.0),
        );
    }
    let bins = Bins::of(&model, &time(10.029), &scale);
    assert_eq!(bins.newest_bin(), Some(10));
    assert_eq!(bins.scale_max(), (10.0, 0));
    assert_eq!(bins.rate(10), 30.0);
}

#[test]
fn zooming_in_at_the_shortest_span_changes_nothing() {
    // verifies REQ_VIS_TIMELINE_ZOOM
    let overview = Some(Overview {
        start: 50.0,
        duration: MIN_WINDOW,
        follows: false,
    });
    let mut time = TimeRange {
        span: Some((0.0, 100.0)),
        overview,
        ..TimeRange::default()
    };
    let scale = Scale {
        x: egui::Rangef::new(0.0, 100.0),
        start: 50.0,
        duration: MIN_WINDOW,
    };
    zoom(&mut time, &scale, 75.0, 0.5);
    assert_eq!(time.overview, overview);
}

#[test]
fn long_runs_without_samples_are_gaps() {
    // verifies REQ_VIS_TIMELINE
    // 70 samples in 10 seconds: a gap lasts 10 / 70 * 10 s, three bins of 0.5 s
    let mut counts = vec![5u32; 20];
    counts[3] = 0;
    counts[8..13].fill(0);
    let duration = 20.0 * 0.5;
    assert_eq!(gaps(&counts, duration), vec![(8..13)]);
    // also at the end, now five bins with fewer samples
    counts[15..].fill(0);
    assert_eq!(gaps(&counts, duration), [8..13, 15..20]);
    assert!(gaps(&[0, 0, 1, 0], 4.0).is_empty());
}

#[test]
fn sparse_samples_leave_no_gaps() {
    // verifies REQ_VIS_TIMELINE
    // a sample a second, binned by 10 ms
    let mut counts = vec![0u32; 1000];
    for second in 0..10 {
        counts[second * 100] = 1;
    }
    assert!(gaps(&counts, 10.0).is_empty());
}

#[test]
fn label_steps_are_round() {
    // verifies REQ_VIS_TIMELINE
    let steps = [
        (0.003, 0.005),
        (0.7, 1.0),
        (12.0, 20.0),
        (45.0, 60.0),
        (1000.0, 1800.0),
        (5000.0, 7200.0),
        (200_000.0, 259_200.0),
    ];
    for (min, step) in steps {
        let found = label_step(min);
        assert!((found - step).abs() < step * 1.0e-9, "{min}: {found}");
    }
}

#[test]
fn clamp_within_lets_the_lower_bound_win() {
    // verifies REQ_VIS_TIMELINE_THUMB
    assert_eq!(clamp_within(5.0, 0.0, 10.0), 5.0);
    assert_eq!(clamp_within(-1.0, 0.0, 10.0), 0.0);
    assert_eq!(clamp_within(11.0, 0.0, 10.0), 10.0);
    assert_eq!(clamp_within(5.0, 10.0, 0.0), 10.0);
    assert_eq!(clamp_within(f64::NAN, 0.0, 10.0), 10.0);
}

#[test]
fn the_thumb_points_to_where_the_window_goes_on_beyond_the_zoomed_timeline() {
    // verifies REQ_VIS_TIMELINE_BEYOND
    // the timeline shows 10 to 30 seconds on 100 points
    let scale = Scale {
        x: egui::Rangef::new(0.0, 100.0),
        start: 10.0,
        duration: 20.0,
    };
    let rows = [
        ("cut left", (1.0, 20.0), true, (true, false)),
        ("cut right", (20.0, 40.0), true, (false, true)),
        ("cut both", (5.0, 35.0), true, (true, true)),
        ("outside left", (1.0, 5.0), true, (true, false)),
        ("outside right", (35.0, 40.0), true, (false, true)),
        ("inside", (12.0, 28.0), true, (false, false)),
        (
            "live at the end",
            (25.0, 30.0 + 1.0e-6),
            true,
            (false, false),
        ),
        ("all data shown", (1.0, 20.0), false, (false, false)),
    ];
    for (name, range, zoomed, sides) in rows {
        assert_eq!(beyond(range, &scale, zoomed), sides, "{name}");
    }
}
