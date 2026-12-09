//! Native Windows Intel Quick Sync Video encoder (oneVPL).
//!
//! Loads `libvpl.dll` (the oneVPL dispatcher), asks it for a hardware
//! implementation through D3D11 and gives it NV12 pictures in system memory:
//! the captured texture is converted on the GPU and read back once. System
//! memory needs no frame allocator and no handle to the capture's device.
//! The C interface is in [`super::qsv_abi`].
//!
//! Supports H.264, H.265, and AV1 codecs (hardware permitting). Opening
//! encodes one picture and checks what comes out, so a driver that does not
//! go along is refused here and the caller falls back.

#![cfg(target_os = "windows")]

use std::ffi::{c_void, CString};
use std::mem::ManuallyDrop;
use std::ptr;
use std::sync::Arc;
use std::time::Duration;

use windows::core::{Interface, PCSTR};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

use crate::capture::gpu_buffer::GpuBuffer;
use crate::encode::qsv_abi::*;
use crate::encode::{EncoderConfig, VideoEncoder};
use crate::error::MediaError;
use crate::types::*;

/// Surfaces the encoder may hold on to; one is enough while it keeps to one
/// frame in flight.
const SURFACES: usize = 4;
/// How long one picture may take before the encoder is given up.
const SYNC_TIMEOUT_MS: u32 = 1_000;
/// Waits of a millisecond for a busy GPU before the picture is given up.
const BUSY_RETRIES: u32 = 100;

// ─── oneVPL functions ────────────────────────────────────────────────────────

type MfxLoadFn = unsafe extern "C" fn() -> *mut c_void;
type MfxUnloadFn = unsafe extern "C" fn(*mut c_void);
type MfxCreateConfigFn = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
type MfxSetConfigFilterPropertyFn =
    unsafe extern "C" fn(*mut c_void, *const u8, MfxVariant) -> MfxStatus;
type MfxCreateSessionFn = unsafe extern "C" fn(*mut c_void, u32, *mut MfxSession) -> MfxStatus;
type MfxCloseFn = unsafe extern "C" fn(MfxSession) -> MfxStatus;
type MfxEncodeInitFn = unsafe extern "C" fn(MfxSession, *mut MfxVideoParam) -> MfxStatus;
type MfxEncodeCloseFn = unsafe extern "C" fn(MfxSession) -> MfxStatus;
type MfxEncodeFrameAsyncFn = unsafe extern "C" fn(
    MfxSession,
    *mut MfxEncodeCtrl,
    *mut MfxFrameSurface1,
    *mut MfxBitstream,
    *mut MfxSyncPoint,
) -> MfxStatus;
type MfxSyncOperationFn = unsafe extern "C" fn(MfxSession, MfxSyncPoint, u32) -> MfxStatus;

struct VplApi {
    load: MfxLoadFn,
    unload: MfxUnloadFn,
    create_config: MfxCreateConfigFn,
    set_filter: MfxSetConfigFilterPropertyFn,
    create_session: MfxCreateSessionFn,
    close: MfxCloseFn,
    encode_init: MfxEncodeInitFn,
    encode_reset: MfxEncodeInitFn,
    encode_get_param: MfxEncodeInitFn,
    encode_close: MfxEncodeCloseFn,
    encode_frame: MfxEncodeFrameAsyncFn,
    sync: MfxSyncOperationFn,
}

