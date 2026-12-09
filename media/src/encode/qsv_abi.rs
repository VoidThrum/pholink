//! The part of Intel's oneVPL C interface that `windows_qsv.rs` uses, and the
//! logic around it that needs no Windows.
//!
//! Transcribed from the headers of <https://github.com/intel/libvpl> (MIT):
//! `mfxstructures.h`, `mfxcommon.h`, `mfxdefs.h`, `mfxvideo.h`. The sizes and
//! offsets asserted below were printed by a C program compiled against those
//! headers; a field in the wrong place stops the build. Compiled on Windows,
//! and for tests everywhere (64-bit only, where the layout is the same).

#![cfg_attr(not(target_os = "windows"), allow(dead_code))]

use std::ffi::c_void;
use std::mem::{offset_of, size_of};

use super::KEYFRAME_INTERVAL_ON_DEMAND;
use crate::types::VideoCodec;

pub type MfxStatus = i32;
pub type MfxSession = *mut c_void;
pub type MfxSyncPoint = *mut c_void;

// mfxStatus: errors are negative, warnings positive.
pub const MFX_ERR_NONE: MfxStatus = 0;
pub const MFX_ERR_NOT_ENOUGH_BUFFER: MfxStatus = -5;
pub const MFX_ERR_MORE_DATA: MfxStatus = -10;
pub const MFX_WRN_DEVICE_BUSY: MfxStatus = 2;

// FourCC codes.
pub const MFX_CODEC_AVC: u32 = u32::from_le_bytes(*b"AVC ");
pub const MFX_CODEC_HEVC: u32 = u32::from_le_bytes(*b"HEVC");
pub const MFX_CODEC_AV1: u32 = u32::from_le_bytes(*b"AV1 ");
pub const MFX_FOURCC_NV12: u32 = u32::from_le_bytes(*b"NV12");
pub const MFX_EXTBUFF_AV1_BITSTREAM_PARAM: u32 = u32::from_le_bytes(*b"A1BS");

pub const MFX_CHROMAFORMAT_YUV420: u16 = 1;
pub const MFX_PICSTRUCT_PROGRESSIVE: u16 = 1;
pub const MFX_RATECONTROL_CBR: u16 = 1;
pub const MFX_TARGETUSAGE_BALANCED: u16 = 4;
pub const MFX_IOPATTERN_IN_SYSTEM_MEMORY: u16 = 0x02;
pub const MFX_CODINGOPTION_OFF: u16 = 0x20;

pub const MFX_FRAMETYPE_I: u16 = 0x0001;
pub const MFX_FRAMETYPE_REF: u16 = 0x0040;
pub const MFX_FRAMETYPE_IDR: u16 = 0x0080;

// Dispatcher filters.
pub const MFX_VARIANT_VERSION: u16 = 0x0101;
pub const MFX_VARIANT_TYPE_U32: u32 = 5;
pub const MFX_IMPL_TYPE_HARDWARE: u32 = 0x0002;
pub const MFX_ACCEL_MODE_VIA_D3D11: u32 = 0x0300;

/// `mfxVariant`: version, type, then a union of 8 bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MfxVariant {
    pub version: u16,
    pub type_: u32,
    pub data: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MfxFrameInfo {
    pub reserved: [u32; 4],
    pub channel_id: u16,
    pub bit_depth_luma: u16,
    pub bit_depth_chroma: u16,
    pub shift: u16,
    pub frame_id: [u16; 4],
    pub four_cc: u32,
    pub width: u16,
    pub height: u16,
    pub crop_x: u16,
    pub crop_y: u16,
    pub crop_w: u16,
    pub crop_h: u16,
    pub frame_rate_n: u32,
    pub frame_rate_d: u32,
    pub reserved3: u16,
    pub aspect_ratio_w: u16,
    pub aspect_ratio_h: u16,
    pub pic_struct: u16,
    pub chroma_format: u16,
    pub reserved2: u16,
}

