    use super::*;
    use crate::app::framework::BuildApp;
    use egui_kittest::kittest::Queryable;
    use serde_json::{Value, json};

    fn deny_file(id: &str, _: &Value) -> photocraft_engine::Result<()> {
        if id.starts_with("file.") && !matches!(id, "file.new" | "file.close" | "file.closeAll" | "file.closeOthers") {
            Err(photocraft_engine::EngineError::Other(format!("automation command `{id}` is disabled")))
        } else {
            Ok(())
        }
    }

    fn dispatch_spektra_actions(app: &mut PhotocraftApp, actions: Vec<StartAction>) {
        for action in actions {
            if let StartAction::RevealRecent(path) = &action {
                reveal(app, path);
                continue;
            }
            if crate::home_recent_ui::act(app, &action) {
                continue;
            }
            if action == StartAction::New {
                crate::new_doc_ui::open(app);
            }
        }
    }

    fn spektra_preview_app_theme() -> crate::theme::AppTheme {
        if let Some(def) = crate::theme::spektra_theme_def() {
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
        }
    }

    #[test]
    fn spektra_home_screen_renders_two_columns_switches_view_and_enforces_recent_gate() {
        let services = crate::Services {
            automation_authorize: Some(deny_file),
            automation_command: Some(Box::new(|id, p| deny_file(id, p).map_err(|e| e.to_string()))),
            ..Default::default()
        };
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), services);
        app.background_jobs = false;
        app.push_recent(r"G:\Photos\kodak_portra_400.jpg");
        app.push_recent(r"G:\Photos\P1340690.RW2");
        app.push_recent(r"G:\Photos\DSC_9042.NEF");

        let simulate_automation = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let sim_flag = std::sync::Arc::clone(&simulate_automation);
        PhotocraftApp::setup_context(&app.ctx().clone(), spektra_preview_app_theme());
        let mut h = egui_kittest::Harness::builder()
            .allow_missing_glyphs()
            .with_size(vec2(1440.0, 900.0))
            .build_app(
                move |ui, app| {
                    if sim_flag.load(std::sync::atomic::Ordering::Relaxed) {
                        app.automation_input = true;
                    }
                    let ctx = ui.ctx().clone();
                    let recent = crate::home_recent_ui::recent_files(app, HOME_RECENT);
                    let thumbs = crate::home_recent_ui::thumbnails(&ctx);
                    let mut view = app.ui.chrome.home_recent_view;
                    let mut sort = app.ui.chrome.home_recent_sort;
                    let actions = render_spektra_start_screen(app, ui, &recent, &thumbs, &mut view, &mut sort);
                    app.ui.chrome.home_recent_view = view;
                    app.ui.chrome.home_recent_sort = sort;
                    dispatch_spektra_actions(app, actions);
                },
                app,
            );
        h.run_steps(4);
        assert_eq!(h.state().ui.chrome.home_recent_view, RecentView::Grid);
        assert_eq!(h.state().ui.chrome.home_recent_sort, RecentSort::Opened);

        // Toggle List view, then Grid view, then Name sort.
        h.get_by_label(tl!("List view")).click();
        h.run_steps(2);
        assert_eq!(h.state().ui.chrome.home_recent_view, RecentView::List);

        h.get_by_label("按名称").click();
        h.run_steps(2);
        assert_eq!(h.state().ui.chrome.home_recent_sort, RecentSort::Name);

        h.get_by_label(tl!("Grid view")).click();
        h.run_steps(2);
        assert_eq!(h.state().ui.chrome.home_recent_view, RecentView::Grid);

        // Synthetic input on a recent file card is gated as `file.openRecent.*`.
        h.get_by_label("DSC_9042.NEF").click();
        simulate_automation.store(true, std::sync::atomic::Ordering::Relaxed);
        h.step();
        simulate_automation.store(false, std::sync::atomic::Ordering::Relaxed);
        h.run_steps(2);
        assert!(h.state().session.documents().is_empty());
        assert!(h.state().ui.status.contains("file.openRecent."), "unexpected status: {}", h.state().ui.status);
    }

    #[test]
    #[ignore = "Manual visual snapshot generator (writes PNGs to F:\\spektra-ui-preview)"]
    fn dump_spektra_ui_previews() {
        let preview_dir = std::path::PathBuf::from(r"F:\spektra-ui-preview");
        let fixtures_dir = preview_dir.join("fixtures");
        std::fs::create_dir_all(&fixtures_dir).unwrap();
        let mut snap_results = egui_kittest::SnapshotResults::new();

        // 1. Sample colorful PNG thumbnail fixture
        let png_path = fixtures_dir.join("kodak_portra_400.png");
        {
            let mut rgba = Vec::with_capacity(320 * 213 * 4);
            for y in 0..213u32 {
                for x in 0..320u32 {
                    let r = ((x * 220 / 320) + 30).min(255) as u8;
                    let g = ((y * 165 / 213) + 55).min(255) as u8;
                    let b = (190u32.saturating_sub(x * 110 / 320)) as u8;
                    rgba.extend_from_slice(&[r, g, b, 255]);
                }
            }
            let img = photocraft_codecs::Image::from_raw(320, 213, photocraft_codecs::ChannelLayout::Rgba, photocraft_codecs::SampleType::U8, rgba).unwrap();
            let png = photocraft_codecs::encode(&img, photocraft_codecs::Format::Png, &photocraft_codecs::EncodeOptions::default()).unwrap();
            std::fs::write(&png_path, png).unwrap();
        }

        // 2. Sample synthetic Canon CR3 with embedded JPEG preview fixture
        let cr3_path = fixtures_dir.join("EOS_R5_Sample.CR3");
        {
            let mut rgb = Vec::with_capacity(320 * 213 * 3);
            for y in 0..213u32 {
                for x in 0..320u32 {
                    let r = (225u32.saturating_sub(y * 120 / 213)) as u8;
                    let g = ((x * 130 / 320) + 70).min(255) as u8;
                    let b = ((y * 180 / 213) + 45).min(255) as u8;
                    rgb.extend_from_slice(&[r, g, b]);
                }
            }
            let img = photocraft_codecs::Image::from_raw(320, 213, photocraft_codecs::ChannelLayout::Rgb, photocraft_codecs::SampleType::U8, rgb).unwrap();
            let jpeg = photocraft_codecs::encode(&img, photocraft_codecs::Format::Jpeg, &photocraft_codecs::EncodeOptions::default()).unwrap();
            std::fs::write(&cr3_path, photocraft_raw::testgen::cr3_preview(&jpeg, 1)).unwrap();
        }

        // Render Spektra Home Screen preview
        {
            let theme = spektra_preview_app_theme();
            let theme_for_home = theme.clone();
            let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
            app.session.edit_prefs(|p| p.interface.language = "zh-hans".into());
            app.ui.theme = theme.clone();
            app.push_recent(r"G:\Photos\DSC_9042.NEF");
            app.push_recent(r"G:\Photos\P1340690.RW2");
            app.push_recent(&cr3_path.to_string_lossy());
            app.push_recent(&png_path.to_string_lossy());

            let ctx = app.ctx().clone();
            PhotocraftApp::setup_context(&ctx, theme);
            crate::i18n::sync_context(&ctx, "zh-hans");

            let mut h = egui_kittest::Harness::builder()
                .allow_missing_glyphs()
                .with_size(vec2(1440.0, 900.0))
                .build_app(
                    move |ui, app| {
                        let ctx = ui.ctx().clone();
                        app.ui.theme = theme_for_home.clone();
                        crate::i18n::sync_context(&ctx, "zh-hans");
                        let recent = crate::home_recent_ui::recent_files(app, HOME_RECENT);
                        let thumbs = crate::home_recent_ui::thumbnails(&ctx);
                        let mut view = app.ui.chrome.home_recent_view;
                        let mut sort = app.ui.chrome.home_recent_sort;
                        let actions = render_spektra_start_screen(app, ui, &recent, &thumbs, &mut view, &mut sort);
                        app.ui.chrome.home_recent_view = view;
                        app.ui.chrome.home_recent_sort = sort;
                        dispatch_spektra_actions(app, actions);
                    },
                    app,
                );
            for _ in 0..8 {
                h.step();
                std::thread::sleep(std::time::Duration::from_millis(60));
            }
            h.snapshot_options(
                "spektra_home",
                &egui_kittest::SnapshotOptions::default().output_path(&preview_dir),
            );
            snap_results.extend(h.take_snapshot_results());
        }

        // Render SpektraDialog preview
        {
            let theme = spektra_preview_app_theme();
            let theme_for_dialog = theme.clone();
            let services = crate::Services {
                import: Some(Box::new(|name, bytes, opts| {
                    photocraft_io::import_with_options(name, bytes, opts)
                        .map(|r| (r.document, r.warnings))
                        .map_err(|e| e.to_string())
                })),
                ..Default::default()
            };
            let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), services);
            app.session.edit_prefs(|p| p.interface.language = "zh-hans".into());
            app.ui.theme = theme.clone();
            if app.open_path(&png_path.to_string_lossy()).is_err() {
                app.run("file.new", json!({"width": 160, "height": 100})).unwrap();
            }
            let _ = crate::dialogs::open_command_dialog(&mut app, crate::spektra_ui::COMMAND, "Film Simulation…").unwrap();

            let ctx = app.ctx().clone();
            PhotocraftApp::setup_context(&ctx, theme);
            crate::i18n::sync_context(&ctx, "zh-hans");

            let mut h = egui_kittest::Harness::builder()
                .allow_missing_glyphs()
                .with_size(vec2(1280.0, 800.0))
                .build_app(
                    move |ui, app| {
                        let ctx = ui.ctx().clone();
                        app.ui.theme = theme_for_dialog.clone();
                        crate::i18n::sync_context(&ctx, "zh-hans");
                        crate::spektra_ui::feed(app, &ctx);
                        crate::dialogs::run(app, ui);
                    },
                    app,
                );
            for _ in 0..12 {
                h.step();
                std::thread::sleep(std::time::Duration::from_millis(80));
            }
            h.snapshot_options(
                "spektra_dialog",
                &egui_kittest::SnapshotOptions::default().output_path(&preview_dir),
            );
            snap_results.extend(h.take_snapshot_results());
        }

        let _ = std::fs::remove_dir_all(&fixtures_dir);
    }
