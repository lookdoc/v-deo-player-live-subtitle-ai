#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use cinesub_player::ai::preview_demo_cues;
use cinesub_player::config::AppConfig;
use cinesub_player::hardware::HardwareProfile;
use cinesub_player::player::{format_time, VideoEngine};
use cinesub_player::playlist::{PlaylistManager, RepeatMode};
use cinesub_player::skins::SkinTheme;
use cinesub_player::srt::{find_active_cue, load_srt_file, save_srt_file, sidecar_srt_path, SubtitleCue};
use rfd::FileDialog;
use slint::{Color, Image, ModelRc, SharedString, Timer, TimerMode, VecModel};

slint::include_modules!();

struct AppState {
    config: AppConfig,
    engine: VideoEngine,
    playlist: PlaylistManager,
    skins: Vec<SkinTheme>,
    hw: HardwareProfile,
    cues: Vec<SubtitleCue>,
    playlist_filter: String,
    toast_ticks: u32,
}

impl AppState {
    fn new() -> Self {
        let config = AppConfig::load();
        let hw = HardwareProfile::detect();
        let engine = VideoEngine::new(&config.video.hwdec);
        let extra_skins_dir = AppConfig::config_dir().ok().map(|d| d.join("skins"));
        let skins = SkinTheme::load_all(extra_skins_dir.as_deref());
        Self {
            config,
            engine,
            playlist: PlaylistManager::default(),
            skins,
            hw,
            cues: preview_demo_cues(),
            playlist_filter: String::new(),
            toast_ticks: 0,
        }
    }

    fn active_skin(&self) -> SkinTheme {
        self.skins
            .iter()
            .find(|s| s.id == self.config.active_skin)
            .cloned()
            .unwrap_or_else(|| SkinTheme::built_in()[0].clone())
    }

    fn repeat_label(&self) -> &'static str {
        match self.playlist.repeat {
            RepeatMode::Off => "Off",
            RepeatMode::All => "Tudo",
            RepeatMode::One => "Um",
        }
    }
}

fn color_from_hex(hex: &str) -> Color {
    let (r, g, b, a) = SkinTheme::parse_rgba(hex);
    Color::from_argb_u8(a, r, g, b)
}

fn apply_skin_to_window(win: &MainWindow, skin: &SkinTheme) {
    let theme = win.global::<Theme>();
    theme.set_skin_id(skin.id.clone().into());
    theme.set_bg(color_from_hex(&skin.bg));
    theme.set_surface(color_from_hex(&skin.surface));
    theme.set_elevated(color_from_hex(&skin.elevated));
    theme.set_accent(color_from_hex(&skin.accent));
    theme.set_accent_strong(color_from_hex(&skin.accent_strong));
    theme.set_text(color_from_hex(&skin.text));
    theme.set_muted(color_from_hex(&skin.muted));
    theme.set_border(color_from_hex(&skin.border));
    theme.set_subtitle_fg(color_from_hex(&skin.subtitle_fg));
    theme.set_subtitle_bg(color_from_hex(&skin.subtitle_bg));
}

fn apply_skin_to_playlist_window(win: &PlaylistWindow, skin: &SkinTheme) {
    let theme = win.global::<Theme>();
    theme.set_skin_id(skin.id.clone().into());
    theme.set_bg(color_from_hex(&skin.bg));
    theme.set_surface(color_from_hex(&skin.surface));
    theme.set_elevated(color_from_hex(&skin.elevated));
    theme.set_accent(color_from_hex(&skin.accent));
    theme.set_accent_strong(color_from_hex(&skin.accent_strong));
    theme.set_text(color_from_hex(&skin.text));
    theme.set_muted(color_from_hex(&skin.muted));
    theme.set_border(color_from_hex(&skin.border));
}

fn show_toast(win: &MainWindow, state: &mut AppState, msg: &str) {
    win.set_toast_message(msg.into());
    state.toast_ticks = 22; // ~2.2 seconds at 100ms tick
}