/// `mfxInfoMFX`, with the encoder's arm of its union.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MfxInfoMfx {
    pub reserved: [u32; 7],
    pub low_power: u16,
    pub brc_param_multiplier: u16,
    pub frame_info: MfxFrameInfo,
    pub codec_id: u32,
    pub codec_profile: u16,
    pub codec_level: u16,
    pub num_thread: u16,
    pub target_usage: u16,
    pub gop_pic_size: u16,
    pub gop_ref_dist: u16,
    pub gop_opt_flag: u16,
    pub idr_interval: u16,
    pub rate_control_method: u16,
    pub initial_delay_in_kb: u16,
    pub buffer_size_in_kb: u16,
    pub target_kbps: u16,
    pub max_kbps: u16,
    pub num_slice: u16,
    pub num_ref_frame: u16,
    pub encoded_order: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MfxExtBuffer {
    pub buffer_id: u32,
    pub buffer_sz: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MfxVideoParam {
    pub alloc_id: u32,
    pub reserved: [u32; 2],
    pub reserved3: u16,
    pub async_depth: u16,
    pub mfx: MfxInfoMfx,
    /// The rest of the union with `mfxInfoVPP`, which is the larger one.
    pub union_rest: [u32; 8],
    pub protected: u16,
    pub io_pattern: u16,
    pub ext_param: *mut *mut MfxExtBuffer,
    pub num_ext_param: u16,
    pub reserved2: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MfxFrameData {
    pub ext_param: u64,
    pub num_ext_param: u16,
    pub reserved: [u16; 9],
    pub mem_type: u16,
    pub pitch_high: u16,
    pub time_stamp: u64,
    pub frame_order: u32,
    /// Above zero while the encoder still uses the surface.
    pub locked: u16,
    pub pitch_low: u16,
    pub y: *mut u8,
    pub uv: *mut u8,
    pub v: *mut u8,
    pub a: *mut u8,
    pub mem_id: *mut c_void,
    pub corrupted: u16,
    pub data_flag: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MfxFrameSurface1 {
    pub frame_interface: u64,
    pub version: u16,
    pub reserved1: [u16; 3],
    pub info: MfxFrameInfo,
    pub data: MfxFrameData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MfxBitstream {
    pub reserved: [u32; 6],
    pub decode_time_stamp: i64,
    pub time_stamp: u64,
    pub data: *mut u8,
    pub data_offset: u32,
    pub data_length: u32,
    pub max_length: u32,
    pub pic_struct: u16,
    pub frame_type: u16,
    pub data_flag: u16,
    pub reserved2: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MfxEncodeCtrl {
    pub header: MfxExtBuffer,
    pub reserved: [u32; 4],
    pub reserved1: u16,
    pub nal_unit_type: u16,
    pub skip_frame: u16,
    pub qp: u16,
    pub frame_type: u16,
    pub num_ext_param: u16,
    pub num_payload: u16,
    pub reserved2: u16,
    pub ext_param: *mut *mut MfxExtBuffer,
    pub payload: *mut *mut c_void,
}

/// `mfxExtAV1BitstreamParam`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MfxExtAv1BitstreamParam {
    pub header: MfxExtBuffer,
    pub write_ivf_headers: u16,
    pub reserved: [u16; 31],
}

macro_rules! layout {
    ($t:ty = $size:literal $(, $field:ident @ $at:literal)* $(,)?) => {
        #[cfg(target_pointer_width = "64")]
        const _: () = {
            assert!(size_of::<$t>() == $size);
            $(assert!(offset_of!($t, $field) == $at);)*
        };
    };
}

layout!(MfxVariant = 16, type_ @ 4, data @ 8);
layout!(MfxFrameInfo = 68, four_cc @ 32, width @ 36, crop_w @ 44, frame_rate_n @ 48,
    pic_struct @ 62, chroma_format @ 64);
layout!(MfxInfoMfx = 136, brc_param_multiplier @ 30, frame_info @ 32, codec_id @ 100,
    target_usage @ 110, gop_pic_size @ 112, rate_control_method @ 120,
    buffer_size_in_kb @ 124, target_kbps @ 126, max_kbps @ 128, num_ref_frame @ 132);
layout!(MfxVideoParam = 208, async_depth @ 14, mfx @ 16, protected @ 184, io_pattern @ 186,
    ext_param @ 192, num_ext_param @ 200);
layout!(MfxFrameData = 96, time_stamp @ 32, y @ 48, mem_id @ 80, corrupted @ 88);
layout!(MfxFrameSurface1 = 184, info @ 16, data @ 88);
layout!(MfxBitstream = 72, time_stamp @ 32, data @ 40, data_offset @ 48, data_length @ 52,
    max_length @ 56, pic_struct @ 60, frame_type @ 62);
layout!(MfxEncodeCtrl = 56, frame_type @ 32, num_ext_param @ 34, ext_param @ 40);
layout!(MfxExtAv1BitstreamParam = 72, write_ivf_headers @ 8);

/// What the stream asks of the encoder.
#[derive(Clone, Copy)]
pub struct StreamParams {
    pub codec: VideoCodec,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub bitrate_kbps: u32,
    /// As in `EncoderConfig`.
    pub keyframe_interval: u32,
}

/// Surfaces are whole blocks of 16; the visible size is the crop.
pub fn align16(v: u32) -> u32 {
    (v + 15) & !15
}

/// Parameters for `MFXVideoENCODE_Init` and `_Reset`: low delay (one frame in
/// flight, no B-frames, one reference), constant bitrate, NV12 from system
/// memory. Extension buffers are attached by the caller.
pub fn video_param(stream: &StreamParams) -> MfxVideoParam {
    // Safety: plain C structs, where all zeros means "not specified".
    let mut par: MfxVideoParam = unsafe { std::mem::zeroed() };
    par.async_depth = 1;
    par.io_pattern = MFX_IOPATTERN_IN_SYSTEM_MEMORY;

    let fps = stream.fps.max(1);
    let info = &mut par.mfx.frame_info;
    info.four_cc = MFX_FOURCC_NV12;
    info.chroma_format = MFX_CHROMAFORMAT_YUV420;
    info.pic_struct = MFX_PICSTRUCT_PROGRESSIVE;
    info.width = align16(stream.width) as u16;
    info.height = align16(stream.height) as u16;
    info.crop_w = stream.width as u16;
    info.crop_h = stream.height as u16;
    info.frame_rate_n = fps;
    info.frame_rate_d = 1;

    par.mfx.codec_id = match stream.codec {
        VideoCodec::H264 => MFX_CODEC_AVC,
        VideoCodec::H265 => MFX_CODEC_HEVC,
        VideoCodec::AV1 => MFX_CODEC_AV1,
    };
    // Every I frame is to be an IDR frame: 0 says so for H.264, 1 for H.265.
    par.mfx.idr_interval = u16::from(stream.codec == VideoCodec::H265);
    par.mfx.target_usage = MFX_TARGETUSAGE_BALANCED;
    par.mfx.gop_ref_dist = 1;
    par.mfx.num_ref_frame = 1;
    par.mfx.gop_pic_size = match stream.keyframe_interval {
        0 => fps.saturating_mul(2).min(u16::MAX as u32) as u16,
        // 0 would let the encoder choose; the longest is the nearest to never.
        KEYFRAME_INTERVAL_ON_DEMAND => u16::MAX,
        n => n.min(u16::MAX as u32) as u16,
    };

    par.mfx.rate_control_method = MFX_RATECONTROL_CBR;
    // The fields have 16 bits; the multiplier carries what is above.
    let kbps = stream.bitrate_kbps.max(1);
    let multiplier = kbps / (u16::MAX as u32 + 1) + 1;
    par.mfx.brc_param_multiplier = multiplier.min(u16::MAX as u32) as u16;
    par.mfx.target_kbps = (kbps / multiplier).min(u16::MAX as u32) as u16;
    par.mfx.max_kbps = par.mfx.target_kbps;
    par
}

/// Room for one coded frame: what the encoder says it needs, and never less
/// than a raw NV12 picture.
pub fn bitstream_size(encoder: &MfxInfoMfx, width: u32, height: u32) -> usize {
    let asked = encoder.buffer_size_in_kb as usize
        * 1000
        * encoder.brc_param_multiplier.max(1) as usize;
    let raw = align16(width) as usize * align16(height) as usize * 3 / 2;
    asked.max(raw).max(1 << 20)
}

/// Copies an NV12 picture of `width` x `height` whose planes have `src_pitch`
/// bytes a row, the chroma plane `height` rows after the start (as a mapped
/// D3D11 NV12 texture has it), into `dst`, laid out with `dst_pitch` and
/// `dst_height` rows of luma. Rows and columns beyond the picture are left.
///
/// # Safety
/// `src` must be readable for `src_pitch * (height + height / 2)` bytes, the
/// last row only for `width` bytes.
pub unsafe fn copy_nv12(
    src: *const u8,
    src_pitch: usize,
    width: usize,
    height: usize,
    dst: &mut [u8],
    dst_pitch: usize,
    dst_height: usize,
) {
    assert!(width <= dst_pitch && width <= src_pitch && height <= dst_height);
    assert!(dst.len() >= dst_pitch * (dst_height + dst_height / 2));
    let planes = [(0, 0, height), (height, dst_height, height / 2)];
    for (src_first, dst_first, rows) in planes {
        for row in 0..rows {
            let from = std::slice::from_raw_parts(src.add((src_first + row) * src_pitch), width);
            let at = (dst_first + row) * dst_pitch;
            dst[at..at + width].copy_from_slice(from);
        }
    }
}

/// Whether `data` begins as an H.264 or H.265 byte stream.
pub fn starts_with_start_code(data: &[u8]) -> bool {
    data.starts_with(&[0, 0, 1]) || data.starts_with(&[0, 0, 0, 1])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(codec: VideoCodec) -> StreamParams {
        StreamParams {
            codec,
            width: 1920,
            height: 1080,
            fps: 60,
            bitrate_kbps: 20_000,
            keyframe_interval: 0,
        }
    }

    #[test]
    fn param_for_1080p() {
        let par = video_param(&stream(VideoCodec::H264));
        let info = par.mfx.frame_info;
        assert_eq!((info.width, info.height), (1920, 1088));
        assert_eq!((info.crop_w, info.crop_h), (1920, 1080));
        assert_eq!((info.frame_rate_n, info.frame_rate_d), (60, 1));
        assert_eq!(par.mfx.codec_id, 0x2043_5641);
        assert_eq!(par.mfx.gop_pic_size, 120);
        assert_eq!(par.mfx.idr_interval, 0);
        assert_eq!(par.mfx.target_kbps, 20_000);
        assert_eq!(par.mfx.brc_param_multiplier, 1);
        assert_eq!(par.io_pattern, 0x02);
        assert_eq!(par.async_depth, 1);
    }

    #[test]
    fn every_i_frame_of_h265_is_an_idr_frame() {
        assert_eq!(video_param(&stream(VideoCodec::H265)).mfx.idr_interval, 1);
    }

    #[test]
    fn key_frames_on_demand() {
        let mut s = stream(VideoCodec::H264);
        s.keyframe_interval = KEYFRAME_INTERVAL_ON_DEMAND;
        assert_eq!(video_param(&s).mfx.gop_pic_size, u16::MAX);
    }

    #[test]
    fn a_bitrate_above_16_bits_is_not_cut_off() {
        let mut s = stream(VideoCodec::H264);
        for kbps in [65_535, 65_536, 150_000, 500_000] {
            s.bitrate_kbps = kbps;
            let mfx = video_param(&s).mfx;
            let got = mfx.target_kbps as u32 * mfx.brc_param_multiplier as u32;
            assert!(got <= kbps && kbps - got < mfx.brc_param_multiplier as u32, "{kbps}: {got}");
        }
    }

    #[test]
    fn nv12_rows_and_chroma_land_where_the_encoder_reads() {
        // 4x2 picture, source pitch 6, into pitch 8 with 4 rows of luma.
        let src: Vec<u8> = vec![
            1, 2, 3, 4, 90, 90, //
            5, 6, 7, 8, 90, 90, //
            9, 10, 11, 12,
        ];
        let mut dst = vec![0u8; 8 * 6];
        unsafe { copy_nv12(src.as_ptr(), 6, 4, 2, &mut dst, 8, 4) };
        assert_eq!(&dst[0..8], &[1, 2, 3, 4, 0, 0, 0, 0]);
        assert_eq!(&dst[8..16], &[5, 6, 7, 8, 0, 0, 0, 0]);
        assert_eq!(&dst[32..40], &[9, 10, 11, 12, 0, 0, 0, 0]);
        assert!(dst[16..32].iter().all(|&b| b == 0));
    }

    #[test]
    fn start_codes() {
        assert!(starts_with_start_code(&[0, 0, 0, 1, 0x67]));
        assert!(starts_with_start_code(&[0, 0, 1, 0x67]));
        assert!(!starts_with_start_code(b"DKIF"));
        assert!(!starts_with_start_code(&[]));
    }
}
