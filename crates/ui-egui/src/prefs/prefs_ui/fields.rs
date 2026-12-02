//! The Preferences window's settings struct and rules: which engine preferences the window edits, and what each
//! row looks like beyond its type.

use std::collections::BTreeMap;

use craft::ui::patterns::preferences::SettingRule;
use photocraft_engine::prefs::{self, SECTIONS};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The engine's editable preference pages, by their serde names: the settings struct the window's document is
/// built over. The engine's other preference fields (shortcuts, layouts, remembered dialogs) are not Preferences
/// pages and stay out of the document.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct PrefPages {
    general: GeneralPage,
    interface: prefs::Interface,
    workspace: prefs::Workspace,
    tools: ToolsPage,
    history_log: prefs::HistoryLog,
    file_handling: prefs::FileHandling,
    export: prefs::Export,
    performance: prefs::Performance,
    scratch_disks: prefs::ScratchDisks,
    cursors: prefs::Cursors,
    transparency_and_gamut: prefs::TransparencyAndGamut,
    units_and_rulers: prefs::UnitsAndRulers,
    guides_grid_and_slices: prefs::GuidesGridAndSlices,
    plug_ins: prefs::PlugIns,
    #[serde(rename = "type")]
    type_: prefs::TypePrefs,
    enhanced_controls: prefs::EnhancedControls,
    raw_defaults: prefs::RawDefaults,
    integrations: prefs::Integrations,
}

/// The General page adds a button after its engine-backed settings. Its placeholder never becomes a preference.
#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
#[serde(default, rename_all = "camelCase")]
struct GeneralPage {
    #[serde(flatten)]
    settings: prefs::General,
    reset_warning_dialogs: bool,
}

/// Preferences › Tools in the reference order: Options (left column, then right), Show Transformation Values, then
/// PhotoCraft's own rows. `enable_gestures` edits `enhancedControls.touchGestures` through [`ENABLE_GESTURES_ROW`].
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default, rename_all = "camelCase")]
struct ToolsPage {
    enable_gestures: bool,
    use_shift_key_for_tool_switch: bool,
    overscroll: bool,
    enable_flick_panning: bool,
    double_click_layer_mask_launches_select_and_mask: bool,
    vary_round_brush_hardness_on_hud: bool,
    tablet_input: prefs::TabletInput,
    snap_vector_tools_and_transforms_to_pixel_grid: bool,
    zoom_clicked_point_to_center: bool,
    show_transformation_values: bool,
    show_tooltips: bool,
    show_highlight_on_rollover: bool,
    right_click_with_painting_tools: prefs::RightClickPaint,
    use_tablet_pressure: bool,
    pressure_curve: Vec<[f32; 2]>,
    bundle_nudges: bool,
    nudge_bundle_pause_ms: u32,
}

impl Default for ToolsPage {
    fn default() -> Self {
        let tools = prefs::Tools::default();
        Self {
            enable_gestures: prefs::EnhancedControls::default().touch_gestures,
            use_shift_key_for_tool_switch: tools.use_shift_key_for_tool_switch,
            overscroll: tools.overscroll,
            enable_flick_panning: tools.enable_flick_panning,
            double_click_layer_mask_launches_select_and_mask: tools.double_click_layer_mask_launches_select_and_mask,
            vary_round_brush_hardness_on_hud: tools.vary_round_brush_hardness_on_hud,
            tablet_input: tools.tablet_input,
            snap_vector_tools_and_transforms_to_pixel_grid: tools.snap_vector_tools_and_transforms_to_pixel_grid,
            zoom_clicked_point_to_center: tools.zoom_clicked_point_to_center,
            show_transformation_values: tools.show_transformation_values,
            show_tooltips: tools.show_tooltips,
            show_highlight_on_rollover: tools.show_highlight_on_rollover,
            right_click_with_painting_tools: tools.right_click_with_painting_tools,
            use_tablet_pressure: tools.use_tablet_pressure,
            pressure_curve: tools.pressure_curve,
            bundle_nudges: tools.bundle_nudges,
            nudge_bundle_pause_ms: tools.nudge_bundle_pause_ms,
        }
    }
}

