# YouClean Performance Report

## Test Environment

- Windows 10 Pro, build 19045, 64-bit
- Intel Core i5-6300HQ, 4 cores / 4 logical processors
- 15.88 GB physical RAM
- Intel HD Graphics 530
- Microsoft Edge WebView2 Runtime

## 0.1.1 Idle Measurement

The application was started alone and measured after 25 seconds on the YouTube home page.

| Metric | Result |
|---|---:|
| Application process | 18.88 MB |
| WebView2 processes | 767.31 MB |
| Combined idle usage | 786.19 MB |
| CPU time observed | 0.094 CPU seconds |
| Release EXE size | 2.67 MB |

The result is well below 1.5 GB. Playback and 4K behavior depend on network, browser decoder support, and the selected video stream.
