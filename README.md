# youclean

youtube in a clean window. windows only.

## run (this)

```powershell
cargo build --release
```

this builds the app. the exe is at `target\release\youclean.exe`.
you need rust and the c++ build tools. webview2 comes with windows 10 and 11.

## what it does

- opens youtube.com in a native window
- plays 4k and 60 fps video, because the webview does the decoding
- hides supported ad containers and overlays with a local script

## privacy

no tracking of my own. youtube and google still collect data as usual.
unofficial app, not connected to youtube.

## license

mit, copyright (c) 2026 aka-captain