impl ToolsPage {
    fn from_prefs(tools: &prefs::Tools, touch_gestures: bool) -> Self {
        Self {
            enable_gestures: touch_gestures,
            use_shift_key_for_tool_switch: tools.use_shift_key_for_tool_switch,
            overscroll: tools.overscroll,
            enable_flick_panning: tools.enable_flick_panning,
            double_click_layer_mask_launches_select_and_mask: tools.double_click_layer_mask_launches_select_and_mask,
            vary_round_brush_hardness_on_hud: tools.vary_round_brush_hardness_on_hud,
            tablet_input: tools.tablet_input,
            snap_vector_tools_and_transforms_to_pixel_grid: tools.snap_vector_tools_and_transforms_to_pixel_grid,
            zoom_clicked_point_to_center: tools.zoom_clicked_point_to_center,
            show_transformation_values: tools.show_transformation_values,
            show_tooltips: tools.show_tooltips,
            show_highlight_on_rollover: tools.show_highlight_on_rollover,
            right_click_with_painting_tools: tools.right_click_with_painting_tools,
            use_tablet_pressure: tools.use_tablet_pressure,
            pressure_curve: tools.pressure_curve.clone(),
            bundle_nudges: tools.bundle_nudges,
            nudge_bundle_pause_ms: tools.nudge_bundle_pause_ms,
        }
    }
}

pub(super) const RESET_WARNING_DIALOGS_ROW: &str = "general.resetWarningDialogs";
/// Tools › Enable Gestures: the window key that writes [`TOUCH_GESTURES_KEY`].
pub(super) const ENABLE_GESTURES_ROW: &str = "tools.enableGestures";
const TOUCH_GESTURES_KEY: &str = "enhancedControls.touchGestures";

impl PrefPages {
    /// The pages of `prefs`.
    pub(super) fn of(prefs: &prefs::Preferences) -> Self {
        PrefPages {
            general: GeneralPage { settings: prefs.general.clone(), ..Default::default() },
            interface: prefs.interface.clone(),
            workspace: prefs.workspace.clone(),
            tools: ToolsPage::from_prefs(&prefs.tools, prefs.enhanced_controls.touch_gestures),
            history_log: prefs.history_log.clone(),
            file_handling: prefs.file_handling.clone(),
            export: prefs.export.clone(),
            performance: prefs.performance.clone(),
            scratch_disks: prefs.scratch_disks.clone(),
            cursors: prefs.cursors.clone(),
            transparency_and_gamut: prefs.transparency_and_gamut.clone(),
            units_and_rulers: prefs.units_and_rulers.clone(),
            guides_grid_and_slices: prefs.guides_grid_and_slices.clone(),
            plug_ins: prefs.plug_ins.clone(),
            type_: prefs.type_.clone(),
            enhanced_controls: prefs.enhanced_controls.clone(),
            raw_defaults: prefs.raw_defaults.clone(),
            integrations: prefs.integrations.clone(),
        }
    }

    /// The window's applied edits as engine calls: the `values` map of `prefs.set` (dotted key to value), and the
    /// paths of keys with no value, which `prefs.reset` takes one by one.
    pub(super) fn edits_to_values<V: Serialize>(edits: Vec<(String, Option<V>)>) -> (Value, Vec<String>) {
        let mut values = Map::new();
        let mut resets = Vec::new();
        for (key, value) in edits {
            if key == RESET_WARNING_DIALOGS_ROW {
                continue;
            }
            // Enable Gestures on Tools is the same setting as Enhanced Controls › Touch Gestures.
            let key = if key == ENABLE_GESTURES_ROW { TOUCH_GESTURES_KEY.to_string() } else { key };
            match value {
                Some(value) => {
                    if let Ok(json) = serde_json::to_value(&value) {
                        values.insert(key, json);
                    }
                }
                None => resets.push(key),
            }
        }
        (Value::Object(values), resets)
    }
}