fn refresh_playlist_models(main: &MainWindow, float_win: &PlaylistWindow, state: &AppState) {
    let filtered = state.playlist.filter(&state.playlist_filter);
    let rows: Vec<PlaylistRowData> = filtered
        .iter()
        .map(|(idx, item)| PlaylistRowData {
            index: *idx as i32,
            title: item.title.clone().into(),
            duration: item.duration_label.clone().into(),
            active: state.playlist.current_index == Some(*idx),
        })
        .collect();
    main.set_playlist_items(ModelRc::new(VecModel::from(rows.clone())));
    main.set_shuffle_enabled(state.playlist.shuffle);
    main.set_repeat_label(state.repeat_label().into());

    float_win.set_items(ModelRc::new(VecModel::from(rows)));
    float_win.set_status_text(format!("{} itens", state.playlist.items.len()).into());
    float_win.set_shuffle_enabled(state.playlist.shuffle);
    float_win.set_repeat_label(state.repeat_label().into());
}

fn refresh_shortcuts_model(main: &MainWindow, state: &AppState) {
    let rows: Vec<ShortcutRowData> = state
        .config
        .shortcuts
        .rows()
        .into_iter()
        .map(|(id, label, binding)| ShortcutRowData {
            id: id.into(),
            label: label.into(),
            binding: binding.into(),
        })
        .collect();
    main.set_shortcuts(ModelRc::new(VecModel::from(rows)));
}

fn refresh_skins_model(main: &MainWindow, state: &AppState) {
    let rows: Vec<SkinRowData> = state
        .skins
        .iter()
        .map(|s| {
            let preview_path = PathBuf::from("assets/skins").join(format!("{}.png", s.id));
            let preview = Image::load_from_path(&preview_path).unwrap_or_default();
            SkinRowData {
                id: s.id.clone().into(),
                name: s.name.clone().into(),
                description: s.description.clone().into(),
                accent: color_from_hex(&s.accent),
                bg: color_from_hex(&s.bg),
                active: s.id == state.config.active_skin,
                preview,
            }
        })
        .collect();
    main.set_skins(ModelRc::new(VecModel::from(rows)));
}

fn sync_eq_to_ui(main: &MainWindow, state: &AppState) {
    let eq = &state.config.audio_eq;
    main.set_eq_enabled(eq.enabled);
    main.set_eq_preset(eq.preset.clone().into());
    main.set_eq_preamp(eq.preamp_db);
    main.set_eq_b0(eq.bands_db[0]);
    main.set_eq_b1(eq.bands_db[1]);
    main.set_eq_b2(eq.bands_db[2]);
    main.set_eq_b3(eq.bands_db[3]);
    main.set_eq_b4(eq.bands_db[4]);
    main.set_eq_b5(eq.bands_db[5]);
    main.set_eq_b6(eq.bands_db[6]);
    main.set_eq_b7(eq.bands_db[7]);
    main.set_eq_b8(eq.bands_db[8]);
    main.set_eq_b9(eq.bands_db[9]);
}

fn play_path(main: &MainWindow, float_win: &PlaylistWindow, state: &mut AppState, path: &PathBuf) {
    let path_str = path.to_string_lossy().to_string();
    let resume = if state.config.remember_positions {
        state.config.resume_positions.get(&path_str).copied()
    } else {
        None
    };

    if let Err(err) = state.engine.load_file(path, resume) {
        show_toast(main, state, &format!("Erro ao abrir: {err}"));
        return;
    }

    state.config.add_recent(&path_str);
    state.playlist.add_file(&path_str);
    state.playlist.current_index = state.playlist.items.iter().position(|i| i.path == path_str);

    // Load cached sidecar AI subtitle automatically if present
    let sidecar = sidecar_srt_path(path, &state.config.ai.target_lang);
    if sidecar.exists() {
        if let Ok(loaded) = load_srt_file(&sidecar) {
            state.cues = loaded;
            let _ = state.engine.load_external_subtitle(&sidecar);
            show_toast(main, state, "Legenda IA em cache (.SRT) carregada");
        }
    } else if resume.is_some() {
        show_toast(main, state, &format!("Retomado em {}", format_time(resume.unwrap_or(0.0))));
    }

    let title = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(&path_str)
        .to_string();
    main.set_media_title(title.into());
    main.set_is_playing(true);
    let _ = state.config.save();
    refresh_playlist_models(main, float_win, state);
}

