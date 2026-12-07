# lunaris-media in PhoLink

This is [lunaris-media](https://github.com/collyn/lunaris-media) by Nguyen Tien Huy ([@collyn](https://github.com/collyn)) at `1dc3e66af3a7fb13a7b97db56a61223a3b3c594e`, licensed GPL-3.0-or-later ([LICENSE](LICENSE)). It was copied here unmodified first and changed afterwards; `git log -- media` has both. Later revisions of the original are AGPL-3.0-or-later. None of them is in here.

Changed since 2026-12-01:

- `src/capture/linux_x11.rs`: the shared memory that holds the picture of the screen can be read by its user only (it was open to every user of the computer). Only what is on the screen is grabbed, whatever size is asked for, and the rest is black. A screen whose pixels are not of 32 bits is refused; memory past the picture was read before.
- `src/capture/linux_wayland.rs`: sizes and offsets that come with a PipeWire buffer are checked before anything is read.
- `tests/x11.sh` tries the X11 capture on X servers of its own.
- `src/encode/mod.rs` (Windows): when no hardware encoder opens, or one fails three times in a row while streaming, the stream continues with FFmpeg's x264. Before, the session ended without a picture. Native QSV is tried only when `preferred_hw` asks for it.
- `src/encode/windows_qsv.rs`: the oneVPL loader is asked for a hardware implementation through D3D11, and it is unloaded when a session fails. The structs and constants in this file do not match Intel's headers (see lunaris-known-issues), so the encoder cannot work yet.
- `src/pipeline.rs`: a software encoder on fewer than 6 cores starts at 30 fps when the picture is larger than 1280x720.
- None of the Windows changes has been compiled or run. Only `pipeline.rs` was checked with `cargo check` on Linux.