/// A missing optional script font must not prevent opening Preferences. Keep that locale selectable
/// by its code; native names are used when egui's active font stack can draw them.
fn language_label(ctx: &egui::Context, native: &str, code: &str) -> String {
    // Automation can open Preferences before egui's first pass, when fonts_mut() panics.
    let can_draw = native.is_ascii() || (ctx.cumulative_pass_nr() > 0 && ctx.fonts_mut(|f| f.has_glyphs(&egui::FontId::proportional(12.0), native)));
    if can_draw { native.to_string() } else { code.to_string() }
}

/// The order RAW Defaults lists its color spaces in; a space not named here comes last.
const RAW_SPACE_ORDER: [&str; 4] = ["adobeRgb", "displayP3", "proPhoto", "srgb"];

/// The rules of every setting from the engine's schema: choices, ranges, colours, hidden settings, the ones read
/// at launch, and the labels and groups the window shows.
pub(super) fn rules(ctx: &egui::Context) -> Vec<SettingRule> {
    let defaults = prefs::Preferences::default().to_json();
    let mut rules: BTreeMap<String, SettingRule> = BTreeMap::new();
    for (section, _) in SECTIONS {
        let Some(table) = defaults.get(section).and_then(Value::as_object) else { continue };
        for (key, default) in table {
            let path = format!("{section}.{key}");
            if let Some(label) = label_override(key) {
                tweak(&mut rules, &path, |r| r.label(label));
            }
            if section == "interface" {
                tweak(&mut rules, &path, |r| r.group(interface_group(key)));
            }
            if section == "tools" {
                if let Some(group) = tools_group(key) {
                    tweak(&mut rules, &path, |r| r.group(group));
                }
            }
            if path == "interface.language" {
                let mut pairs: Vec<(String, String)> = vec![("auto".into(), "Auto".into())];
                pairs.extend(crate::i18n::Lang::for_picker().into_iter().map(|l| (l.code().to_string(), language_label(ctx, l.name(), l.code()))));
                let refs: Vec<(&str, &str)> = pairs.iter().map(|(id, label)| (id.as_str(), label.as_str())).collect();
                tweak(&mut rules, &path, |r| r.choices(&refs));
            } else if let Some(options) = prefs::choices(&path) {
                let mut labelled: Vec<(&str, String)> = options.iter().map(|id| (*id, choice_label(id))).collect();
                if path == "rawDefaults.colorSpace" {
                    labelled.sort_by_key(|(id, _)| RAW_SPACE_ORDER.iter().position(|o| o == id).unwrap_or(usize::MAX));
                }
                let refs: Vec<(&str, &str)> = labelled.iter().map(|(id, label)| (*id, label.as_str())).collect();
                tweak(&mut rules, &path, |r| r.choices(&refs));
            } else if let Some((lo, hi)) = prefs::range(&path) {
                if default.is_i64() || default.is_u64() {
                    tweak(&mut rules, &path, |r| r.int(lo as i64..=hi as i64));
                } else if default.is_f64() {
                    tweak(&mut rules, &path, |r| r.float(lo..=hi, 3));
                }
            } else if default.is_string() && prefs::is_color(&path) {
                tweak(&mut rules, &path, |r| r.color());
            }
            if prefs::HIDDEN_UNTIL_IMPLEMENTED.contains(&path.as_str()) {
                tweak(&mut rules, &path, |r| r.hidden());
            }
            if prefs::LINUX_ONLY.contains(&path.as_str()) {
                tweak(&mut rules, &path, |r| r.linux_only());
            }
            if read_at_launch(&path) {
                tweak(&mut rules, &path, |r| r.restart());
            }
        }
    }

    // Drawn elsewhere or not at all: the theme and size keys follow the Appearance row, View › Rulers sets showRulers, and the
    // GPU row draws the adapter, backend and GPU switch together.
    for path in [
        "interface.theme",
        "interface.lightTheme",
        "interface.darkTheme",
        "interface.favoriteThemes",
        "interface.density",
        "unitsAndRulers.showRulers",
        "performance.useGpu",
        "performance.gpuBackend",
        "rawDefaults.ignoreXmpSidecars",
    ] {
        tweak(&mut rules, path, |r| r.hidden());
    }
    // The web build has no Agents page (`custom_rows::AGENTS_PAGE`): it shows the settings PhotoCraft had before the
    // ArtCraft Launcher's switch.
    if cfg!(target_arch = "wasm32") {
        for key in ["connectAgents", "readRoot", "writeRoot", "whenAppClosed"] {
            tweak(&mut rules, &format!("integrations.{key}"), |r| r.hidden());
        }
    }
    // The browser presents frames itself: Low-Latency Drawing does nothing there.
    if cfg!(target_arch = "wasm32") {
        tweak(&mut rules, "performance.lowLatencyDrawing", |r| r.hidden());
    }
    // Use WinTab is a Windows-only checkbox over tools.tabletInput; the row labels itself.
    if cfg!(target_os = "windows") {
        tweak(&mut rules, "tools.tabletInput", |r| r.custom_rows());
    } else {
        tweak(&mut rules, "tools.tabletInput", |r| r.hidden());
    }
    // Enable Gestures on Tools edits enhancedControls.touchGestures; hide the Enhanced Controls copy.
    tweak(&mut rules, ENABLE_GESTURES_ROW, |r| r.label("Enable Gestures").group("Options"));
    tweak(&mut rules, TOUCH_GESTURES_KEY, |r| r.hidden());

    // Rows the app draws itself (`PrefsCustom`).
    for path in ["performance.gpuAdapter", "tools.pressureCurve", "scratchDisks.disks", "fileHandling.recentFiles", "type.favoriteFonts"] {
        tweak(&mut rules, path, |r| r.custom());
    }
    // RAW Defaults › Resolution drops a typed comma and alerts when it clamps (#18027), which the window's own
    // whole-number row does not.
    tweak(&mut rules, "rawDefaults.resolution", |r| r.custom());
    // The sharpening checkbox uses the saved medium's None value as off. Its two selects stay visible when off.
    tweak(&mut rules, "rawDefaults.sharpenFor", |r| r.custom_rows());
    tweak(&mut rules, "rawDefaults.sharpenAmount", |r| r.label("Amount").custom_rows());
    // Rows that draw their own label or heading, so the window adds none: the Appearance page (Appearance Mode, the
    // themes), Rendering Mode's select, the Memory Usage block and its labelled percent checkbox.
    for path in ["interface.appearanceMode", "performance.renderingMode", "performance.memoryUsageMb", "performance.memoryUsagePercent"] {
        tweak(&mut rules, path, |r| r.custom_rows());
    }
    tweak(&mut rules, "rawDefaults.writeXmpSidecars", |r| r.custom_rows());
    // The favourite fonts are the user's library, not a Type setting.
    tweak(&mut rules, "type.favoriteFonts", |r| r.keep_on_reset());

    // JPEG and WebP have independent settings; unrelated format controls stay out of view.
    tweak(&mut rules, "export.jpegQuality", |r| r.shown_when("export.quickExportFormat", "jpg"));
    tweak(&mut rules, "export.webpLossless", |r| r.shown_when("export.quickExportFormat", "webp"));
    tweak(&mut rules, "export.webpQuality", |r| r.shown_when("export.quickExportFormat", "webp").shown_when("export.webpLossless", "false"));
    tweak(&mut rules, "export.convertToSrgb", |r| r.shown_unless("export.quickExportFormat", "exr"));
    tweak(&mut rules, "export.metadata", |r| r.shown_unless("export.quickExportFormat", "exr"));
    // The pause that bundles arrow-key nudges means nothing with Bundle Arrow-Key Nudges off.
    tweak(&mut rules, "tools.nudgeBundlePauseMs", |r| r.shown_when("tools.bundleNudges", "true"));

    tweak(&mut rules, RESET_WARNING_DIALOGS_ROW, |r| r.label("Reset All Warning Dialogs").custom_rows());
    rules.into_values().collect()
}

