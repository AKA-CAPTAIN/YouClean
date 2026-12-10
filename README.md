# YouClean

<img src=".github/assets/youclean-preview.png" alt="YouClean application preview" width="960">

A lightweight desktop window for YouTube on Windows.

## Overview

YouClean provides a clean, compact window for watching YouTube without a full browser interface.

## Highlights

- Native Windows interface
- Uses Microsoft Edge WebView2
- Low application overhead
- Restricted HTTPS navigation
- DOM cleanup for supported ad containers
- 4K and 60 FPS playback support

## Getting Started

### Requirements

- Windows 10 or newer
- WebView2 Runtime
- Rust
- Microsoft C++ Build Tools

### Build

```powershell
cargo build --release
```

The built executable will be available at:

```text
target\release\youclean.exe
```

## Privacy

YouClean does not run a separate tracking service. The application opens YouTube directly and applies local page cleanup to the YouTube interface.

YouTube and Google may still collect data according to their own policies and account settings.

## License

Copyright (c) 2026 AKA-CAPTAIN
Licensed under the MIT License. See [LICENSE](LICENSE).

## Trademark Notice

YouTube and YouTube logos are trademarks of Google LLC. YouClean is an independent project and is not affiliated with, endorsed by, or sponsored by Google LLC or YouTube.
