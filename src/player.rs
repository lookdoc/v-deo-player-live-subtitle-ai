use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_void};
use std::path::Path;

use anyhow::{Context, Result};
use libloading::{Library, Symbol};
use tracing::{info, warn};

use crate::config::{AudioEqSettings, VideoControlSettings};

/// Minimal dynamic bindings for `libmpv` client API (`mpv-2.dll` / `libmpv.so.2`).
/// Loading dynamically keeps builds green on machines without `mpv.lib` and pairs
/// cleanly with bundling `libmpv-2.dll` inside the Inno Setup Windows installer.
#[allow(non_camel_case_types)]
type MpvHandle = c_void;

type FnCreate = unsafe extern "C" fn() -> *mut MpvHandle;
type FnInitialize = unsafe extern "C" fn(*mut MpvHandle) -> c_int;
type FnTerminateDestroy = unsafe extern "C" fn(*mut MpvHandle);
type FnCommand = unsafe extern "C" fn(*mut MpvHandle, *const *const c_char) -> c_int;
type FnSetOptionString = unsafe extern "C" fn(*mut MpvHandle, *const c_char, *const c_char) -> c_int;
type FnSetPropertyString = unsafe extern "C" fn(*mut MpvHandle, *const c_char, *const c_char) -> c_int;
type FnGetPropertyString = unsafe extern "C" fn(*mut MpvHandle, *const c_char) -> *mut c_char;
type FnFree = unsafe extern "C" fn(*mut c_void);

struct MpvApi {
    _lib: Library,
    handle: *mut MpvHandle,
    terminate_destroy: FnTerminateDestroy,
    command: FnCommand,
    set_property_string: FnSetPropertyString,
    get_property_string: FnGetPropertyString,
    free: FnFree,
}

// libmpv client handles are thread-safe according to libmpv documentation.
unsafe impl Send for MpvApi {}

impl Drop for MpvApi {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { (self.terminate_destroy)(self.handle) };
            self.handle = std::ptr::null_mut();
        }
    }
}

impl MpvApi {
    fn try_load(hwdec: &str) -> Result<Self> {
        let candidates: &[&str] = if cfg!(target_os = "windows") {
            &["libmpv-2.dll", "mpv-2.dll", "mpv-1.dll"]
        } else if cfg!(target_os = "macos") {
            &["libmpv.2.dylib", "libmpv.dylib"]
        } else {
            &["libmpv.so.2", "libmpv.so", "libmpv.so.1"]
        };

        let mut last_err = None;
        let mut loaded = None;
        for name in candidates {
            match unsafe { Library::new(name) } {
                Ok(lib) => {
                    info!("Loaded libmpv dynamically from {name}");
                    loaded = Some(lib);
                    break;
                }
                Err(err) => last_err = Some(err),
            }
        }
        let lib = loaded.with_context(|| format!("libmpv not found ({last_err:?})"))?;

        let (create, init, terminate_destroy, command, set_opt, set_prop, get_prop, free) = unsafe {
            let create: Symbol<FnCreate> = lib.get(b"mpv_create\0")?;
            let init: Symbol<FnInitialize> = lib.get(b"mpv_initialize\0")?;
            let terminate_destroy: Symbol<FnTerminateDestroy> = lib.get(b"mpv_terminate_destroy\0")?;
            let command: Symbol<FnCommand> = lib.get(b"mpv_command\0")?;
            let set_opt: Symbol<FnSetOptionString> = lib.get(b"mpv_set_option_string\0")?;
            let set_prop: Symbol<FnSetPropertyString> = lib.get(b"mpv_set_property_string\0")?;
            let get_prop: Symbol<FnGetPropertyString> = lib.get(b"mpv_get_property_string\0")?;
            let free: Symbol<FnFree> = lib.get(b"mpv_free\0")?;
            (*create, *init, *terminate_destroy, *command, *set_opt, *set_prop, *get_prop, *free)
        };

        let handle = unsafe { create() };
        if handle.is_null() {
            anyhow::bail!("mpv_create returned null");
        }

        // Configure safe hardware acceleration & player defaults before initialize
        for (k, v) in [
            ("hwdec", hwdec),
            ("vo", "gpu"),
            ("keep-open", "yes"),
            ("osc", "no"),
            ("osd-level", "0"),
            ("sub-auto", "fuzzy"),
            ("volume-max", "150"),
        ] {
            let ck = CString::new(k)?;
            let cv = CString::new(v)?;
            unsafe { set_opt(handle, ck.as_ptr(), cv.as_ptr()) };
        }

        let rc = unsafe { init(handle) };
        if rc < 0 {
            unsafe { terminate_destroy(handle) };
            anyhow::bail!("mpv_initialize failed with code {rc}");
        }

        Ok(Self {
            _lib: lib,
            handle,
            terminate_destroy,
            command,
            set_property_string: set_prop,
            get_property_string: get_prop,
            free,
        })
    }