/// The Interface group of `key`: Appearance (the mode, its themes and the canvas), Presentation (language, font size,
/// scale) and Options for the rest, as in Photoshop. Groups show in the order of their first row, so
/// `prefs::Interface` lists its fields in this order.
fn interface_group(key: &str) -> &'static str {
    match key {
        "appearanceMode" | "darkTheme" | "lightTheme" | "favoriteThemes" | "density" | "canvasColor" | "canvasCustomColor" | "canvasBorder" => "Appearance",
        "language" | "uiFontSize" | "uiScale" => "Presentation",
        _ => "Options",
    }
}

/// The Tools group of `key`: Options for the reference rows (left column, then right, then Show Transformation
/// Values), and a second group for PhotoCraft's own rows below. Groups follow the first row's order, so
/// [`ToolsPage`] lists Options keys first. Untitled rows would sort above Options, so PhotoCraft's own rows use an
/// empty titled group (a framed box with no title) below Options.
fn tools_group(key: &str) -> Option<&'static str> {
    match key {
        "enableGestures"
        | "useShiftKeyForToolSwitch"
        | "overscroll"
        | "enableFlickPanning"
        | "doubleClickLayerMaskLaunchesSelectAndMask"
        | "varyRoundBrushHardnessOnHud"
        | "tabletInput"
        | "snapVectorToolsAndTransformsToPixelGrid"
        | "zoomClickedPointToCenter"
        | "showTransformationValues" => Some("Options"),
        "showTooltips"
        | "showHighlightOnRollover"
        | "rightClickWithPaintingTools"
        | "useTabletPressure"
        | "pressureCurve"
        | "bundleNudges"
        | "nudgeBundlePauseMs" => Some(""),
        _ => None,
    }
}

