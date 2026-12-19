# YouClean

<img src=".github/assets/youclean-preview.png" alt="YouClean application preview" width="960">

YouTube in a clean, compact window for Windows. 4K and 60 FPS playback work because the webview handles the decoding; the app just gets out of the way.

Under the hood it is Tauri: WebView2 loads youtube.com, navigation stays on YouTube/Google domains, and a small script hides supported ad containers and overlays.

## Requirements

Windows 10 or newer, WebView2 Runtime, Rust, Microsoft C++ Build Tools.

## Build

```powershell
cargo build --release
```

The executable is `target\release\youclean.exe`.

## Privacy

YouClean does not run a separate tracking service. It opens YouTube directly and applies local page cleanup. YouTube and Google may still collect data according to their own policies and account settings.

YouTube is a trademark of Google. This is an unofficial client with no affiliation.

## License

MIT, copyright (c) 2026 AKA-CAPTAIN.