    fn cmd(&self, args: &[&str]) -> Result<()> {
        let cstrings: Vec<CString> = args
            .iter()
            .map(|a| CString::new(*a))
            .collect::<std::result::Result<_, _>>()?;
        let mut ptrs: Vec<*const c_char> = cstrings.iter().map(|s| s.as_ptr()).collect();
        ptrs.push(std::ptr::null());
        let rc = unsafe { (self.command)(self.handle, ptrs.as_ptr()) };
        if rc < 0 {
            anyhow::bail!("mpv command {:?} failed ({rc})", args);
        }
        Ok(())
    }

    fn set_prop(&self, name: &str, value: &str) -> Result<()> {
        let cn = CString::new(name)?;
        let cv = CString::new(value)?;
        let rc = unsafe { (self.set_property_string)(self.handle, cn.as_ptr(), cv.as_ptr()) };
        if rc < 0 {
            anyhow::bail!("mpv set_prop {name}={value} failed ({rc})");
        }
        Ok(())
    }

    fn get_prop(&self, name: &str) -> Option<String> {
        let cn = CString::new(name).ok()?;
        let ptr = unsafe { (self.get_property_string)(self.handle, cn.as_ptr()) };
        if ptr.is_null() {
            return None;
        }
        let s = unsafe { CStr::from_ptr(ptr).to_string_lossy().into_owned() };
        unsafe { (self.free)(ptr as *mut c_void) };
        Some(s)
    }
}

enum PlayerBackend {
    LibMpv(MpvApi),
    Preview {
        playing: bool,
        position_secs: f64,
        duration_secs: f64,
        loaded_file: Option<String>,
    },
}

pub struct VideoEngine {
    backend: PlayerBackend,
    pub hwdec_active: String,
    pub current_file: Option<String>,
    pub ab_start: Option<f64>,
    pub ab_end: Option<f64>,
}

impl VideoEngine {
    pub fn new(hwdec: &str) -> Self {
        match MpvApi::try_load(hwdec) {
            Ok(mpv) => Self {
                backend: PlayerBackend::LibMpv(mpv),
                hwdec_active: hwdec.to_string(),
                current_file: None,
                ab_start: None,
                ab_end: None,
            },
            Err(err) => {
                warn!("Falling back to Preview engine (libmpv unavailable): {err}");
                Self {
                    backend: PlayerBackend::Preview {
                        playing: false,
                        position_secs: 0.0,
                        duration_secs: 142.0,
                        loaded_file: None,
                    },
                    hwdec_active: "preview".to_string(),
                    current_file: None,
                    ab_start: None,
                    ab_end: None,
                }
            }
        }
    }

    pub fn is_native_mpv(&self) -> bool {
        matches!(self.backend, PlayerBackend::LibMpv(_))
    }

    pub fn backend_label(&self) -> String {
        match &self.backend {
            PlayerBackend::LibMpv(_) => format!("libmpv • HW: {}", self.hwdec_active),
            PlayerBackend::Preview { .. } => "Modo Preview (libmpv-2.dll não encontrada)".into(),
        }
    }