/// Changes the rule of `key`, starting one when it has none.
fn tweak(rules: &mut BTreeMap<String, SettingRule>, key: &str, change: impl FnOnce(SettingRule) -> SettingRule) {
    let rule = rules.remove(key).unwrap_or_else(|| SettingRule::new(key));
    rules.insert(key.to_string(), change(rule));
}

/// The English label of the keys that have their own wording; the rest the window spells out from the key.
fn label_override(key: &str) -> Option<&'static str> {
    Some(match key {
        "appearanceMode" => "Appearance Mode",
        "exrAcesCg" => "Open color-less EXR as ACEScg",
        "darkTheme" => "Dark Theme",
        "lightTheme" => "Light Theme",
        "automaticallyCheckUpdates" => "Automatically Check for Updates",
        // Units & Rulers › Column Size (in points), as translated for New Guide Layout.
        "columnWidth" => "Column width",
        // These controls appear only for WebP, so they reuse the translated labels.
        "webpLossless" => "Lossless",
        "webpQuality" => "Quality",
        "notificationAutoHide" => "Auto Hide Notifications",
        "notificationDurationSeconds" => "Notification Duration (seconds)",
        "bundleNudges" => "Bundle Arrow-Key Nudges",
        "nudgeBundlePauseMs" => "Nudge Bundle Pause (ms)",
        "doNotAppendCopy" => "Do not append \"copy\" to filename when saving a copy",
        "pcraftFullComposite" => "Save Full-Size Composite in .pcraft Files",
        "generatorEnabled" => "Enable Generator",
        "lowLatencyDrawing" => "Low-Latency Drawing (vsync off, applies at next launch)",
        "sizeLimitMb" => "Scratch Size Limit (MB, 0 = No Limit)",
        "gpuMemoryMb" => "GPU Memory (MB, 0 = Automatic)",
        "openInCameraRaw" => "Open in RAW Develop",
        "openAsSmartObject" => "Open as Smart Object",
        "writeXmpSidecars" => "Sidecars",
        // Preferences › Tools (#18997): reference Title Case labels.
        "enableGestures" => "Enable Gestures",
        "useShiftKeyForToolSwitch" => "Use Shift Key for Tool Switch",
        "overscroll" => "Overscroll",
        "enableFlickPanning" => "Enable Flick Panning",
        "doubleClickLayerMaskLaunchesSelectAndMask" => "Double Click Layer Mask Launches Select and Mask Workspace",
        "varyRoundBrushHardnessOnHud" => "Vary Round Brush Hardness based on HUD vertical movement",
        "tabletInput" => "Use WinTab",
        "snapVectorToolsAndTransformsToPixelGrid" => "Snap Vector Tools and Transforms to Pixel Grid",
        "zoomClickedPointToCenter" => "Zoom Clicked Point to Center",
        "showTransformationValues" => "Show Transformation Values",
        "showTooltips" => "Show Tooltips",
        "showHighlightOnRollover" => "Show Highlight on Rollover",
        "rightClickWithPaintingTools" => "Right Click with Painting Tools",
        "useTabletPressure" => "Use Tablet Pressure",
        "pressureCurve" => "Pressure Curve",
        _ => return None,
    })
}

