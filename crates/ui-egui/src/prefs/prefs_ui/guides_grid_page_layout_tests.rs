//! Preferences › Guides, Grid & Slices: groups, named colour lists and guide style without Dots (#18986).

use craft::ui::patterns::preferences::{PreferencesModel, RuleKind, SettingsDocument, SettingsDraft};
use photocraft_engine::prefs;
use serde_json::json;

use super::fields::{PrefPages, choice_label, rules};

fn page_doc() -> SettingsDocument<PrefPages> {
    SettingsDocument::new(PrefPages::default()).expect("defaults").rules(rules(&egui::Context::default()))
}

#[test]
fn guides_grid_and_slices_groups_are_guides_grid_slices_in_order() {
    let doc = page_doc();
    let page = PreferencesModel::pages(&doc).into_iter().find(|p| p.id == "guidesGridAndSlices").expect("the page");
    let titles: Vec<Option<&str>> = page.groups.iter().map(|g| g.title).collect();
    assert_eq!(titles, [Some("Guides"), Some("Grid"), Some("Slices")]);
}

#[test]
fn guides_grid_and_slices_rows_sit_in_their_groups() {
    let doc = page_doc();
    let page = PreferencesModel::pages(&doc).into_iter().find(|p| p.id == "guidesGridAndSlices").expect("the page");
    let keys = |title: &str| -> Vec<&str> {
        page.groups.iter().find(|g| g.title == Some(title)).expect(title).rows.iter().map(|r| r.key).collect()
    };
    assert_eq!(keys("Guides"), ["guidesGridAndSlices.guideColor", "guidesGridAndSlices.guideStyle", "guidesGridAndSlices.smartGuideColor"]);
    assert_eq!(
        keys("Grid"),
        [
            "guidesGridAndSlices.gridColor",
            "guidesGridAndSlices.gridStyle",
            "guidesGridAndSlices.gridlineEvery",
            "guidesGridAndSlices.gridUnit",
            "guidesGridAndSlices.subdivisions"
        ]
    );
    assert_eq!(keys("Slices"), ["guidesGridAndSlices.sliceColor", "guidesGridAndSlices.showSliceNumbers"]);
}

#[test]
fn guides_grid_and_slices_labels_match_the_reference() {
    let doc = page_doc();
    let page = PreferencesModel::pages(&doc).into_iter().find(|p| p.id == "guidesGridAndSlices").expect("the page");
    let label = |key: &str| page.groups.iter().flat_map(|g| &g.rows).find(|r| r.key == key).expect(key).label;
    assert_eq!(label("guidesGridAndSlices.gridlineEvery"), "Gridline Every");
    assert_eq!(label("guidesGridAndSlices.subdivisions"), "Subdivisions");
    assert_eq!(label("guidesGridAndSlices.showSliceNumbers"), "Show Slice Numbers");
    assert_eq!(label("guidesGridAndSlices.sliceColor"), "Line Color");
    assert_eq!(label("guidesGridAndSlices.guideStyle"), "Style");
}

#[test]
fn guide_style_offers_lines_and_dashed_lines_only() {
    assert_eq!(prefs::choices("guidesGridAndSlices.guideStyle"), Some(&["lines", "dashedLines"][..]));
    assert_eq!(prefs::choices("guidesGridAndSlices.gridStyle"), Some(prefs::LineStyle::NAMES));
    assert_eq!(choice_label("dashedLines"), "Dashed Lines");
}

#[test]
fn guide_style_dots_is_refused_and_grid_style_still_takes_dots() {
    let mut app = crate::PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    assert!(app.run("prefs.set", json!({"path": "guidesGridAndSlices.guideStyle", "value": "dots"})).is_err());
    assert!(app.run("prefs.set", json!({"path": "guidesGridAndSlices.gridStyle", "value": "dots"})).is_ok());
    assert_eq!(app.session.prefs().guides_grid_and_slices.grid_style, prefs::LineStyle::Dots);
}

#[test]
fn stored_guide_style_dots_is_remapped_in_the_draft() {
    let mut draft = SettingsDraft::default();
    draft.set("guidesGridAndSlices.guideStyle", &"dots");
    super::custom_rows::remap_guide_style_dots(&mut draft);
    assert_eq!(draft.get::<String>("guidesGridAndSlices.guideStyle").as_deref(), Some("lines"));
}

#[test]
fn colour_and_guide_style_rows_are_drawn_by_the_app() {
    let rules = rules(&egui::Context::default());
    for key in [
        "guidesGridAndSlices.guideColor",
        "guidesGridAndSlices.smartGuideColor",
        "guidesGridAndSlices.gridColor",
        "guidesGridAndSlices.sliceColor",
        "guidesGridAndSlices.guideStyle",
    ] {
        let rule = rules.iter().find(|r| r.key == key).expect(key);
        assert_eq!(rule.kind, Some(RuleKind::CustomRows), "{key}");
    }
    let grid_style = rules.iter().find(|r| r.key == "guidesGridAndSlices.gridStyle").expect("grid style");
    let Some(RuleKind::Choice(options)) = &grid_style.kind else { panic!("grid style is a choice") };
    assert!(options.iter().any(|(id, label)| id == "dots" && label == "Dots"));
    assert!(options.iter().any(|(id, label)| id == "dashedLines" && label == "Dashed Lines"));
}

#[test]
fn named_guide_colours_match_the_measured_list() {
    let expected = [
        ("#4a84ff", "Light Blue"),
        ("#ff4a4a", "Light Red"),
        ("#4aff4a", "Green"),
        ("#4a4aff", "Medium Blue"),
        ("#ffff4a", "Yellow"),
        ("#ff4aff", "Magenta"),
        ("#4affff", "Cyan"),
        ("#e6e6e6", "Light Gray"),
        ("#000000", "Black"),
    ];
    assert_eq!(super::custom_rows::NAMED_GUIDE_COLORS.len(), expected.len());
    for ((id, name, rgb), (hex, label)) in super::custom_rows::NAMED_GUIDE_COLORS.iter().zip(expected) {
        assert_eq!(*name, label, "{id}");
        assert_eq!(format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]), hex, "{id}");
        assert_eq!(prefs::parse_hex(hex), Some(*rgb));
    }
    assert_eq!(super::custom_rows::named_of("#4AFFFF"), Some("cyan"));
    assert_eq!(super::custom_rows::named_of("#123456"), None);
    assert_eq!(super::custom_rows::named_of("#FF4AFF"), Some("magenta"));
}

#[test]
fn hex_colour_prefs_set_still_works() {
    let mut app = crate::PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
    app.run("prefs.set", json!({"path": "guidesGridAndSlices.guideColor", "value": "#123456"})).unwrap();
    assert_eq!(app.session.prefs().guides_grid_and_slices.guide_color, "#123456");
    app.run("prefs.set", json!({"path": "guidesGridAndSlices.guideColor", "value": "#4a84ff"})).unwrap();
    assert_eq!(app.session.prefs().guides_grid_and_slices.guide_color, "#4a84ff");
}