    pub fn load_file(&mut self, path: &Path, start_at_secs: Option<f64>) -> Result<()> {
        let p_str = path.to_string_lossy().to_string();
        self.current_file = Some(p_str.clone());
        self.ab_start = None;
        self.ab_end = None;
        match &mut self.backend {
            PlayerBackend::LibMpv(mpv) => {
                mpv.cmd(&["loadfile", &p_str, "replace"])?;
                if let Some(pos) = start_at_secs {
                    if pos > 3.0 {
                        let _ = mpv.set_prop("time-pos", &format!("{pos:.2}"));
                    }
                }
                let _ = mpv.set_prop("pause", "no");
            }
            PlayerBackend::Preview {
                playing,
                position_secs,
                loaded_file,
                ..
            } => {
                *loaded_file = Some(p_str);
                *position_secs = start_at_secs.unwrap_or(0.0);
                *playing = true;
            }
        }
        Ok(())
    }

    pub fn toggle_pause(&mut self) -> bool {
        match &mut self.backend {
            PlayerBackend::LibMpv(mpv) => {
                let paused = mpv.get_prop("pause").map(|v| v == "yes").unwrap_or(false);
                let next = if paused { "no" } else { "yes" };
                let _ = mpv.set_prop("pause", next);
                next == "no"
            }
            PlayerBackend::Preview { playing, .. } => {
                *playing = !*playing;
                *playing
            }
        }
    }

    pub fn set_paused(&mut self, paused: bool) {
        match &mut self.backend {
            PlayerBackend::LibMpv(mpv) => {
                let _ = mpv.set_prop("pause", if paused { "yes" } else { "no" });
            }
            PlayerBackend::Preview { playing, .. } => {
                *playing = !paused;
            }
        }
    }

    pub fn stop(&mut self) {
        match &mut self.backend {
            PlayerBackend::LibMpv(mpv) => {
                let _ = mpv.cmd(&["stop"]);
            }
            PlayerBackend::Preview { playing, position_secs, .. } => {
                *playing = false;
                *position_secs = 0.0;
            }
        }
    }

    pub fn seek_relative(&mut self, delta_secs: f64) {
        match &mut self.backend {
            PlayerBackend::LibMpv(mpv) => {
                let _ = mpv.cmd(&["seek", &format!("{delta_secs:.2}"), "relative"]);
            }
            PlayerBackend::Preview { position_secs, duration_secs, .. } => {
                *position_secs = (*position_secs + delta_secs).clamp(0.0, *duration_secs);
            }
        }
    }

    pub fn seek_absolute(&mut self, secs: f64) {
        match &mut self.backend {
            PlayerBackend::LibMpv(mpv) => {
                let _ = mpv.set_prop("time-pos", &format!("{secs:.2}"));
            }
            PlayerBackend::Preview { position_secs, duration_secs, .. } => {
                *position_secs = secs.clamp(0.0, *duration_secs);
            }
        }
    }

    pub fn set_volume(&mut self, vol: i32) {
        if let PlayerBackend::LibMpv(mpv) = &self.backend {
            let _ = mpv.set_prop("volume", &vol.clamp(0, 150).to_string());
        }
    }

    pub fn set_mute(&mut self, muted: bool) {
        if let PlayerBackend::LibMpv(mpv) = &self.backend {
            let _ = mpv.set_prop("mute", if muted { "yes" } else { "no" });
        }
    }

    pub fn apply_equalizer(&mut self, eq: &AudioEqSettings) {
        if let PlayerBackend::LibMpv(mpv) = &self.backend {
            let af = eq.to_mpv_af();
            let _ = mpv.set_prop("af", &af);
        }
    }