impl VplApi {
    fn load() -> Result<Arc<Self>, MediaError> {
        // Safety: each name is resolved to the signature oneVPL's headers give
        // it. The library stays loaded for the life of the process.
        unsafe {
            let dll = CString::new("libvpl.dll").unwrap();
            let library = LoadLibraryA(PCSTR(dll.as_ptr() as *const u8)).map_err(|e| {
                MediaError::EncoderInitFailed(format!("LoadLibraryA(libvpl.dll) failed: {e}"))
            })?;

            macro_rules! function {
                ($name:literal) => {{
                    let address = GetProcAddress(library, PCSTR(concat!($name, "\0").as_ptr()))
                        .ok_or_else(|| {
                            MediaError::EncoderInitFailed(format!("libvpl.dll has no {}", $name))
                        })?;
                    std::mem::transmute(address)
                }};
            }

            Ok(Arc::new(Self {
                load: function!("MFXLoad"),
                unload: function!("MFXUnload"),
                create_config: function!("MFXCreateConfig"),
                set_filter: function!("MFXSetConfigFilterProperty"),
                create_session: function!("MFXCreateSession"),
                close: function!("MFXClose"),
                encode_init: function!("MFXVideoENCODE_Init"),
                encode_reset: function!("MFXVideoENCODE_Reset"),
                encode_get_param: function!("MFXVideoENCODE_GetVideoParam"),
                encode_close: function!("MFXVideoENCODE_Close"),
                encode_frame: function!("MFXVideoENCODE_EncodeFrameAsync"),
                sync: function!("MFXVideoCORE_SyncOperation"),
            }))
        }
    }
}

// ─── Encoder implementation ─────────────────────────────────────────────────

/// A picture in system memory and the surface that describes it. Both are on
/// the heap: the encoder keeps their addresses while it holds the surface.
struct Surface {
    /// `u128` for the 16-byte alignment oneVPL asks of the planes.
    memory: Vec<u128>,
    header: Box<MfxFrameSurface1>,
}

impl Surface {
    fn new(par: &MfxVideoParam) -> Self {
        let info = par.mfx.frame_info;
        let pitch = info.width as usize;
        let rows = info.height as usize;
        // Black: luma 0, both chroma 128.
        let mut memory = vec![0u128; pitch * rows * 3 / 2 / 16];
        // Safety: whole `u128`s; the chroma plane starts `pitch * rows` in.
        let uv = unsafe {
            let uv = (memory.as_mut_ptr() as *mut u8).add(pitch * rows);
            ptr::write_bytes(uv, 128, pitch * rows / 2);
            uv
        };
        // Safety: a plain C struct, where all zeros means "not specified".
        let mut header: Box<MfxFrameSurface1> = Box::new(unsafe { std::mem::zeroed() });
        header.info = info;
        header.data.y = memory.as_mut_ptr() as *mut u8;
        header.data.uv = uv;
        header.data.v = unsafe { uv.add(1) };
        header.data.pitch_low = pitch as u16;
        header.data.pitch_high = (pitch >> 16) as u16;
        Self { memory, header }
    }

    fn locked(&self) -> bool {
        // Safety: the encoder writes this field behind our back.
        unsafe { ptr::read_volatile(&self.header.data.locked) > 0 }
    }

    fn bytes(&mut self) -> &mut [u8] {
        let len = self.memory.len() * 16;
        // Safety: the same memory, seen as bytes.
        unsafe { std::slice::from_raw_parts_mut(self.memory.as_mut_ptr() as *mut u8, len) }
    }
}

/// `mfxExtAV1BitstreamParam` and the list that points to it, kept for `Reset`.
struct Av1Options {
    param: Box<MfxExtAv1BitstreamParam>,
    list: Box<[*mut MfxExtBuffer; 1]>,
}

impl Av1Options {
    /// The packager takes OBUs; oneVPL puts IVF headers round them unless told.
    fn without_ivf_headers() -> Self {
        let mut param = Box::new(MfxExtAv1BitstreamParam {
            header: MfxExtBuffer {
                buffer_id: MFX_EXTBUFF_AV1_BITSTREAM_PARAM,
                buffer_sz: std::mem::size_of::<MfxExtAv1BitstreamParam>() as u32,
            },
            write_ivf_headers: MFX_CODINGOPTION_OFF,
            reserved: [0; 31],
        });
        let list = Box::new([&mut param.header as *mut MfxExtBuffer]);
        Self { param, list }
    }
}

