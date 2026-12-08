use super::*;

    use egui::accesskit::Role;
    use egui::vec2;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
    use serde_json::json;

    use crate::PhotocraftApp;
    use crate::state::Tool;

    const PILL_LABEL: &str = "✦ SpektraFilm 胶片暗房";

    fn app() -> Box<PhotocraftApp> {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        app.run("file.new", json!({"width": 64, "height": 64})).unwrap();
        app.sync_views();
        app.ui.tool = Tool::Move;
        app
    }

    #[test]
    fn non_spektra_brand_omits_darkroom_pill() {
        let app = app();
        let mut h = Harness::builder().allow_missing_glyphs().with_size(vec2(1280.0, 200.0)).with_context(app.ctx().clone()).build_ui_state(
            |ui, app: &mut Box<PhotocraftApp>| {
                if !ui.ctx().fonts(|f| f.families().contains(&egui::FontFamily::Name("medium".into()))) {
                    return;
                }
                super::options_bar_with_brand(app, ui, false);
            },
            app,
        );
        PhotocraftApp::setup_context(&h.ctx, crate::theme::AppTheme::studio());
        h.run_steps(4);
        assert!(h.query_by_label(PILL_LABEL).is_none());
    }

    #[test]
    fn spektra_pill_is_trailing_vertically_centered_and_reopens_on_second_click() {
        let app = app();
        let mut h = Harness::builder().allow_missing_glyphs().with_size(vec2(1280.0, 820.0)).with_context(app.ctx().clone()).build_ui_state(
            |ui, app: &mut Box<PhotocraftApp>| {
                if !ui.ctx().fonts(|f| f.families().contains(&egui::FontFamily::Name("medium".into()))) {
                    return;
                }
                super::options_bar_with_brand(app, ui, true);
                crate::dialogs::run(app, ui);
            },
            app,
        );
        PhotocraftApp::setup_context(&h.ctx, crate::theme::AppTheme::studio());
        h.run_steps(4);

        let pill = h.get_by_label(PILL_LABEL);
        let pill_rect = pill.rect();
        let combo = h
            .get_all_by_role(Role::ComboBox)
            .find(|n| n.accesskit_node().value().as_deref() == Some("Layer") || n.accesskit_node().label().as_deref() == Some("Layer"))
            .expect("Move tool target dropdown renders in options bar");
        let combo_rect = combo.rect();

        assert!(
            pill_rect.min.x > 900.0 && pill_rect.min.x > combo_rect.max.x,
            "Spektra darkroom pill should sit at far right of options bar: pill={pill_rect:?}, combo={combo_rect:?}"
        );
        assert!(
            (pill_rect.center().y - combo_rect.center().y).abs() <= 1.5,
            "Spektra darkroom pill should be vertically centered with options bar controls: pill_cy={}, combo_cy={}",
            pill_rect.center().y,
            combo_rect.center().y
        );

        // First open via options-bar button -> Cancel -> second open via options-bar button.
        pill.click();
        h.run_steps(5);
        assert!(
            h.state().framework.dialogs.get_by_id::<crate::spektra_ui::SpektraDialog>(craft::ui::dialog::dialog_id(crate::spektra_ui::COMMAND)).is_some(),
            "first click on Spektra darkroom pill must open SpektraDialog"
        );
        h.get_by_label(tl!("Cancel")).click();
        h.run_steps(5);
        assert!(
            h.state().framework.dialogs.get_by_id::<crate::spektra_ui::SpektraDialog>(craft::ui::dialog::dialog_id(crate::spektra_ui::COMMAND)).is_none(),
            "Cancel must close SpektraDialog"
        );

        h.get_by_label(PILL_LABEL).click();
        h.run_steps(5);
        assert!(
            h.state().framework.dialogs.get_by_id::<crate::spektra_ui::SpektraDialog>(craft::ui::dialog::dialog_id(crate::spektra_ui::COMMAND)).is_some(),
            "second click on Spektra darkroom pill must open SpektraDialog again"
        );
    }

    #[test]
    #[ignore = "Manual visual snapshot generator (writes PNG to F:\\spektra-ui-preview)"]
    fn dump_spektra_options_bar_preview() {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        let _ = app.run("file.new", json!({"width": 64, "height": 64})).unwrap();
        app.sync_views();
        app.ui.tool = Tool::Move;
        let theme = if let Some(def) = crate::theme::spektra_theme_def() {
            let appearance = craft::theme::Appearance {
                mode: craft::theme::ramp::Mode::Dark,
                contrast: craft::theme::Contrast::Standard,
                size: craft::theme::Size::Compact,
                text_size: craft::theme::TextSize::Small,
                reduced_motion: false,
            };
            let resolved = craft::theme::resolve(&def, appearance, None);
            crate::theme::AppTheme::resolved(def, true, &resolved)
        } else {
            crate::theme::AppTheme::studio()
        };
        app.session.edit_prefs(|p| p.interface.language = "zh-hans".into());
        app.ui.theme = theme.clone();
        let theme_for_ctx = theme.clone();
        let theme_after = theme.clone();
        let ctx = app.ctx().clone();
        PhotocraftApp::setup_context(&ctx, theme);
        crate::i18n::sync_context(&ctx, "zh-hans");
        let mut h = Harness::builder().allow_missing_glyphs().with_size(vec2(1440.0, 96.0)).with_context(ctx).build_ui_state(
            move |ui, app: &mut Box<PhotocraftApp>| {
                if !ui.ctx().fonts(|f| f.families().contains(&egui::FontFamily::Name("medium".into()))) {
                    return;
                }
                app.ui.theme = theme_for_ctx.clone();
                crate::i18n::sync_context(ui.ctx(), "zh-hans");
                super::options_bar_with_brand(app, ui, true);
            },
            app,
        );
        PhotocraftApp::setup_context(&h.ctx, theme_after);
        crate::i18n::sync_context(&h.ctx, "zh-hans");
        for _ in 0..4 {
            h.step();
        }
        let preview_dir = std::env::temp_dir();
        let _ = std::fs::create_dir_all(&preview_dir);
        h.snapshot_options(
            "spektra_options_bar",
            &egui_kittest::SnapshotOptions::default().output_path(&preview_dir),
        );
        let _ = h.take_snapshot_results();
    }
