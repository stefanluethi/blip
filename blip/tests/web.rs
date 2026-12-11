//! The colours of the web page around the app, before and behind its canvas.

use blip_kit::widgets::theme::{DARK, LIGHT};

#[test]
fn the_page_takes_the_colours_of_the_theme() {
    // verifies REQ_APP_SF_SCALE
    let read = |file| std::fs::read_to_string(format!("{}/{file}", env!("CARGO_MANIFEST_DIR")));
    let (index, manifest) = (
        read("index.html").unwrap(),
        read("assets/manifest.json").unwrap(),
    );
    // the colour after the last of the texts, each found after the one before it
    for (file, texts, color) in [
        (&index, &["light)\" content="][..], LIGHT.band),
        (&index, &["dark)\" content="], DARK.band),
        (&index, &["body {", "background:"], LIGHT.canvas),
        (&index, &["dark) {", "background:"], DARK.canvas),
        (&manifest, &["\"theme_color\":"], LIGHT.band),
        (&manifest, &["\"background_color\":"], LIGHT.canvas),
    ] {
        let rest = (texts.iter()).fold(file.as_str(), |rest, text| {
            rest.split_once(text).expect(text).1
        });
        let found = rest.trim_start().trim_start_matches('"');
        let [r, g, b, _] = color.to_array();
        assert_eq!(&found[..7], format!("#{r:02x}{g:02x}{b:02x}"), "{texts:?}");
    }
}