pub struct WindowsQsvEncoder {
    api: Arc<VplApi>,
    session: MfxSession,
    /// oneVPL loader that made `session`; unloaded after the session is closed.
    loader: *mut c_void,
    device: Option<ID3D11Device>,
    context: Option<ID3D11DeviceContext>,
    video_device: Option<ID3D11VideoDevice>,
    video_context: Option<ID3D11VideoContext>,
    video_processor: Option<ID3D11VideoProcessor>,
    video_enumerator: Option<ID3D11VideoProcessorEnumerator>,
    /// NV12 on the GPU, and its copy the CPU can read.
    textures: Option<(ID3D11Texture2D, ID3D11Texture2D)>,
    surfaces: Vec<Surface>,
    av1: Option<Av1Options>,
    bitstream: Vec<u8>,
    config: Option<EncoderConfig>,
    codec: VideoCodec,
    info: EncoderInfo,
    initialized: bool,
    force_keyframe: bool,
    frame_count: u64,
}

// Safety: used from one thread at a time, as `VideoEncoder` asks; oneVPL
// sessions are not tied to the thread that made them.
unsafe impl Send for WindowsQsvEncoder {}

/// The capture's texture is at the size the stream was asked for; NV12 needs
/// even sides.
fn even(v: u32) -> u32 {
    (v + 1) & !1
}

fn stream_params(config: &EncoderConfig) -> StreamParams {
    StreamParams {
        codec: config.codec,
        width: even(config.width),
        height: even(config.height),
        fps: config.fps,
        bitrate_kbps: config.bitrate_kbps,
        keyframe_interval: config.keyframe_interval,
    }
}

impl WindowsQsvEncoder {
    pub fn new() -> Result<Self, MediaError> {
        let api = VplApi::load()?;
        Ok(Self {
            api,
            session: ptr::null_mut(),
            loader: ptr::null_mut(),
            device: None,
            context: None,
            video_device: None,
            video_context: None,
            video_processor: None,
            video_enumerator: None,
            textures: None,
            surfaces: Vec::new(),
            av1: None,
            bitstream: Vec::new(),
            config: None,
            codec: VideoCodec::H264,
            info: EncoderInfo {
                name: "native_qsv_d3d11".to_string(),
                hw_type: HwAccelType::Qsv,
                supported_codecs: vec![VideoCodec::H264, VideoCodec::H265, VideoCodec::AV1],
            },
            initialized: false,
            force_keyframe: false,
            frame_count: 0,
        })
    }

    pub fn is_available() -> bool {
        Self::new().is_ok()
    }

    /// A hardware implementation that works through D3D11.
    fn init_session(&mut self) -> Result<(), MediaError> {
        // Safety: the loader is kept in `self` at once, so `shutdown` unloads
        // it whatever happens next.
        unsafe {
            self.loader = (self.api.load)();
            if self.loader.is_null() {
                return Err(MediaError::EncoderInitFailed("MFXLoad failed".into()));
            }
            for (name, value) in [
                ("mfxImplDescription.Impl\0", MFX_IMPL_TYPE_HARDWARE),
                (
                    "mfxImplDescription.AccelerationMode\0",
                    MFX_ACCEL_MODE_VIA_D3D11,
                ),
            ] {
                let filter = (self.api.create_config)(self.loader);
                if filter.is_null() {
                    return Err(MediaError::EncoderInitFailed("MFXCreateConfig failed".into()));
                }
                let value = MfxVariant {
                    version: MFX_VARIANT_VERSION,
                    type_: MFX_VARIANT_TYPE_U32,
                    data: value as u64,
                };
                let status = (self.api.set_filter)(filter, name.as_ptr(), value);
                if status != MFX_ERR_NONE {
                    return Err(MediaError::EncoderInitFailed(format!(
                        "MFXSetConfigFilterProperty({}) failed: {status}",
                        name.trim_end_matches('\0')
                    )));
                }
            }
            let mut session: MfxSession = ptr::null_mut();
            let status = (self.api.create_session)(self.loader, 0, &mut session);
            if status < MFX_ERR_NONE || session.is_null() {
                return Err(MediaError::EncoderInitFailed(format!(
                    "MFXCreateSession failed: {status}"
                )));
            }
            self.session = session;
        }
        Ok(())
    }

