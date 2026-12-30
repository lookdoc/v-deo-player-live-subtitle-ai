fn main() {
    slint_build::compile("ui/main.slint").expect("Failed to compile Slint UI");

    #[cfg(windows)]
    {
        if std::path::Path::new("assets/branding/app.ico").exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon("assets/branding/app.ico");
            res.set("ProductName", "CineSub AI");
            res.set("FileDescription", "CineSub AI — Professional Video Player with Local AI Subtitles");
            res.set("OriginalFilename", "cinesub-player.exe");
            let _ = res.compile();
        }
    }
}