/// The English label of a stored choice value (`windowsInk` -> "Windows Ink (default)").
pub(super) fn choice_label(v: &str) -> String {
    match v {
        "windowsInk" => "Windows Ink (default)".into(),
        "winTab" => "WinTab".into(),
        "exr" => "EXR".into(),
        "cm" => "Centimeters".into(),
        "mm" => "Millimeters".into(),
        "75" | "80" | "85" | "90" | "95" | "100" | "105" | "110" | "115" | "120" | "125" | "150" | "175" | "200" | "250" | "300" => format!("{v}%"),
        "8" => "8 Bits/Channel".into(),
        "16" => "16 Bits/Channel".into(),
        "postScript" => "PostScript (72 points/inch)".into(),
        "traditional" => "Traditional (72.27 points/inch)".into(),
        "vulkan" => "Vulkan".into(),
        "dx12" => "DirectX 12".into(),
        "metal" => "Metal".into(),
        "gl" => "OpenGL".into(),
        "ahd" => "AHD (adaptive homogeneity)".into(),
        "mhc" => "Malvar–He–Cutler".into(),
        "cpu" => "CPU (no GPU acceleration)".into(),
        // The print dialog's name for this space, so one catalog key covers both.
        "adobeRgb" => "Adobe RGB (1998) compatible".into(),
        "displayP3" => "Display P3".into(),
        "proPhoto" => "ProPhoto RGB".into(),
        "srgb" => "sRGB IEC61966-2.1".into(),
        "glossy" => "Glossy Paper".into(),
        "matte" => "Matte Paper".into(),
        v => spelled(v),
    }
}

/// A camelCase id as words (`convertToSrgb` -> "Convert to srgb"), with the acronyms capitalised.
fn spelled(id: &str) -> String {
    let mut s = String::new();
    for (i, ch) in id.chars().enumerate() {
        if i == 0 {
            s.extend(ch.to_uppercase());
        } else if ch.is_uppercase() {
            s.push(' ');
            s.extend(ch.to_lowercase());
        } else {
            s.push(ch);
        }
    }
    s.replace("Psd", "PSD")
        .replace("Gpu", "GPU")
        .replace("Ui ", "UI ")
        .replace("Mb", "(MB)")
        .replace("Exif", "EXIF")
        .replace("Hud", "HUD")
        .replace("Lut ", "LUT ")
}

/// Settings read only when the app starts, which say "Applies at next launch." under their row.
pub(super) fn read_at_launch(path: &str) -> bool {
    match path {
        // Only Windows and Linux draw their own title bar.
        "interface.systemTitleBar" => cfg!(all(not(target_arch = "wasm32"), not(target_os = "macos"))),
        // The WinTab context is opened once, when the window starts.
        "tools.tabletInput" => cfg!(target_os = "windows"),
        _ => false,
    }
}

#[cfg(test)]
mod language_label_tests {
    use super::{language_label, rules};

    #[test]
    fn preferences_language_choices_are_safe_before_the_first_pass() {
        let ctx = egui::Context::default();
        assert_eq!(ctx.cumulative_pass_nr(), 0);
        assert_eq!(language_label(&ctx, "தமிழ்", "ta"), "ta");
        assert_eq!(language_label(&ctx, "English", "en"), "English");
        assert!(!rules(&ctx).is_empty());
    }
}

#[cfg(test)]
#[path = "../raw_defaults_labels_tests.rs"]
mod raw_defaults_labels_tests;

#[cfg(test)]
#[path = "tools_page_layout_tests.rs"]
mod tools_page_layout_tests;