    /// The parameters for `config`, with the extension buffers attached.
    fn video_param(&mut self, config: &EncoderConfig) -> MfxVideoParam {
        let mut par = video_param(&stream_params(config));
        if let Some(av1) = &mut self.av1 {
            av1.list[0] = &mut av1.param.header;
            par.ext_param = av1.list.as_mut_ptr();
            par.num_ext_param = 1;
        }
        par
    }

    fn init_encoder(&mut self, config: &EncoderConfig) -> Result<(), MediaError> {
        self.av1 = (self.codec == VideoCodec::AV1).then(Av1Options::without_ivf_headers);
        let mut par = self.video_param(config);

        // Safety: `par` and what it points to live through the calls.
        let status = unsafe { (self.api.encode_init)(self.session, &mut par) };
        if status < MFX_ERR_NONE {
            return Err(MediaError::EncoderInitFailed(format!(
                "MFXVideoENCODE_Init failed: {status}"
            )));
        }
        if status > MFX_ERR_NONE {
            log::info!("MFXVideoENCODE_Init adjusted the parameters (warning {status})");
        }

        // Safety: as above; zeros ask for no extension buffers back.
        let mut actual: MfxVideoParam = unsafe { std::mem::zeroed() };
        let status = unsafe { (self.api.encode_get_param)(self.session, &mut actual) };
        if status < MFX_ERR_NONE {
            return Err(MediaError::EncoderInitFailed(format!(
                "MFXVideoENCODE_GetVideoParam failed: {status}"
            )));
        }
        let size = bitstream_size(&actual.mfx, config.width, config.height);
        self.bitstream = vec![0; size];

        let par = video_param(&stream_params(config));
        self.surfaces = (0..SURFACES).map(|_| Surface::new(&par)).collect();
        Ok(())
    }

    /// Takes effect from the next picture. The encoder decides whether the
    /// change needs a key frame.
    fn reconfigure(&mut self, config: EncoderConfig) -> Result<(), MediaError> {
        let mut par = self.video_param(&config);
        // Safety: `par` and what it points to live through the call.
        let status = unsafe { (self.api.encode_reset)(self.session, &mut par) };
        if status < MFX_ERR_NONE {
            return Err(MediaError::EncodeError(format!(
                "MFXVideoENCODE_Reset failed: {status}"
            )));
        }
        self.config = Some(config);
        Ok(())
    }

    fn create_textures(&mut self, width: u32, height: u32) -> Result<(), MediaError> {
        let device = self
            .device
            .as_ref()
            .ok_or(MediaError::EncoderNotInitialized)?;
        let mut desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_NV12,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let create = |desc: &D3D11_TEXTURE2D_DESC| {
            let mut texture = None;
            // Safety: a valid description, and a place for the result.
            unsafe { device.CreateTexture2D(desc, None, Some(&mut texture)) }.map_err(|e| {
                MediaError::EncoderInitFailed(format!("CreateTexture2D(NV12) failed: {e}"))
            })?;
            texture.ok_or_else(|| {
                MediaError::EncoderInitFailed("CreateTexture2D returned None".into())
            })
        };
        let converted = create(&desc)?;
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        let staging = create(&desc)?;
        self.textures = Some((converted, staging));
        Ok(())
    }

