//! Preferences › Tools: reference Options layout, labels, Use WinTab, and Enable Gestures (#18997).

use craft::ui::patterns::preferences::{PageSpec, PreferencesModel, RowKind, SettingsDocument};

use super::{ENABLE_GESTURES_ROW, PrefPages, rules};

/// Reference Options rows that PhotoCraft has today, left column then right, then Show Transformation Values.
#[cfg(target_os = "windows")]
const OPTIONS_KEYS: &[&str] = &[
    "tools.enableGestures",
    "tools.useShiftKeyForToolSwitch",
    "tools.overscroll",
    "tools.enableFlickPanning",
    "tools.doubleClickLayerMaskLaunchesSelectAndMask",
    "tools.varyRoundBrushHardnessOnHud",
    "tools.tabletInput",
    "tools.snapVectorToolsAndTransformsToPixelGrid",
    "tools.zoomClickedPointToCenter",
    "tools.showTransformationValues",
];

#[cfg(not(target_os = "windows"))]
const OPTIONS_KEYS: &[&str] = &[
    "tools.enableGestures",
    "tools.useShiftKeyForToolSwitch",
    "tools.overscroll",
    "tools.enableFlickPanning",
    "tools.doubleClickLayerMaskLaunchesSelectAndMask",
    "tools.varyRoundBrushHardnessOnHud",
    "tools.snapVectorToolsAndTransformsToPixelGrid",
    "tools.zoomClickedPointToCenter",
    "tools.showTransformationValues",
];

#[cfg(target_os = "windows")]
const OPTIONS_LABELS: &[&str] = &[
    "Enable Gestures",
    "Use Shift Key for Tool Switch",
    "Overscroll",
    "Enable Flick Panning",
    "Double Click Layer Mask Launches Select and Mask Workspace",
    "Vary Round Brush Hardness based on HUD vertical movement",
    "Use WinTab",
    "Snap Vector Tools and Transforms to Pixel Grid",
    "Zoom Clicked Point to Center",
    "Show Transformation Values",
];

#[cfg(not(target_os = "windows"))]
const OPTIONS_LABELS: &[&str] = &[
    "Enable Gestures",
    "Use Shift Key for Tool Switch",
    "Overscroll",
    "Enable Flick Panning",
    "Double Click Layer Mask Launches Select and Mask Workspace",
    "Vary Round Brush Hardness based on HUD vertical movement",
    "Snap Vector Tools and Transforms to Pixel Grid",
    "Zoom Clicked Point to Center",
    "Show Transformation Values",
];

/// PhotoCraft-only Tools rows, below the Options group.
const OWN_KEYS: &[&str] = &[
    "tools.showTooltips",
    "tools.showHighlightOnRollover",
    "tools.rightClickWithPaintingTools",
    "tools.useTabletPressure",
    "tools.pressureCurve",
    "tools.bundleNudges",
    "tools.nudgeBundlePauseMs",
];

fn tools_doc() -> SettingsDocument<PrefPages> {
    SettingsDocument::new(PrefPages::default()).expect("default preferences").rules(rules(&egui::Context::default()))
}

fn tools_page<'a>(doc: &'a SettingsDocument<PrefPages>) -> PageSpec<'a> {
    PreferencesModel::pages(doc).into_iter().find(|p| p.id == "tools").expect("Tools page")
}

#[test]
fn tools_options_group_has_reference_rows_in_order() {
    let doc = tools_doc();
    let page = tools_page(&doc);
    let options = page.groups.iter().find(|g| g.title == Some("Options")).expect("Options group");
    let keys: Vec<&str> = options.rows.iter().map(|r| r.key).collect();
    assert_eq!(keys, OPTIONS_KEYS, "Options keys");
    let labels: Vec<&str> = options.rows.iter().map(|r| r.label).collect();
    assert_eq!(labels, OPTIONS_LABELS, "Options labels");
}

#[test]
fn tools_own_rows_sit_in_a_group_below_options() {
    let doc = tools_doc();
    let page = tools_page(&doc);
    let options_at = page.groups.iter().position(|g| g.title == Some("Options")).expect("Options");
    let own_at = page.groups.iter().position(|g| g.rows.iter().any(|r| r.key == "tools.showTooltips")).expect("PhotoCraft group");
    assert!(own_at > options_at, "PhotoCraft group below Options");
    let own = &page.groups[own_at];
    assert_ne!(own.title, Some("Options"));
    let keys: Vec<&str> = own.rows.iter().map(|r| r.key).collect();
    assert_eq!(keys, OWN_KEYS);
}

#[test]
#[cfg(target_os = "windows")]
fn use_wintab_is_a_custom_checkbox_row() {
    let doc = tools_doc();
    let page = tools_page(&doc);
    let row = page.groups.iter().flat_map(|g| &g.rows).find(|r| r.key == "tools.tabletInput").expect("Use WinTab");
    assert_eq!(row.label, "Use WinTab");
    assert!(matches!(row.kind, RowKind::CustomRows), "{:?}", row.kind);
}

#[test]
fn enable_gestures_edits_touch_gestures_not_a_tools_copy() {
    let mut prefs = photocraft_engine::prefs::Preferences::default();
    assert!(prefs.enhanced_controls.touch_gestures);
    prefs.enhanced_controls.touch_gestures = false;
    let pages = PrefPages::of(&prefs);
    let json = serde_json::to_value(&pages).expect("PrefPages");
    assert_eq!(json["tools"]["enableGestures"], false);
    assert_eq!(json["enhancedControls"]["touchGestures"], false);

    let (values, resets) = PrefPages::edits_to_values(vec![(ENABLE_GESTURES_ROW.to_string(), Some(true))]);
    assert!(resets.is_empty());
    assert_eq!(values["enhancedControls.touchGestures"], true);
    assert!(values.get("tools.enableGestures").is_none(), "no tools copy of the setting: {values}");
}

#[test]
fn tools_page_keeps_engine_keys() {
    // Stored preference paths stay tools.* / enhancedControls.touchGestures; the window only remaps Enable Gestures.
    let tools = photocraft_engine::prefs::Tools::default();
    let json = serde_json::to_value(&tools).expect("Tools");
    assert!(json.get("enableGestures").is_none());
    assert!(json.get("tabletInput").is_some());
    assert!(json.get("useShiftKeyForToolSwitch").is_some());
}