    pub fn apply_video_controls(&mut self, v: &VideoControlSettings) {
        self.hwdec_active = v.hwdec.clone();
        if let PlayerBackend::LibMpv(mpv) = &self.backend {
            let _ = mpv.set_prop("hwdec", &v.hwdec);
            let _ = mpv.set_prop("speed", &format!("{:.2}", v.speed.clamp(0.25, 4.0)));
            let _ = mpv.set_prop("brightness", &v.brightness.clamp(-100, 100).to_string());
            let _ = mpv.set_prop("contrast", &v.contrast.clamp(-100, 100).to_string());
            let _ = mpv.set_prop("saturation", &v.saturation.clamp(-100, 100).to_string());
            let _ = mpv.set_prop("gamma", &v.gamma.clamp(-100, 100).to_string());
            let _ = mpv.set_prop("hue", &v.hue.clamp(-100, 100).to_string());
            let ar = if v.aspect_ratio == "auto" { "-1" } else { v.aspect_ratio.as_str() };
            let _ = mpv.set_prop("video-aspect-override", ar);
            let _ = mpv.set_prop("audio-delay", &format!("{:.3}", v.audio_delay_ms as f32 / 1000.0));
            let _ = mpv.set_prop("sub-delay", &format!("{:.3}", v.sub_delay_ms as f32 / 1000.0));
        }
    }

    pub fn cycle_ab_loop(&mut self) -> &'static str {
        let pos = self.position_secs();
        match (self.ab_start, self.ab_end) {
            (None, _) => {
                self.ab_start = Some(pos);
                self.ab_end = None;
                if let PlayerBackend::LibMpv(mpv) = &self.backend {
                    let _ = mpv.set_prop("ab-loop-a", &format!("{pos:.2}"));
                }
                "Ponto A marcado"
            }
            (Some(_), None) => {
                self.ab_end = Some(pos);
                if let PlayerBackend::LibMpv(mpv) = &self.backend {
                    let _ = mpv.set_prop("ab-loop-b", &format!("{pos:.2}"));
                }
                "Loop A-B ativo"
            }
            (Some(_), Some(_)) => {
                self.ab_start = None;
                self.ab_end = None;
                if let PlayerBackend::LibMpv(mpv) = &self.backend {
                    let _ = mpv.set_prop("ab-loop-a", "no");
                    let _ = mpv.set_prop("ab-loop-b", "no");
                }
                "Loop A-B desligado"
            }
        }
    }

    pub fn load_external_subtitle(&self, srt_path: &Path) -> Result<()> {
        if let PlayerBackend::LibMpv(mpv) = &self.backend {
            mpv.cmd(&["sub-add", &srt_path.to_string_lossy(), "select"])?;
        }
        Ok(())
    }

    pub fn screenshot(&self) -> Result<()> {
        if let PlayerBackend::LibMpv(mpv) = &self.backend {
            mpv.cmd(&["screenshot", "video"])?;
        }
        Ok(())
    }

    pub fn tick_preview(&mut self, dt_secs: f64, speed: f32) {
        if let PlayerBackend::Preview {
            playing,
            position_secs,
            duration_secs,
            ..
        } = &mut self.backend
        {
            if *playing {
                *position_secs += dt_secs * speed as f64;
                if let (Some(a), Some(b)) = (self.ab_start, self.ab_end) {
                    if b > a && *position_secs >= b {
                        *position_secs = a;
                    }
                }
                if *position_secs >= *duration_secs {
                    *position_secs = 0.0;
                }
            }
        }
    }

    pub fn position_secs(&self) -> f64 {
        match &self.backend {
            PlayerBackend::LibMpv(mpv) => mpv
                .get_prop("time-pos")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0),
            PlayerBackend::Preview { position_secs, .. } => *position_secs,
        }
    }

    pub fn duration_secs(&self) -> f64 {
        match &self.backend {
            PlayerBackend::LibMpv(mpv) => mpv
                .get_prop("duration")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0),
            PlayerBackend::Preview { duration_secs, .. } => *duration_secs,
        }
    }

    pub fn is_playing(&self) -> bool {
        match &self.backend {
            PlayerBackend::LibMpv(mpv) => mpv.get_prop("pause").map(|v| v != "yes").unwrap_or(false),
            PlayerBackend::Preview { playing, .. } => *playing,
        }
    }
}

pub fn format_time(secs: f64) -> String {
    let total = secs.max(0.0) as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}