    fn ensure_video_processor(&mut self, config: &EncoderConfig) -> Result<(), MediaError> {
        if self.video_processor.is_some() {
            return Ok(());
        }
        let device = self
            .device
            .as_ref()
            .ok_or(MediaError::EncoderNotInitialized)?;
        let context = self
            .context
            .as_ref()
            .ok_or(MediaError::EncoderNotInitialized)?;
        let video_device: ID3D11VideoDevice = device.cast().map_err(|e| {
            MediaError::EncodeError(format!(
                "Cast ID3D11Device to ID3D11VideoDevice failed: {e}"
            ))
        })?;
        let video_context: ID3D11VideoContext = context.cast().map_err(|e| {
            MediaError::EncodeError(format!(
                "Cast ID3D11DeviceContext to ID3D11VideoContext failed: {e}"
            ))
        })?;
        let desc = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
            InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
            InputFrameRate: DXGI_RATIONAL {
                Numerator: config.fps.max(1),
                Denominator: 1,
            },
            InputWidth: config.width,
            InputHeight: config.height,
            OutputFrameRate: DXGI_RATIONAL {
                Numerator: config.fps.max(1),
                Denominator: 1,
            },
            OutputWidth: even(config.width),
            OutputHeight: even(config.height),
            Usage: D3D11_VIDEO_USAGE_PLAYBACK_NORMAL,
        };
        let enumerator =
            unsafe { video_device.CreateVideoProcessorEnumerator(&desc) }.map_err(|e| {
                MediaError::EncodeError(format!("CreateVideoProcessorEnumerator failed: {e}"))
            })?;
        let processor = unsafe { video_device.CreateVideoProcessor(&enumerator, 0) }
            .map_err(|e| MediaError::EncodeError(format!("CreateVideoProcessor failed: {e}")))?;
        // Always Rec. 709 limited, whatever was requested: this encoder does
        // not write the requested colour description yet (Phase 3). Measured
        // on AMF (RX 6600 XT): its H.264 stream decodes as BT.709 limited, so
        // converting to anything else shows wrong colours.
        let colorspace = crate::colorspace::from_client_config(
            crate::types::DEFAULT_ENCODER_CSC_MODE,
            0,
            false,
        );
        super::set_video_processor_colorspace(&video_context, &processor, &colorspace);
        self.video_device = Some(video_device);
        self.video_context = Some(video_context);
        self.video_enumerator = Some(enumerator);
        self.video_processor = Some(processor);
        Ok(())
    }

    fn convert_bgra_to_nv12(
        &mut self,
        src_texture: *mut c_void,
        src_index: u32,
        dst_texture: &ID3D11Texture2D,
    ) -> Result<(), MediaError> {
        let config = self
            .config
            .clone()
            .ok_or(MediaError::EncoderNotInitialized)?;
        self.ensure_video_processor(&config)?;

        let src = unsafe { ManuallyDrop::new(ID3D11Texture2D::from_raw(src_texture)) };
        let video_device = self.video_device.as_ref().unwrap();
        let video_context = self.video_context.as_ref().unwrap();
        let processor = self.video_processor.as_ref().unwrap();
        let enumerator = self.video_enumerator.as_ref().unwrap();

        let input_desc = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
            FourCC: 0,
            ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
            Anonymous: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0 {
                Texture2D: D3D11_TEX2D_VPIV {
                    MipSlice: 0,
                    ArraySlice: src_index,
                },
            },
        };
        let output_desc = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
            ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
            Anonymous: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0 {
                Texture2D: D3D11_TEX2D_VPOV { MipSlice: 0 },
            },
        };

        let in_res: ID3D11Resource = (*src).cast().map_err(|e| {
            MediaError::EncodeError(format!("Cast source texture to ID3D11Resource failed: {e}"))
        })?;
        let out_res: ID3D11Resource = dst_texture.cast().map_err(|e| {
            MediaError::EncodeError(format!(
                "Cast destination texture to ID3D11Resource failed: {e}"
            ))
        })?;

        let mut input_view = None;
        unsafe {
            video_device
                .CreateVideoProcessorInputView(
                    &in_res,
                    enumerator,
                    &input_desc,
                    Some(&mut input_view),
                )
                .map_err(|e| {
                    MediaError::EncodeError(format!("CreateVideoProcessorInputView failed: {e}"))
                })?;
        }
        let mut output_view = None;
        unsafe {
            video_device
                .CreateVideoProcessorOutputView(
                    &out_res,
                    enumerator,
                    &output_desc,
                    Some(&mut output_view),
                )
                .map_err(|e| {
                    MediaError::EncodeError(format!("CreateVideoProcessorOutputView failed: {e}"))
                })?;
        }

        let input_view = input_view
            .ok_or_else(|| MediaError::EncodeError("VideoProcessor input view was None".into()))?;
        let output_view = output_view
            .ok_or_else(|| MediaError::EncodeError("VideoProcessor output view was None".into()))?;
        let mut stream = D3D11_VIDEO_PROCESSOR_STREAM::default();
        stream.Enable = true.into();
        stream.pInputSurface = ManuallyDrop::new(Some(input_view));
        let streams = [stream];
        let blt = unsafe {
            video_context.VideoProcessorBlt(
                processor,
                &output_view,
                self.frame_count as u32,
                &streams,
            )
        };
        // The stream holds its view in a `ManuallyDrop`: released by hand.
        let [stream] = streams;
        drop(ManuallyDrop::into_inner(stream.pInputSurface));
        blt.map_err(|e| MediaError::EncodeError(format!("VideoProcessorBlt failed: {e}")))
    }

    /// Converts the captured texture and reads it back into surface `index`.
    fn fill_surface(
        &mut self,
        index: usize,
        src_texture: *mut c_void,
        src_index: u32,
    ) -> Result<(), MediaError> {
        let (converted, staging) = self
            .textures
            .clone()
            .ok_or(MediaError::EncoderNotInitialized)?;
        self.convert_bgra_to_nv12(src_texture, src_index, &converted)?;

        let context = self
            .context
            .as_ref()
            .ok_or(MediaError::EncoderNotInitialized)?;
        let config = self
            .config
            .as_ref()
            .ok_or(MediaError::EncoderNotInitialized)?;
        let (width, height) = (even(config.width) as usize, even(config.height) as usize);
        let surface = &mut self.surfaces[index];
        let pitch = surface.header.info.width as usize;
        let rows = surface.header.info.height as usize;

        // Safety: both textures have the same description. While mapped, an
        // NV12 texture is `height` rows of luma and `height / 2` of chroma,
        // `RowPitch` bytes apart.
        unsafe {
            context.CopyResource(&staging, &converted);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                .map_err(|e| MediaError::EncodeError(format!("Map(NV12) failed: {e}")))?;
            copy_nv12(
                mapped.pData as *const u8,
                mapped.RowPitch as usize,
                width,
                height,
                surface.bytes(),
                pitch,
                rows,
            );
            context.Unmap(&staging, 0);
        }
        Ok(())
    }

    fn encode_surface(
        &mut self,
        index: usize,
        pts_us: u64,
    ) -> Result<Vec<EncodedVideoFrame>, MediaError> {
        let session = self.session;
        // 90 kHz, as oneVPL counts.
        self.surfaces[index].header.data.time_stamp = pts_us.saturating_mul(9) / 100;
        let surface: *mut MfxFrameSurface1 = &mut *self.surfaces[index].header;

        // Safety: plain C structs, where all zeros means "not specified".
        let mut ctrl: MfxEncodeCtrl = unsafe { std::mem::zeroed() };
        let ctrl_ptr = if self.force_keyframe {
            ctrl.frame_type = MFX_FRAMETYPE_IDR | MFX_FRAMETYPE_I | MFX_FRAMETYPE_REF;
            &mut ctrl as *mut MfxEncodeCtrl
        } else {
            ptr::null_mut()
        };
        let mut bs: MfxBitstream = unsafe { std::mem::zeroed() };
        bs.data = self.bitstream.as_mut_ptr();
        bs.max_length = self.bitstream.len() as u32;

        let mut sync_point: MfxSyncPoint = ptr::null_mut();
        let mut busy = 0;
        let status = loop {
            // Safety: the surface and its memory are on the heap and stay;
            // `bs` and its buffer live until the operation is synchronised or
            // the encoder is closed below.
            let status = unsafe {
                (self.api.encode_frame)(session, ctrl_ptr, surface, &mut bs, &mut sync_point)
            };
            if status == MFX_WRN_DEVICE_BUSY && busy < BUSY_RETRIES {
                busy += 1;
                std::thread::sleep(Duration::from_millis(1));
                continue;
            }
            if status == MFX_ERR_NOT_ENOUGH_BUFFER && bs.max_length < 64 << 20 {
                // Nothing was queued: the buffer may move.
                let size = self.bitstream.len() * 2;
                self.bitstream.resize(size, 0);
                bs.data = self.bitstream.as_mut_ptr();
                bs.max_length = size as u32;
                continue;
            }
            break status;
        };

        if status == MFX_ERR_MORE_DATA {
            return Ok(vec![]);
        }
        if status < MFX_ERR_NONE || sync_point.is_null() {
            return Err(MediaError::EncodeError(format!(
                "MFXVideoENCODE_EncodeFrameAsync failed: {status}"
            )));
        }

        // Safety: the sync point came from this session.
        let status = unsafe { (self.api.sync)(session, sync_point, SYNC_TIMEOUT_MS) };
        if status != MFX_ERR_NONE {
            // The encoder may still write to `bs`: close it before leaving.
            self.shutdown();
            return Err(MediaError::EncodeError(format!(
                "MFXVideoCORE_SyncOperation failed: {status}"
            )));
        }

        let start = bs.data_offset as usize;
        let Some(data) = self.bitstream.get(start..start + bs.data_length as usize) else {
            return Err(MediaError::EncodeError(
                "the encoder reported more data than its buffer holds".into(),
            ));
        };
        if data.is_empty() {
            return Ok(vec![]);
        }
        let is_key = bs.frame_type & (MFX_FRAMETYPE_IDR | MFX_FRAMETYPE_I) != 0;

        Ok(vec![EncodedVideoFrame {
            data: data.to_vec(),
            frame_type: if is_key {
                FrameType::Key
            } else {
                FrameType::Inter
            },
            pts: pts_us,
            duration: self
                .config
                .as_ref()
                .map(|c| if c.fps > 0 { 1_000_000 / c.fps as u64 } else { 0 })
                .unwrap_or(0),
            codec: self.codec,
        }])
    }

    /// Encodes the black picture the surfaces start with and looks at what
    /// comes out.
    fn self_check(&mut self) -> Result<(), MediaError> {
        self.force_keyframe = true;
        let frames = self.encode_surface(0, 0)?;
        let good = frames.first().is_some_and(|frame| {
            frame.frame_type == FrameType::Key
                && (self.codec == VideoCodec::AV1 || starts_with_start_code(&frame.data))
        });
        if good {
            Ok(())
        } else {
            Err(MediaError::EncoderInitFailed(
                "the first picture did not come out as a key frame".into(),
            ))
        }
    }

    fn open(&mut self, config: &EncoderConfig) -> Result<(), MediaError> {
        let device_ptr = config
            .d3d11_device
            .ok_or_else(|| MediaError::EncoderInitFailed("D3D11 device not available".into()))?;
        let context_ptr = config
            .d3d11_context
            .ok_or_else(|| MediaError::EncoderInitFailed("D3D11 context not available".into()))?;
        // Safety: the capture's live device and context; cloning adds a
        // reference of our own.
        unsafe {
            let borrowed_device =
                ManuallyDrop::new(ID3D11Device::from_raw(device_ptr as *mut c_void));
            let borrowed_context =
                ManuallyDrop::new(ID3D11DeviceContext::from_raw(context_ptr as *mut c_void));
            self.device = Some((*borrowed_device).clone());
            self.context = Some((*borrowed_context).clone());
        }

        self.codec = config.codec;
        self.config = Some(config.clone());
        self.init_session()?;
        self.init_encoder(config)?;
        self.create_textures(even(config.width), even(config.height))?;
        self.ensure_video_processor(config)?;
        self.self_check()
    }
}