fn main() -> Result<(), slint::PlatformError> {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .try_init();

    let main_win = MainWindow::new()?;
    let float_win = PlaylistWindow::new()?;
    let state = Rc::new(RefCell::new(AppState::new()));

    // Initial UI hydration
    {
        let st = state.borrow();
        let skin = st.active_skin();
        apply_skin_to_window(&main_win, &skin);
        apply_skin_to_playlist_window(&float_win, &skin);

        main_win.set_backend_badge(st.engine.backend_label().into());
        main_win.set_volume(st.config.volume as f32);
        main_win.set_is_muted(st.config.muted);
        main_win.set_ai_enabled(st.config.ai.enabled);
        main_win.set_dual_subs(st.config.ai.dual_subtitles);
        main_win.set_sub_font_size(st.config.ai.font_size as i32);
        main_win.set_target_lang(st.config.ai.target_lang.clone().into());

        main_win.set_hw_cpu(format!("{} ({} núcleos)", st.hw.cpu_brand, st.hw.cpu_cores).into());
        main_win.set_hw_ram(format!("{:.1} GB ({:.1} GB livres)", st.hw.total_ram_gb, st.hw.available_ram_gb).into());
        main_win.set_hw_gpu(format!("{} [{}]", st.hw.gpu_name, st.hw.gpu_backend).into());
        main_win.set_hw_tier(st.hw.tier_label.clone().into());
        main_win.set_hw_whisper_rec(format!("{} ({})", st.hw.recommended_whisper, st.hw.recommended_whisper_size).into());
        main_win.set_hw_trans_rec(format!("{} ({})", st.hw.recommended_translator, st.hw.recommended_translator_size).into());
        main_win.set_hw_reason(st.hw.reasoning.clone().into());

        main_win.set_hwdec_mode(st.config.video.hwdec.clone().into());
        main_win.set_playback_speed(st.config.video.speed);
        main_win.set_v_brightness(st.config.video.brightness as f32);
        main_win.set_v_contrast(st.config.video.contrast as f32);
        main_win.set_v_saturation(st.config.video.saturation as f32);
        main_win.set_v_gamma(st.config.video.gamma as f32);
        main_win.set_v_hue(st.config.video.hue as f32);
        main_win.set_aspect_ratio(st.config.video.aspect_ratio.clone().into());
        main_win.set_audio_delay_ms(st.config.video.audio_delay_ms as f32);
        main_win.set_sub_delay_ms(st.config.video.sub_delay_ms as f32);

        sync_eq_to_ui(&main_win, &st);
        refresh_playlist_models(&main_win, &float_win, &st);
        refresh_shortcuts_model(&main_win, &st);
        refresh_skins_model(&main_win, &st);
    }

    // Drawer toggle
    {
        let mw = main_win.as_weak();
        main_win.on_toggle_drawer(move |tab| {
            if let Some(m) = mw.upgrade() {
                let current = m.get_active_drawer();
                if current == tab {
                    m.set_active_drawer("".into());
                } else {
                    m.set_active_drawer(tab);
                }
            }
        });
    }

    // Floating playlist window toggle
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        main_win.on_toggle_floating_playlist(move || {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            let next = !m.get_floating_playlist_open();
            m.set_floating_playlist_open(next);
            if next {
                let _ = f.show();
                show_toast(&m, &mut st.borrow_mut(), "Playlist flutuante destacada");
            } else {
                let _ = f.hide();
            }
        });
    }

    // Open media file
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        let open_handler = move || {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            if let Some(file) = FileDialog::new()
                .add_filter("Vídeos e Áudio", &["mp4", "mkv", "avi", "mov", "webm", "flv", "wmv", "m4v", "ts", "mp3", "flac"])
                .pick_file()
            {
                play_path(&m, &f, &mut st.borrow_mut(), &file);
            }
        };
        main_win.on_open_file_clicked(open_handler.clone());
        float_win.on_add_file_clicked(open_handler);
    }

    // Open folder
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        let folder_handler = move || {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            if let Some(dir) = FileDialog::new().pick_folder() {
                let mut s = st.borrow_mut();
                let count = s.playlist.add_folder(&dir);
                show_toast(&m, &mut s, &format!("{count} vídeos adicionados da pasta"));
                refresh_playlist_models(&m, &f, &s);
            }
        };
        main_win.on_open_folder_clicked(folder_handler.clone());
        float_win.on_add_folder_clicked(folder_handler);
    }

    // Open / Save playlist
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        let open_pl = move || {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            if let Some(file) = FileDialog::new()
                .add_filter("Playlists", &["m3u8", "m3u", "xspf", "json"])
                .pick_file()
            {
                let mut s = st.borrow_mut();
                match s.playlist.load_from_file(&file) {
                    Ok(n) => show_toast(&m, &mut s, &format!("Playlist carregada ({n} itens)")),
                    Err(e) => show_toast(&m, &mut s, &format!("Erro: {e}")),
                }
                refresh_playlist_models(&m, &f, &s);
            }
        };
        main_win.on_open_playlist_clicked(open_pl.clone());
        float_win.on_open_playlist_clicked(open_pl);
    }

    {
        let mw = main_win.as_weak();
        let st = state.clone();
        let save_pl = move || {
            let Some(m) = mw.upgrade() else { return };
            if let Some(file) = FileDialog::new()
                .set_file_name("minha-playlist.m3u8")
                .add_filter("M3U8", &["m3u8"])
                .add_filter("XSPF", &["xspf"])
                .add_filter("JSON", &["json"])
                .save_file()
            {
                let mut s = st.borrow_mut();
                match s.playlist.save_to_file(&file) {
                    Ok(()) => show_toast(&m, &mut s, "Playlist salva com sucesso!"),
                    Err(e) => show_toast(&m, &mut s, &format!("Erro ao salvar: {e}")),
                }
            }
        };
        main_win.on_save_playlist_clicked(save_pl.clone());
        float_win.on_save_playlist_clicked(save_pl);
    }

    // Playback transport
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_toggle_play_clicked(move || {
            let Some(m) = mw.upgrade() else { return };
            let playing = st.borrow_mut().engine.toggle_pause();
            m.set_is_playing(playing);
        });
    }
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_stop_clicked(move || {
            let Some(m) = mw.upgrade() else { return };
            st.borrow_mut().engine.stop();
            m.set_is_playing(false);
            m.set_progress(0.0);
            m.set_current_time("00:00".into());
        });
    }
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        main_win.on_next_clicked(move || {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            let path = st.borrow_mut().playlist.select_next().map(|i| PathBuf::from(&i.path));
            if let Some(p) = path {
                play_path(&m, &f, &mut st.borrow_mut(), &p);
            }
        });
    }
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        main_win.on_prev_clicked(move || {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            let path = st.borrow_mut().playlist.select_prev().map(|i| PathBuf::from(&i.path));
            if let Some(p) = path {
                play_path(&m, &f, &mut st.borrow_mut(), &p);
            }
        });
    }
    {
        let st = state.clone();
        main_win.on_seek_changed(move |val| {
            st.borrow_mut().engine.seek_absolute(val as f64);
        });
    }
    {
        let st = state.clone();
        main_win.on_volume_changed(move |val| {
            let mut s = st.borrow_mut();
            let vol = val.round() as i32;
            s.config.volume = vol;
            s.engine.set_volume(vol);
        });
    }
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_mute_clicked(move || {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            s.config.muted = !s.config.muted;
            let muted = s.config.muted;
            s.engine.set_mute(muted);
            m.set_is_muted(muted);
        });
    }
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_loop_ab_clicked(move || {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            let label = s.engine.cycle_ab_loop();
            show_toast(&m, &mut s, label);
        });
    }
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_screenshot_clicked(move || {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            match s.engine.screenshot() {
                Ok(()) => show_toast(&m, &mut s, "Captura de frame salva!"),
                Err(e) => show_toast(&m, &mut s, &format!("Erro na captura: {e}")),
            }
        });
    }
    {
        let mw = main_win.as_weak();
        main_win.on_fullscreen_clicked(move || {
            let Some(m) = mw.upgrade() else { return };
            let next = !m.get_is_fullscreen();
            m.set_is_fullscreen(next);
            m.window().set_fullscreen(next);
        });
    }

    // Export SRT
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_export_srt_clicked(move || {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            let default_path = s
                .engine
                .current_file
                .as_ref()
                .map(|p| sidecar_srt_path(&PathBuf::from(p), &s.config.ai.target_lang));
            let target = default_path.or_else(|| {
                FileDialog::new()
                    .set_file_name("legenda.cinesub.pt.srt")
                    .add_filter("SRT", &["srt"])
                    .save_file()
            });
            if let Some(p) = target {
                match save_srt_file(&p, &s.cues, s.config.ai.dual_subtitles) {
                    Ok(()) => show_toast(&m, &mut s, "Legenda .SRT exportada!"),
                    Err(e) => show_toast(&m, &mut s, &format!("Erro SRT: {e}")),
                }
            }
        });
    }

    // Equalizer
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_apply_eq_preset(move |name| {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            if s.config.audio_eq.apply_preset(&name) {
                let eq = s.config.audio_eq.clone();
                s.engine.apply_equalizer(&eq);
                sync_eq_to_ui(&m, &s);
                let _ = s.config.save();
                show_toast(&m, &mut s, &format!("EQ: {name}"));
            }
        });
    }
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_eq_changed(move || {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            s.config.audio_eq.enabled = m.get_eq_enabled();
            s.config.audio_eq.preamp_db = m.get_eq_preamp();
            s.config.audio_eq.bands_db = [
                m.get_eq_b0(), m.get_eq_b1(), m.get_eq_b2(), m.get_eq_b3(), m.get_eq_b4(),
                m.get_eq_b5(), m.get_eq_b6(), m.get_eq_b7(), m.get_eq_b8(), m.get_eq_b9(),
            ];
            s.config.audio_eq.preset = "Personalizado".into();
            let eq = s.config.audio_eq.clone();
            s.engine.apply_equalizer(&eq);
            let _ = s.config.save();
        });
    }

    // Video controls
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_video_controls_changed(move || {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            s.config.video.speed = m.get_playback_speed();
            s.config.video.brightness = m.get_v_brightness().round() as i32;
            s.config.video.contrast = m.get_v_contrast().round() as i32;
            s.config.video.saturation = m.get_v_saturation().round() as i32;
            s.config.video.gamma = m.get_v_gamma().round() as i32;
            s.config.video.hue = m.get_v_hue().round() as i32;
            s.config.video.audio_delay_ms = m.get_audio_delay_ms().round() as i32;
            s.config.video.sub_delay_ms = m.get_sub_delay_ms().round() as i32;
            let v = s.config.video.clone();
            s.engine.apply_video_controls(&v);
            let _ = s.config.save();
        });
    }
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_set_hwdec(move |mode| {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            s.config.video.hwdec = mode.to_string();
            let v = s.config.video.clone();
            s.engine.apply_video_controls(&v);
            m.set_hwdec_mode(mode);
            m.set_backend_badge(s.engine.backend_label().into());
            let _ = s.config.save();
        });
    }
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_set_aspect_ratio(move |ar| {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            s.config.video.aspect_ratio = ar.to_string();
            let v = s.config.video.clone();
            s.engine.apply_video_controls(&v);
            m.set_aspect_ratio(ar);
            let _ = s.config.save();
        });
    }
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_reset_video_controls(move || {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            s.config.video = Default::default();
            let v = s.config.video.clone();
            s.engine.apply_video_controls(&v);
            m.set_playback_speed(1.0);
            m.set_v_brightness(0.0);
            m.set_v_contrast(0.0);
            m.set_v_saturation(0.0);
            m.set_v_gamma(0.0);
            m.set_v_hue(0.0);
            m.set_audio_delay_ms(0.0);
            m.set_sub_delay_ms(0.0);
            m.set_aspect_ratio("auto".into());
            show_toast(&m, &mut s, "Controles de vídeo restaurados");
            let _ = s.config.save();
        });
    }

    // AI Settings
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_set_target_lang(move |lang| {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            s.config.ai.target_lang = lang.to_string();
            m.set_target_lang(lang);
            let _ = s.config.save();
            show_toast(&m, &mut s, "Idioma de legenda atualizado");
        });
    }
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_ai_settings_changed(move || {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            s.config.ai.enabled = m.get_ai_enabled();
            s.config.ai.dual_subtitles = m.get_dual_subs();
            s.config.ai.font_size = m.get_sub_font_size().max(14) as u32;
            let _ = s.config.save();
        });
    }

    // Skins
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        main_win.on_select_skin(move |skin_id| {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            let mut s = st.borrow_mut();
            s.config.active_skin = skin_id.to_string();
            let skin = s.active_skin();
            apply_skin_to_window(&m, &skin);
            apply_skin_to_playlist_window(&f, &skin);
            refresh_skins_model(&m, &s);
            show_toast(&m, &mut s, &format!("Skin aplicada: {}", skin.name));
            let _ = s.config.save();
        });
    }

    // Shortcuts
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_shortcut_updated(move |id, key| {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            let conflicts = s.config.shortcuts.set_binding(&id, &key);
            refresh_shortcuts_model(&m, &s);
            let _ = s.config.save();
            if conflicts.is_empty() {
                show_toast(&m, &mut s, &format!("Atalho salvo: {key}"));
            } else {
                show_toast(&m, &mut s, &format!("Conflito com: {}", conflicts.join(", ")));
            }
        });
    }
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        main_win.on_reset_shortcuts(move || {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            s.config.shortcuts.reset_defaults();
            refresh_shortcuts_model(&m, &s);
            let _ = s.config.save();
            show_toast(&m, &mut s, "Atalhos restaurados para o padrão");
        });
    }

    // Playlist item selection / remove / sort / shuffle / repeat / search
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        let sel = move |idx: i32| {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            let path = st.borrow().playlist.items.get(idx as usize).map(|i| PathBuf::from(&i.path));
            if let Some(p) = path {
                play_path(&m, &f, &mut st.borrow_mut(), &p);
            }
        };
        main_win.on_playlist_item_selected(sel.clone());
        float_win.on_item_selected(sel);
    }
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        let rem = move |idx: i32| {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            let mut s = st.borrow_mut();
            s.playlist.remove(idx as usize);
            refresh_playlist_models(&m, &f, &s);
        };
        main_win.on_playlist_item_removed(rem.clone());
        float_win.on_item_removed(rem);
    }
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        let clr = move || {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            let mut s = st.borrow_mut();
            s.playlist.clear();
            refresh_playlist_models(&m, &f, &s);
        };
        main_win.on_playlist_clear(clr.clone());
        float_win.on_clear_clicked(clr);
    }
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        let srt = move || {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            let mut s = st.borrow_mut();
            s.playlist.sort_natural();
            refresh_playlist_models(&m, &f, &s);
        };
        main_win.on_playlist_sort(srt.clone());
        float_win.on_sort_clicked(srt);
    }
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        let shf = move || {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            let mut s = st.borrow_mut();
            s.playlist.shuffle = !s.playlist.shuffle;
            refresh_playlist_models(&m, &f, &s);
        };
        main_win.on_playlist_shuffle(shf.clone());
        float_win.on_shuffle_toggled(shf);
    }
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        let rep = move || {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            let mut s = st.borrow_mut();
            s.playlist.repeat = match s.playlist.repeat {
                RepeatMode::Off => RepeatMode::All,
                RepeatMode::All => RepeatMode::One,
                RepeatMode::One => RepeatMode::Off,
            };
            refresh_playlist_models(&m, &f, &s);
        };
        main_win.on_playlist_repeat(rep.clone());
        float_win.on_repeat_cycled(rep);
    }
    {
        let mw = main_win.as_weak();
        let fw = float_win.as_weak();
        let st = state.clone();
        let srch = move |q: SharedString| {
            let (Some(m), Some(f)) = (mw.upgrade(), fw.upgrade()) else { return };
            let mut s = st.borrow_mut();
            s.playlist_filter = q.to_string();
            refresh_playlist_models(&m, &f, &s);
        };
        main_win.on_playlist_search_changed(srch.clone());
        float_win.on_search_changed(srch);
    }

    // 100ms playback + subtitle sync + toast auto-hide timer
    let timer = Timer::default();
    {
        let mw = main_win.as_weak();
        let st = state.clone();
        timer.start(TimerMode::Repeated, Duration::from_millis(100), move || {
            let Some(m) = mw.upgrade() else { return };
            let mut s = st.borrow_mut();
            let speed = s.config.video.speed;
            s.engine.tick_preview(0.1, speed);

            let pos = s.engine.position_secs();
            let dur = s.engine.duration_secs();
            m.set_progress(pos as f32);
            m.set_duration(dur.max(1.0) as f32);
            m.set_current_time(format_time(pos).into());
            m.set_total_time(format_time(dur).into());

            if let Some(cue) = find_active_cue(&s.cues, ((pos * 1000.0) as u64) % 15_000) {
                let (prim, sec) = cue.display_text(s.config.ai.dual_subtitles);
                m.set_subtitle_primary(prim.into());
                m.set_subtitle_secondary(sec.into());
            }

            if let Some(cur) = s.engine.current_file.clone() {
                s.config.record_position(&cur, pos, dur);
            }

            if s.toast_ticks > 0 {
                s.toast_ticks -= 1;
                if s.toast_ticks == 0 {
                    m.set_toast_message("".into());
                }
            }
        });
    }

    main_win.run()
}
