# lunaris-media in PhoLink

This is [lunaris-media](https://github.com/collyn/lunaris-media) by Nguyen Tien Huy ([@collyn](https://github.com/collyn)) at `1dc3e66af3a7fb13a7b97db56a61223a3b3c594e`, licensed GPL-3.0-or-later ([LICENSE](LICENSE)). It was copied here unmodified first and changed afterwards; `git log -- media` has both. Later revisions of the original are AGPL-3.0-or-later. None of them is in here.

Changed since 2026-12-01:

- `src/capture/linux_x11.rs`: the shared memory that holds the picture of the screen can be read by its user only (it was open to every user of the computer). Only what is on the screen is grabbed, whatever size is asked for, and the rest is black. A screen whose pixels are not of 32 bits is refused; memory past the picture was read before.
- `src/capture/linux_wayland.rs`: sizes and offsets that come with a PipeWire buffer are checked before anything is read.
- `tests/x11.sh` tries the X11 capture on X servers of its own.
- `src/encode/mod.rs` (Windows): when no hardware encoder opens, or one fails three times in a row while streaming, the stream continues with FFmpeg's x264. Before, the session ended without a picture.
- `src/encode/windows_qsv.rs` is rewritten. Its structs and constants did not match Intel's headers (among them the D3D11 handle type, the likely cause of `SetHandle(D3D11) failed: -6`). It now gives the encoder NV12 pictures in system memory, so it sets no handle and needs no frame allocator. Opening encodes one picture, and x264 takes over if that does not give a key frame. Bitrate and frame rate changes reach the encoder. The input view of the video processor is released after each frame.
- `src/encode/qsv_abi.rs` (new) holds the oneVPL types, transcribed from [libvpl](https://github.com/intel/libvpl)'s headers (MIT), with sizes and offsets checked at build time against what a C compiler printed for those headers. Its tests run on Linux.
- `src/pipeline.rs`: a software encoder on fewer than 6 cores starts at 30 fps when the picture is larger than 1280x720.
- The new QSV encoder has never run on Intel hardware. Its two files were type-checked for Windows in a crate that stands in for the rest of this one.