impl VideoEncoder for WindowsQsvEncoder {
    fn initialize(&mut self, config: &EncoderConfig) -> Result<(), MediaError> {
        self.shutdown();
        // 4:4:4 and 10 bits are other surface formats.
        if config.yuv444 {
            return Err(MediaError::EncoderInitFailed(
                "native Windows QSV encodes 4:2:0 only".into(),
            ));
        }
        if let Err(e) = self.open(config) {
            self.shutdown();
            return Err(e);
        }
        self.initialized = true;
        self.force_keyframe = true;
        self.frame_count = 0;

        log::info!(
            "Native Windows QSV initialized: {}x{} @{}fps {}kbps codec={:?}",
            config.width,
            config.height,
            config.fps,
            config.bitrate_kbps,
            self.codec,
        );
        Ok(())
    }

    fn encode(
        &mut self,
        buffer: &GpuBuffer,
        pts_us: u64,
    ) -> Result<Vec<EncodedVideoFrame>, MediaError> {
        if !self.initialized {
            return Err(MediaError::EncoderNotInitialized);
        }
        let (src_texture, src_index) = match buffer {
            GpuBuffer::D3D11Texture {
                texture,
                array_index,
            } => (*texture, *array_index),
            _ => {
                return Err(MediaError::EncodeError(
                    "native Windows QSV requires GpuBuffer::D3D11Texture".into(),
                ))
            }
        };

        let index = self
            .surfaces
            .iter()
            .position(|surface| !surface.locked())
            .ok_or_else(|| MediaError::EncodeError("the encoder holds every surface".into()))?;
        self.fill_surface(index, src_texture, src_index)?;

        let frames = self.encode_surface(index, pts_us)?;
        self.frame_count += 1;
        // Kept for the next picture until a frame came out.
        if !frames.is_empty() {
            self.force_keyframe = false;
        }
        Ok(frames)
    }

