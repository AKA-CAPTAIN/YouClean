#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::WebviewUrl;

fn is_allowed_host(host: &str) -> bool {
    host == "youtube.com"
        || host.ends_with(".youtube.com")
        || host == "youtu.be"
        || host.ends_with(".ytimg.com")
        || host == "googlevideo.com"
        || host.ends_with(".googlevideo.com")
        || host == "gstatic.com"
        || host.ends_with(".gstatic.com")
        || host == "google.com"
        || host.ends_with(".google.com")
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let url = "https://www.youtube.com/".parse::<tauri::Url>().unwrap();
            let privacy_script = r#"
(() => {
  const style = document.createElement('style');
  style.textContent = 'ytd-ad-slot-renderer,ytd-in-feed-ad-layout-renderer,ytd-promoted-sparkles-web-renderer,ytd-banner-promo-renderer,ytd-player-legacy-desktop-watch-ads-renderer,tp-yt-paper-dialog:has(yt-mealbar-promo-renderer){display:none!important}';
  (document.head || document.documentElement).appendChild(style);
})();
"#;
            let _window = tauri::WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("YouClean")
                .inner_size(1280.0, 800.0)
                .min_inner_size(800.0, 500.0)
                .resizable(true)
                .decorations(true)
                .visible(true)
                .additional_browser_args("--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,OptimizationHints,MediaRouter,Translate --autoplay-policy=no-user-gesture-required --disable-background-networking --disable-component-update --disable-domain-reliability --disk-cache-size=33554432 --media-cache-size=16777216 --js-flags=--max-old-space-size=256")
                .initialization_script(privacy_script)
                .on_navigation(|url| {
                    url.scheme() == "https"
                        && url
                            .host_str()
                            .map(|host| is_allowed_host(host))
                            .unwrap_or(false)
                })
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running YouClean");
}
