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
  const hideAds = () => {
    document.querySelectorAll(
      'ytd-ad-slot-renderer, ytd-in-feed-ad-layout-renderer, ytd-promoted-sparkles-web-renderer, ytd-banner-promo-renderer, ytd-player-legacy-desktop-watch-ads-renderer, tp-yt-paper-dialog:has(yt-mealbar-promo-renderer)'
    ).forEach(el => el.remove());
  };
  hideAds();
  if (document.documentElement) {
    new MutationObserver(hideAds).observe(document.documentElement, {
      childList: true,
      subtree: true
    });
  }
})();
"#;
            let _window = tauri::WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("YouClean")
                .inner_size(1280.0, 800.0)
                .min_inner_size(800.0, 500.0)
                .resizable(true)
                .decorations(true)
                .visible(true)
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