    fn request_keyframe(&mut self) {
        self.force_keyframe = true;
    }

    fn set_bitrate(&mut self, bitrate_kbps: u32) -> Result<(), MediaError> {
        let mut config = match &self.config {
            Some(config) if self.initialized => config.clone(),
            _ => return Err(MediaError::EncoderNotInitialized),
        };
        if config.bitrate_kbps == bitrate_kbps {
            return Ok(());
        }
        config.bitrate_kbps = bitrate_kbps;
        self.reconfigure(config)?;
        log::debug!("Native QSV bitrate set to {bitrate_kbps}kbps");
        Ok(())
    }

    fn set_fps(&mut self, fps: u32) -> Result<(), MediaError> {
        let mut config = match &self.config {
            Some(config) if self.initialized => config.clone(),
            _ => return Err(MediaError::EncoderNotInitialized),
        };
        let fps = fps.max(1);
        if config.fps == fps {
            return Ok(());
        }
        config.fps = fps;
        self.reconfigure(config)?;
        log::debug!("Native QSV target FPS updated to {}", fps);
        Ok(())
    }

    fn encoder_info(&self) -> EncoderInfo {
        self.info.clone()
    }

    fn flush(&mut self) -> Result<Vec<EncodedVideoFrame>, MediaError> {
        Ok(vec![])
    }

    fn shutdown(&mut self) {
        // Safety: closed in the order they were made, each once. The surfaces
        // and buffers are let go only after the encoder is closed.
        unsafe {
            if !self.session.is_null() {
                (self.api.encode_close)(self.session);
                (self.api.close)(self.session);
                self.session = ptr::null_mut();
            }
            if !self.loader.is_null() {
                (self.api.unload)(self.loader);
                self.loader = ptr::null_mut();
            }
        }
        self.surfaces.clear();
        self.av1 = None;
        self.textures = None;
        self.video_processor = None;
        self.video_enumerator = None;
        self.video_context = None;
        self.video_device = None;
        self.context = None;
        self.device = None;
        self.initialized = false;
    }
}

impl Drop for WindowsQsvEncoder {
    fn drop(&mut self) {
        self.shutdown();
    }
}
