use crate::common::include::guiddef::GUID;
use crate::image::sys::strcodec::{create_ws_file_owned, ws_from_file, WsFileMode};
use crate::image::sys::windowsmediaphoto::{
    tagCWMIStrCodecParam, tagCWMTranscodingParam, AlphaMode, Orientation, WMPStream,
};
use crate::jxrgluelib::jxrglue::{
    pixel_format_lookup, pk_codec_factory_create_decoder_from_file, tagPKImageDecode,
    tagPKPixelInfo, tagPKRect, BitDepth as JxrBitDepth, ColorFormat as JxrColorFormat,
    GUID_PKPixelFormatDontCare, PixelFormatFlags, PixelFormatInterpretation as JxrInterpretation,
    LOOKUP_FORWARD,
};
use crate::jxrgluelib::jxrglue_jxr::{
    pk_image_decode_create_wmp_owned, pk_image_encode_create_wmp_owned,
};
use crate::WmpError;
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::path::Path;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Codec(WmpError),
    Io(std::io::Error),
    InvalidPixelFormat,
    InvalidDimensions,
    InvalidStride,
    BufferTooSmall,
    SizeOverflow,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Codec(err) => write!(f, "JPEG-XR codec error: {err}"),
            Error::Io(err) => write!(f, "I/O error: {err}"),
            Error::InvalidPixelFormat => f.write_str("invalid JPEG-XR pixel format"),
            Error::InvalidDimensions => f.write_str("invalid image dimensions"),
            Error::InvalidStride => f.write_str("invalid image stride"),
            Error::BufferTooSmall => f.write_str("pixel buffer is too small"),
            Error::SizeOverflow => f.write_str("image size overflows addressable memory"),
        }
    }
}

impl std::error::Error for Error {}

impl From<WmpError> for Error {
    fn from(value: WmpError) -> Self {
        Error::Codec(value)
    }
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Error::Io(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelFormat {
    guid: GUID,
    bits_per_pixel: usize,
    channel_count: u8,
    bits_per_sample: u8,
    sample_count: u8,
    sample_format: SampleFormat,
    bit_depth: BitDepth,
    color_format: ColorFormat,
    interpretation: PixelInterpretation,
    channel_order: ChannelOrder,
    has_alpha: bool,
    premultiplied_alpha: bool,
}

impl PixelFormat {
    pub fn bits_per_pixel(self) -> usize {
        self.bits_per_pixel
    }

    pub fn bytes_per_pixel(self) -> usize {
        self.bits_per_pixel.div_ceil(8)
    }

    /// Bytes per packed row. YUV 4:2:0 stores two image rows per packed row.
    pub fn minimum_stride(self, width: u32) -> Result<usize> {
        checked_stride(width, self)
    }

    fn packed_rows(self, height: u32) -> u32 {
        if self.color_format == ColorFormat::Yuv420 {
            height.div_ceil(2)
        } else {
            height
        }
    }

    pub fn channel_count(self) -> u8 {
        self.channel_count
    }

    pub fn bits_per_sample(self) -> u8 {
        self.bits_per_sample
    }

    pub fn sample_count(self) -> u8 {
        self.sample_count
    }

    pub fn sample_format(self) -> SampleFormat {
        self.sample_format
    }

    pub fn bit_depth(self) -> BitDepth {
        self.bit_depth
    }

    pub fn color_format(self) -> ColorFormat {
        self.color_format
    }

    pub fn interpretation(self) -> PixelInterpretation {
        self.interpretation
    }

    pub fn channel_order(self) -> ChannelOrder {
        self.channel_order
    }

    pub fn has_alpha(self) -> bool {
        self.has_alpha
    }

    pub fn premultiplied_alpha(self) -> bool {
        self.premultiplied_alpha
    }

    pub fn is_bgr_order(self) -> bool {
        self.channel_order == ChannelOrder::Bgr
    }

    fn from_guid(guid: GUID) -> Result<Self> {
        let mut info = tagPKPixelInfo {
            pGUIDPixFmt: Some(guid),
            cChannel: 0,
            cfColorFormat: JxrColorFormat::YOnly,
            bdBitDepth: JxrBitDepth::One,
            cbitUnit: 0,
            grBit: PixelFormatFlags::NONE,
            uInterpretation: JxrInterpretation::WhiteIsZero,
            uSamplePerPixel: 0,
            uBitsPerSample: 0,
            uSampleFormat: 0,
        };
        unsafe {
            pixel_format_lookup(&mut info, LOOKUP_FORWARD)?;
        }
        if info.pGUIDPixFmt == Some(GUID_PKPixelFormatDontCare) || info.cbitUnit == 0 {
            return Err(Error::InvalidPixelFormat);
        }
        Ok(Self {
            guid,
            bits_per_pixel: match info.cfColorFormat {
                JxrColorFormat::Yuv420 => 12,
                JxrColorFormat::Yuv422 => 16,
                _ => info.cbitUnit as usize,
            },
            channel_count: info
                .cChannel
                .try_into()
                .map_err(|_| Error::InvalidPixelFormat)?,
            bits_per_sample: info
                .uBitsPerSample
                .try_into()
                .map_err(|_| Error::InvalidPixelFormat)?,
            sample_count: info
                .uSamplePerPixel
                .try_into()
                .map_err(|_| Error::InvalidPixelFormat)?,
            sample_format: SampleFormat::from_jxr(info.uSampleFormat),
            bit_depth: BitDepth::from_jxr(info.bdBitDepth),
            color_format: ColorFormat::from_jxr(info.cfColorFormat),
            interpretation: PixelInterpretation::from_jxr(info.uInterpretation),
            channel_order: if (info.grBit & PixelFormatFlags::BGR) == PixelFormatFlags::BGR {
                ChannelOrder::Bgr
            } else if info.uInterpretation == JxrInterpretation::Rgb {
                ChannelOrder::Rgb
            } else {
                ChannelOrder::Unspecified
            },
            has_alpha: (info.grBit & PixelFormatFlags::HAS_ALPHA) == PixelFormatFlags::HAS_ALPHA,
            premultiplied_alpha: (info.grBit & PixelFormatFlags::PRE_MULTIPLIED)
                == PixelFormatFlags::PRE_MULTIPLIED,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelOrder {
    Unspecified,
    Rgb,
    Bgr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorFormat {
    Luma,
    Yuv420,
    Yuv422,
    Yuv444,
    Cmyk,
    NComponent,
    Rgb,
    Rgbe,
    Other,
}

impl ColorFormat {
    fn from_jxr(value: JxrColorFormat) -> Self {
        match value {
            JxrColorFormat::YOnly => Self::Luma,
            JxrColorFormat::Yuv420 => Self::Yuv420,
            JxrColorFormat::Yuv422 => Self::Yuv422,
            JxrColorFormat::Yuv444 => Self::Yuv444,
            JxrColorFormat::Cmyk => Self::Cmyk,
            JxrColorFormat::NComponent => Self::NComponent,
            JxrColorFormat::Rgb => Self::Rgb,
            JxrColorFormat::Rgbe => Self::Rgbe,
            JxrColorFormat::Max => Self::Other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitDepth {
    One,
    Eight,
    Sixteen,
    SignedSixteen,
    HalfFloat,
    ThirtyTwo,
    SignedThirtyTwo,
    Float,
    Five,
    Ten,
    FiveSixFive,
    Other,
}

impl BitDepth {
    fn from_jxr(value: JxrBitDepth) -> Self {
        match value {
            JxrBitDepth::One | JxrBitDepth::OneAlt => Self::One,
            JxrBitDepth::Eight => Self::Eight,
            JxrBitDepth::Sixteen => Self::Sixteen,
            JxrBitDepth::SixteenS => Self::SignedSixteen,
            JxrBitDepth::SixteenF => Self::HalfFloat,
            JxrBitDepth::ThirtyTwo => Self::ThirtyTwo,
            JxrBitDepth::ThirtyTwoS => Self::SignedThirtyTwo,
            JxrBitDepth::ThirtyTwoF => Self::Float,
            JxrBitDepth::Five => Self::Five,
            JxrBitDepth::Ten => Self::Ten,
            JxrBitDepth::FiveSixFive => Self::FiveSixFive,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelInterpretation {
    WhiteIsZero,
    BlackIsZero,
    Rgb,
    Cmyk,
    NChannel,
    Rgbe,
    Other,
}

impl PixelInterpretation {
    fn from_jxr(value: JxrInterpretation) -> Self {
        match value {
            JxrInterpretation::WhiteIsZero => Self::WhiteIsZero,
            JxrInterpretation::BlackIsZero => Self::BlackIsZero,
            JxrInterpretation::Rgb => Self::Rgb,
            JxrInterpretation::Cmyk => Self::Cmyk,
            JxrInterpretation::NChannel => Self::NChannel,
            JxrInterpretation::Rgbe => Self::Rgbe,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleFormat {
    Unspecified,
    UnsignedInteger,
    FixedPoint,
    FloatingPoint,
    Other(u32),
}

impl SampleFormat {
    fn from_jxr(value: u32) -> Self {
        match value {
            0 => Self::Unspecified,
            1 => Self::UnsignedInteger,
            2 => Self::FixedPoint,
            3 => Self::FloatingPoint,
            other => Self::Other(other),
        }
    }
}

#[derive(Debug, Clone)]
pub struct DecodedImage {
    width: u32,
    height: u32,
    pixel_format: PixelFormat,
    stride: usize,
    pixels: Vec<u8>,
}

impl DecodedImage {
    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn pixel_format(&self) -> PixelFormat {
        self.pixel_format
    }

    pub fn stride(&self) -> usize {
        self.stride
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn into_pixels(self) -> Vec<u8> {
        self.pixels
    }
}

pub struct Decoder {
    decoder: Box<tagPKImageDecode>,
}

impl Decoder {
    /// Copies the input to an anonymous seekable file for the codec.
    pub fn from_slice(data: &[u8]) -> Result<Self> {
        Self::from_reader(data)
    }

    pub fn dimensions(&mut self) -> Result<(u32, u32)> {
        let mut width = 0;
        let mut height = 0;
        unsafe {
            let get_size = self.decoder.GetSize.ok_or(WmpError::AbstractMethod)?;
            get_size(&mut *self.decoder, Some(&mut width), Some(&mut height))?;
        }
        if width <= 0 || height <= 0 {
            return Err(Error::InvalidDimensions);
        }
        Ok((width as u32, height as u32))
    }

    // T.832 A.7.23–24 specify container dimensions before display orientation.
    fn stored_dimensions(&self) -> Result<(u32, u32)> {
        let (width, height) = (self.decoder.uWidth, self.decoder.uHeight);
        if width == 0 || height == 0 || width > i32::MAX as u32 || height > i32::MAX as u32 {
            return Err(Error::InvalidDimensions);
        }
        Ok((width, height))
    }

    pub fn pixel_format(&mut self) -> Result<PixelFormat> {
        let mut guid = GUID_PKPixelFormatDontCare;
        unsafe {
            let get_pixel_format = self
                .decoder
                .GetPixelFormat
                .ok_or(WmpError::AbstractMethod)?;
            get_pixel_format(&mut *self.decoder, Some(&mut guid))?;
        }
        PixelFormat::from_guid(guid)
    }

    pub fn decode(&mut self) -> Result<DecodedImage> {
        let (width, height) = self.dimensions()?;
        let pixel_format = self.pixel_format()?;
        let stride = checked_stride(width, pixel_format)?;
        let len = checked_len(stride, pixel_format.packed_rows(height))?;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(len)
            .map_err(|_| WmpError::OutOfMemory)?;
        pixels.resize(len, 0);
        self.decode_into(&mut pixels, stride)?;
        Ok(DecodedImage {
            width,
            height,
            pixel_format,
            stride,
            pixels,
        })
    }

    pub fn decode_into(&mut self, pixels: &mut [u8], stride: usize) -> Result<()> {
        let (width, height) = self.dimensions()?;
        let pixel_format = self.pixel_format()?;
        validate_pixel_buffer(width, height, pixel_format, pixels.len(), stride)?;
        let rect = tagPKRect {
            X: 0,
            Y: 0,
            Width: width as i32,
            Height: height as i32,
        };
        let copy = self.decoder.Copy.ok_or(WmpError::AbstractMethod)?;
        // The codec writes typed samples and converts byte strides to sample
        // offsets. A byte slice can start or advance by a partial sample.
        let alignment = match pixel_format.bit_depth() {
            BitDepth::Sixteen
            | BitDepth::SignedSixteen
            | BitDepth::HalfFloat
            | BitDepth::Five
            | BitDepth::FiveSixFive => 2,
            BitDepth::ThirtyTwo | BitDepth::SignedThirtyTwo | BitDepth::Float | BitDepth::Ten => 4,
            _ => 1,
        };
        if pixels.as_ptr().align_offset(alignment) == 0 && stride % alignment == 0 {
            unsafe { copy(&mut *self.decoder, Some(&rect), pixels, stride as u32)? };
            return Ok(());
        }

        let row_bytes = checked_stride(width, pixel_format)?;
        let len = checked_len(row_bytes, pixel_format.packed_rows(height))?;
        let capacity = len
            .checked_add(alignment - 1)
            .filter(|&n| n <= isize::MAX as usize)
            .ok_or(Error::SizeOverflow)?;
        let mut storage = Vec::<u8>::new();
        storage
            .try_reserve_exact(capacity)
            .map_err(|_| WmpError::OutOfMemory)?;
        storage.resize(capacity, 0);
        let start = storage.as_ptr().align_offset(alignment);
        let aligned = &mut storage[start..start + len];
        unsafe { copy(&mut *self.decoder, Some(&rect), aligned, row_bytes as u32)? };
        for (dst, src) in pixels
            .chunks_exact_mut(stride)
            .zip(aligned.chunks_exact(row_bytes))
        {
            dst[..row_bytes].copy_from_slice(src);
        }
        Ok(())
    }
    /// Opens a file-backed decoder.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let decoder = create_decoder_from_path(path.as_ref())?;
        Ok(Self { decoder })
    }

    /// Spools the input to an anonymous file without buffering it all in memory.
    pub fn from_reader(mut reader: impl Read) -> Result<Self> {
        let mut file = tempfile::tempfile()?;
        std::io::copy(&mut reader, &mut file)?;
        file.rewind()?;
        let mut stream = ws_from_file(file);
        unsafe {
            let mut decoder = pk_image_decode_create_wmp_owned();
            let initialize = decoder.Initialize.ok_or(WmpError::AbstractMethod)?;
            initialize(&mut decoder, &mut stream)?;
            decoder.retain_stream(stream);
            Ok(Self { decoder })
        }
    }

    /// Consumes the buffer and copies its contents to the seekable backing file.
    pub fn from_bytes(input: Vec<u8>) -> Result<Self> {
        Self::from_slice(&input)
    }
}

pub struct Encoder {
    options: EncoderOptions,
}

#[derive(Debug, Clone)]
pub struct EncoderOptions {
    pub color_format: EncoderColorFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncoderColorFormat {
    Yuv444,
}

impl Default for EncoderOptions {
    fn default() -> Self {
        Self {
            color_format: EncoderColorFormat::Yuv444,
        }
    }
}

impl Default for Encoder {
    fn default() -> Self {
        Self::new()
    }
}

impl Encoder {
    pub fn new() -> Self {
        Self {
            options: EncoderOptions::default(),
        }
    }

    pub fn with_options(options: EncoderOptions) -> Self {
        Self { options }
    }

    pub fn encode_image_to_path(&self, image: &DecodedImage, path: impl AsRef<Path>) -> Result<()> {
        self.encode_pixels_to_path(
            image.width,
            image.height,
            image.pixel_format,
            image.pixels(),
            image.stride,
            path,
        )
    }

    pub fn encode_image_to_writer(&self, image: &DecodedImage, writer: impl Write) -> Result<()> {
        self.encode_pixels_to_writer(
            image.width,
            image.height,
            image.pixel_format,
            image.pixels(),
            image.stride,
            writer,
        )
    }

    pub fn encode_image_to_vec(&self, image: &DecodedImage) -> Result<Vec<u8>> {
        let mut output = Vec::new();
        self.encode_image_to_writer(image, &mut output)?;
        Ok(output)
    }

    pub fn encode_pixels_to_writer(
        &self,
        width: u32,
        height: u32,
        pixel_format: PixelFormat,
        pixels: &[u8],
        stride: usize,
        writer: impl Write,
    ) -> Result<()> {
        validate_pixel_buffer(width, height, pixel_format, pixels.len(), stride)?;
        write_via_tempfile(writer, |stream| {
            self.encode_pixels(width, height, pixel_format, pixels, stride, stream)
        })
    }

    pub fn encode_pixels_to_path(
        &self,
        width: u32,
        height: u32,
        pixel_format: PixelFormat,
        pixels: &[u8],
        stride: usize,
        path: impl AsRef<Path>,
    ) -> Result<()> {
        validate_pixel_buffer(width, height, pixel_format, pixels.len(), stride)?;
        let mut stream =
            unsafe { create_ws_file_owned(path.as_ref(), WsFileMode::ReadWriteTruncate)? };
        self.encode_pixels(width, height, pixel_format, pixels, stride, &mut stream)
    }

    fn encode_pixels(
        &self,
        width: u32,
        height: u32,
        pixel_format: PixelFormat,
        pixels: &[u8],
        stride: usize,
        stream: &mut WMPStream,
    ) -> Result<()> {
        unsafe {
            let mut encoder = pk_image_encode_create_wmp_owned();
            let params = tagCWMIStrCodecParam {
                uAlphaMode: if pixel_format.has_alpha() {
                    AlphaMode::Planar as u8
                } else {
                    AlphaMode::None as u8
                },
                cfColorFormat: match self.options.color_format {
                    EncoderColorFormat::Yuv444
                        if pixel_format.color_format() == ColorFormat::Cmyk =>
                    {
                        JxrColorFormat::Cmyk
                    }
                    EncoderColorFormat::Yuv444 => JxrColorFormat::Yuv444,
                },
                ..tagCWMIStrCodecParam::default()
            };
            let initialize = encoder.Initialize.ok_or(WmpError::AbstractMethod)?;
            initialize(
                &mut *encoder,
                stream,
                Some(&params),
                std::mem::size_of::<tagCWMIStrCodecParam>(),
            )?;
            let set_pixel_format = encoder.SetPixelFormat.ok_or(WmpError::AbstractMethod)?;
            set_pixel_format(&mut *encoder, pixel_format.guid)?;
            let set_size = encoder.SetSize.ok_or(WmpError::AbstractMethod)?;
            set_size(&mut *encoder, width as i32, height as i32)?;
            let write_pixels = encoder.WritePixels.ok_or(WmpError::AbstractMethod)?;
            write_pixels(&mut *encoder, height, pixels, stride as u32)?;
        }
        Ok(())
    }
}

pub fn decode_file(path: impl AsRef<Path>) -> Result<DecodedImage> {
    Decoder::open(path)?.decode()
}

pub fn decode_reader(reader: impl Read) -> Result<DecodedImage> {
    Decoder::from_reader(reader)?.decode()
}

/// Decodes a JPEG-XR buffer using a seekable backing file.
pub fn decode_bytes(data: &[u8]) -> Result<DecodedImage> {
    Decoder::from_slice(data)?.decode()
}

pub fn encode_to_writer(image: &DecodedImage, writer: impl Write) -> Result<()> {
    Encoder::new().encode_image_to_writer(image, writer)
}

pub fn encode_to_vec(image: &DecodedImage) -> Result<Vec<u8>> {
    Encoder::new().encode_image_to_vec(image)
}

pub fn encode_to_path(image: &DecodedImage, path: impl AsRef<Path>) -> Result<()> {
    Encoder::new().encode_image_to_path(image, path)
}

pub fn transcode_file_to_path(input: impl AsRef<Path>, output: impl AsRef<Path>) -> Result<()> {
    let mut decoder = Decoder::from_reader(File::open(input)?)?;
    let dimensions = decoder.stored_dimensions()?;
    let mut stream =
        unsafe { create_ws_file_owned(output.as_ref(), WsFileMode::ReadWriteTruncate)? };
    transcode_decoder(&mut decoder, dimensions, &mut stream)
}

pub fn transcode_reader_to_writer(reader: impl Read, writer: impl Write) -> Result<()> {
    let mut decoder = Decoder::from_reader(reader)?;
    transcode_decoder_to_writer(&mut decoder, writer)
}

pub fn transcode_bytes_to_vec(data: &[u8]) -> Result<Vec<u8>> {
    let mut decoder = Decoder::from_slice(data)?;
    let mut output = Vec::new();
    transcode_decoder_to_writer(&mut decoder, &mut output)?;
    Ok(output)
}

fn write_via_tempfile(
    mut writer: impl Write,
    encode: impl FnOnce(&mut WMPStream) -> Result<()>,
) -> Result<()> {
    let mut stream = ws_from_file(tempfile::tempfile()?);
    encode(&mut stream)?;
    let file = stream.state.file.file.as_mut().ok_or(WmpError::FileIO)?;
    file.rewind()?;
    std::io::copy(file, &mut writer)?;
    // An owned buffered writer may defer the first write until it is flushed.
    writer.flush()?;
    Ok(())
}

fn transcode_decoder_to_writer(decoder: &mut Decoder, writer: impl Write) -> Result<()> {
    let dimensions = decoder.stored_dimensions()?;
    write_via_tempfile(writer, |stream| {
        transcode_decoder(decoder, dimensions, stream)
    })
}

fn transcode_decoder(
    decoder: &mut Decoder,
    (width, height): (u32, u32),
    stream: &mut WMPStream,
) -> Result<()> {
    unsafe {
        let mut encoder = pk_image_encode_create_wmp_owned();
        let params = tagCWMIStrCodecParam {
            uAlphaMode: decoder.decoder.WMP.wmiSCP.uAlphaMode,
            ..Default::default()
        };
        let initialize = encoder.Initialize.ok_or(WmpError::AbstractMethod)?;
        initialize(
            &mut *encoder,
            stream,
            Some(&params),
            std::mem::size_of::<tagCWMIStrCodecParam>(),
        )?;

        let set_description = encoder
            .SetDescriptiveMetadata
            .ok_or(WmpError::AbstractMethod)?;
        set_description(&mut encoder, Some(&decoder.decoder.WMP.sDescMetadata))?;

        // Preserve the display transform on the container. The full-frame
        // transcode works in stored coordinates and needs no coefficient rotation.
        encoder.WMP.oOrientation = decoder.decoder.WMP.wmiI.oOrientation;
        let mut transcode = tagCWMTranscodingParam {
            cLeftX: 0,
            cWidth: width as usize,
            cTopY: 0,
            cHeight: height as usize,
            bfBitstreamFormat: decoder.decoder.WMP.wmiSCP.bfBitstreamFormat,
            uAlphaMode: decoder.decoder.WMP.wmiSCP.uAlphaMode,
            sbSubband: decoder.decoder.WMP.wmiSCP.sbSubband,
            oOrientation: Orientation::None,
            bIgnoreOverlap: decoder.decoder.WMP.bIgnoreOverlap,
        };
        let transcode_fn = encoder.Transcode.ok_or(WmpError::AbstractMethod)?;
        transcode_fn(&mut *encoder, &mut *decoder.decoder, &mut transcode)?;
    }
    Ok(())
}

fn create_decoder_from_path(path: &Path) -> Result<Box<tagPKImageDecode>> {
    unsafe { pk_codec_factory_create_decoder_from_file(Some(path)).map_err(Error::from) }
}

fn checked_stride(width: u32, pixel_format: PixelFormat) -> Result<usize> {
    let width = width as usize;
    let stride = match pixel_format.color_format {
        ColorFormat::Yuv420 => width.div_ceil(2).checked_mul(6),
        ColorFormat::Yuv422 => width.div_ceil(2).checked_mul(4),
        _ => width
            .checked_mul(pixel_format.bits_per_pixel())
            .map(|bits| bits.div_ceil(8)),
    }
    .ok_or(Error::SizeOverflow)?;
    if stride > u32::MAX as usize {
        return Err(Error::InvalidStride);
    }
    Ok(stride)
}

fn checked_len(stride: usize, height: u32) -> Result<usize> {
    stride
        .checked_mul(height as usize)
        .filter(|&len| len <= isize::MAX as usize)
        .ok_or(Error::SizeOverflow)
}

fn validate_pixel_buffer(
    width: u32,
    height: u32,
    pixel_format: PixelFormat,
    buffer_len: usize,
    stride: usize,
) -> Result<()> {
    if width == 0 || height == 0 || width > i32::MAX as u32 || height > i32::MAX as u32 {
        return Err(Error::InvalidDimensions);
    }
    let min_stride = checked_stride(width, pixel_format)?;
    if stride < min_stride || stride > u32::MAX as usize {
        return Err(Error::InvalidStride);
    }
    let min_len = checked_len(stride, pixel_format.packed_rows(height))?;
    if buffer_len < min_len {
        return Err(Error::BufferTooSmall);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jxrgluelib::jxrglue::GUID_PKPixelFormat32bppBGRA;

    #[test]
    fn rejects_unrepresentable_image_layouts() {
        let format = PixelFormat::from_guid(GUID_PKPixelFormat32bppBGRA).unwrap();
        for (width, height) in [(u32::MAX, 1), (1, u32::MAX)] {
            assert!(matches!(
                validate_pixel_buffer(width, height, format, 4, 4),
                Err(Error::InvalidDimensions)
            ));
        }
        assert!(format.minimum_stride(i32::MAX as u32).is_err());
        assert!(matches!(
            checked_len(isize::MAX as usize, 2),
            Err(Error::SizeOverflow)
        ));
    }

    #[test]
    fn buffered_output_reports_deferred_write_failures() {
        let input = std::fs::read("fixtures/data/red.jxr").unwrap();
        let image = decode_bytes(&input).unwrap();
        let mut output = [0; 1];
        let writer = std::io::BufWriter::with_capacity(65536, &mut output[..]);
        assert!(matches!(
            encode_to_writer(&image, writer),
            Err(Error::Io(err)) if err.kind() == std::io::ErrorKind::WriteZero
        ));
        let writer = std::io::BufWriter::with_capacity(65536, &mut output[..]);
        assert!(matches!(
            transcode_reader_to_writer(&input[..], writer),
            Err(Error::Io(err)) if err.kind() == std::io::ErrorKind::WriteZero
        ));
    }

    #[test]
    fn cmyk_roundtrips_all_four_channels() {
        use crate::jxrgluelib::jxrglue::{
            GUID_PKPixelFormat32bppCMYK, GUID_PKPixelFormat40bppCMYKAlpha,
            GUID_PKPixelFormat64bppCMYK, GUID_PKPixelFormat80bppCMYKAlpha,
        };
        for guid in [
            GUID_PKPixelFormat32bppCMYK,
            GUID_PKPixelFormat40bppCMYKAlpha,
            GUID_PKPixelFormat64bppCMYK,
            GUID_PKPixelFormat80bppCMYKAlpha,
        ] {
            let format = PixelFormat::from_guid(guid).unwrap();
            let stride = format.minimum_stride(16).unwrap();
            let pixels: Vec<u8> = (0..stride * 16).map(|i| (i * 73 + i / 5) as u8).collect();
            let mut input = Vec::new();
            Encoder::new()
                .encode_pixels_to_writer(16, 16, format, &pixels, stride, &mut input)
                .unwrap();
            let decoded = decode_bytes(&input).unwrap();
            assert_eq!(&decoded.pixels()[..stride], &pixels[..stride]);
            assert_eq!(decoded.pixels(), pixels);
            let output = transcode_bytes_to_vec(&input).unwrap();
            assert_eq!(decode_bytes(&output).unwrap().pixels(), pixels);
            if !format.has_alpha() {
                // Miri cannot invoke the upstream C decoder.
                #[cfg(not(miri))]
                {
                    let mut file = tempfile::tempfile().unwrap();
                    file.write_all(&input).unwrap();
                    file.rewind().unwrap();
                    let mut oracle = original_jpegxr::ImageDecode::with_reader(file).unwrap();
                    let mut reference = vec![0; pixels.len()];
                    oracle.copy_all(&mut reference, stride).unwrap();
                    assert_eq!(reference, pixels);
                }

                let mut blank = Vec::new();
                Encoder::new()
                    .encode_pixels_to_writer(
                        16,
                        16,
                        format,
                        &vec![0; pixels.len()],
                        stride,
                        &mut blank,
                    )
                    .unwrap();
                let mut thumbnail = Decoder::from_slice(&blank).unwrap();
                thumbnail.decoder.WMP.wmiI.cThumbnailWidth = 8;
                thumbnail.decoder.WMP.wmiI.cThumbnailHeight = 8;
                let image = thumbnail.decode().unwrap();
                // Thumbnail filtering is approximate. An uninked patch should
                // stay within one percent of zero in all four channels.
                for row in image.pixels().chunks_exact(image.stride()).take(8) {
                    let samples = &row[..8 * format.bytes_per_pixel()];
                    if format.bit_depth() == BitDepth::Eight {
                        assert!(samples.iter().all(|&v| v <= 2));
                    } else {
                        assert!(samples
                            .chunks_exact(2)
                            .all(|v| u16::from_ne_bytes([v[0], v[1]]) <= 655));
                    }
                }
            }
        }
    }

    #[test]
    fn transcode_preserves_subsampled_chroma_centering() {
        use crate::jxrgluelib::jxrglue::GUID_PKPixelFormat24bppRGB;
        for (format, centering) in [
            (JxrColorFormat::Yuv420, 0x24),
            (JxrColorFormat::Yuv422, 0x70),
        ] {
            let mut input = Vec::new();
            write_via_tempfile(&mut input, |stream| unsafe {
                let mut encoder = pk_image_encode_create_wmp_owned();
                let params = tagCWMIStrCodecParam {
                    cfColorFormat: format,
                    ..Default::default()
                };
                encoder.Initialize.unwrap()(
                    &mut encoder,
                    stream,
                    Some(&params),
                    std::mem::size_of_val(&params),
                )?;
                encoder.SetPixelFormat.unwrap()(&mut encoder, GUID_PKPixelFormat24bppRGB)?;
                encoder.SetSize.unwrap()(&mut encoder, 16, 16)?;
                encoder.WritePixels.unwrap()(&mut encoder, 16, &[128; 16 * 48], 48)?;
                Ok(())
            })
            .unwrap();
            let plane = |data: &[u8]| data.windows(8).position(|w| w == b"WMPHOTO\0").unwrap() + 16;
            let offset = plane(&input);
            assert_eq!(input[offset] >> 5, format as u8);
            input[offset + 1] = centering;
            let output = transcode_bytes_to_vec(&input).unwrap();
            assert_eq!(output[plane(&output) + 1], centering);
        }
    }

    #[test]
    fn reports_stream_errors() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(
            Decoder::open(dir.path().join("missing.jxr")),
            Err(Error::Codec(WmpError::FileIO))
        ));
        let input = std::fs::read("fixtures/data/red.jxr").unwrap();
        let mut short_output = [0; 1];
        assert!(matches!(
            transcode_reader_to_writer(input.as_slice(), &mut short_output[..]),
            Err(Error::Io(_))
        ));
    }

    #[test]
    fn transcode_preserves_interleaved_alpha_scale() {
        use crate::jxrgluelib::jxrglue::{
            GUID_PKPixelFormat128bppRGBAFixedPoint, GUID_PKPixelFormat64bppRGBA,
        };
        for (guid, shift, sample, alpha_shift, expected_alpha) in [
            (
                GUID_PKPixelFormat128bppRGBAFixedPoint,
                10,
                1024i32.to_ne_bytes().to_vec(),
                0,
                1i32.to_ne_bytes().to_vec(),
            ),
            (
                GUID_PKPixelFormat64bppRGBA,
                2,
                32772u16.to_ne_bytes().to_vec(),
                2,
                32772u16.to_ne_bytes().to_vec(),
            ),
        ] {
            let mut input = Vec::new();
            write_via_tempfile(&mut input, |stream| unsafe {
                let mut encoder = pk_image_encode_create_wmp_owned();
                let params = tagCWMIStrCodecParam {
                    uAlphaMode: AlphaMode::Only as u8,
                    cfColorFormat: JxrColorFormat::Yuv444,
                    nLenMantissaOrShift: shift,
                    ..Default::default()
                };
                encoder.Initialize.unwrap()(
                    &mut encoder,
                    stream,
                    Some(&params),
                    std::mem::size_of_val(&params),
                )?;
                encoder.SetPixelFormat.unwrap()(&mut encoder, guid)?;
                encoder.SetSize.unwrap()(&mut encoder, 16, 16)?;
                encoder.WritePixels.unwrap()(
                    &mut encoder,
                    16,
                    &sample.repeat(16 * 16 * 4),
                    (sample.len() * 64) as u32,
                )?;
                Ok(())
            })
            .unwrap();
            let start = input.windows(8).position(|w| w == b"WMPHOTO\0").unwrap();
            // The alpha plane header can specify its own sample shift.
            assert_eq!(input[start + 31], shift);
            input[start + 31] = alpha_shift;
            let decoded = decode_bytes(&input).unwrap();
            let alpha_range = 3 * sample.len()..4 * sample.len();
            assert_eq!(&decoded.pixels()[..sample.len()], sample);
            assert_eq!(&decoded.pixels()[alpha_range.clone()], expected_alpha);
            if guid == GUID_PKPixelFormat64bppRGBA {
                let mut thumbnail = Decoder::from_slice(&input).unwrap();
                thumbnail.decoder.WMP.wmiI.cThumbnailWidth = 8;
                thumbnail.decoder.WMP.wmiI.cThumbnailHeight = 8;
                let image = thumbnail.decode().unwrap();
                // This uniform input has identical color and alpha samples.
                assert_eq!(&image.pixels()[alpha_range.clone()], &image.pixels()[..2]);
            }
            let output = transcode_bytes_to_vec(&input).unwrap();
            let actual = decode_bytes(&output).unwrap();
            assert_eq!(&actual.pixels()[alpha_range], expected_alpha);
            assert_eq!(actual.pixels(), decoded.pixels());
        }
    }

    #[test]
    fn transcode_preserves_zero_shift_and_mantissa_length() {
        use crate::jxrgluelib::jxrglue::{
            GUID_PKPixelFormat32bppGrayFixedPoint, GUID_PKPixelFormat32bppGrayFloat,
        };
        for (guid, default, sample) in [
            (
                GUID_PKPixelFormat32bppGrayFixedPoint,
                10,
                1024i32.to_ne_bytes(),
            ),
            (
                GUID_PKPixelFormat32bppGrayFloat,
                13,
                (1.0f32 / 65536.0).to_ne_bytes(),
            ),
        ] {
            let format = PixelFormat::from_guid(guid).unwrap();
            let mut input = Vec::new();
            Encoder::new()
                .encode_pixels_to_writer(16, 16, format, &sample.repeat(256), 64, &mut input)
                .unwrap();
            // The one-byte Y-only plane header follows the short image header.
            let start = input.windows(8).position(|w| w == b"WMPHOTO\0").unwrap();
            assert_eq!(input[start + 17], default);
            input[start + 17] = 0;
            let expected = decode_bytes(&input).unwrap();
            let transcoded = transcode_bytes_to_vec(&input).unwrap();
            let decoded = decode_bytes(&transcoded).unwrap();
            assert_eq!(&decoded.pixels()[..4], &expected.pixels()[..4]);
            assert_eq!(decoded.pixels(), expected.pixels());
        }
    }

    #[test]
    fn multibyte_decode_accepts_byte_offsets_and_odd_strides() {
        use crate::jxrgluelib::jxrglue::{
            GUID_PKPixelFormat16bppGray, GUID_PKPixelFormat32bppGrayFloat,
        };

        for guid in [
            GUID_PKPixelFormat16bppGray,
            GUID_PKPixelFormat32bppGrayFloat,
        ] {
            let format = PixelFormat::from_guid(guid).unwrap();
            let row_bytes = format.minimum_stride(5).unwrap();
            let mut input = Vec::new();
            for sample in 1..=15u16 {
                if format.bit_depth() == BitDepth::Sixteen {
                    input.extend_from_slice(&(sample * 512).to_ne_bytes());
                } else {
                    input.extend_from_slice(&(f32::from(sample) / 16.0).to_ne_bytes());
                }
            }
            let mut encoded = Vec::new();
            Encoder::new()
                .encode_pixels_to_writer(5, 3, format, &input, row_bytes, &mut encoded)
                .unwrap();
            let mut decoder = Decoder::from_slice(&encoded).unwrap();
            let expected = decoder.decode().unwrap();
            for (offset, pad) in [(0, 1), (1, 0), (1, 3), (0, 4)] {
                let stride = row_bytes + pad;
                let mut buffer = vec![0xa5; 3 * stride + 8];
                let start = buffer.as_ptr().align_offset(4) + offset;
                let mut reference = buffer.clone();
                for (i, row) in expected.pixels().chunks_exact(row_bytes).enumerate() {
                    let pos = start + i * stride;
                    reference[pos..pos + row_bytes].copy_from_slice(row);
                }
                decoder.decode_into(&mut buffer[start..], stride).unwrap();
                assert_eq!(buffer, reference);
            }
        }
    }

    #[test]
    fn packed_yuv_uses_complete_groups_at_odd_edges() {
        use crate::jxrgluelib::jxrglue::{
            GUID_PKPixelFormat12bppYUV420, GUID_PKPixelFormat16bppYUV422,
        };
        for (guid, bpp, stride, rows) in [
            (GUID_PKPixelFormat12bppYUV420, 12, 18, 2),
            (GUID_PKPixelFormat16bppYUV422, 16, 12, 3),
        ] {
            let format = PixelFormat::from_guid(guid).unwrap();
            assert_eq!(format.bits_per_pixel(), bpp);
            assert_eq!(format.minimum_stride(5).unwrap(), stride);
            let mut input = Vec::new();
            for y in 0..rows {
                for x in 0..3 {
                    let a = 10 * y + x * 2;
                    let b = if x == 2 { a } else { a + 1 };
                    if bpp == 12 {
                        let dy = if y == 0 { 5 } else { 0 };
                        input.extend([a, b, a + dy, b + dy, 100 + x, 150 + y]);
                    } else {
                        input.extend([100 + x, a, 150 + y, b]);
                    }
                }
            }
            let mut encoded = Vec::new();
            Encoder::new()
                .encode_pixels_to_writer(5, 3, format, &input, stride, &mut encoded)
                .unwrap();
            let mut decoder = Decoder::from_slice(&encoded).unwrap();
            let image = decoder.decode().unwrap();
            assert_eq!(image.stride(), stride);
            assert_eq!(image.pixels(), input);
            let mut padded = vec![0xa5; (stride + 1) * usize::from(rows)];
            decoder.decode_into(&mut padded, stride + 1).unwrap();
            for (row, expected) in padded
                .chunks_exact(stride + 1)
                .zip(input.chunks_exact(stride))
            {
                assert_eq!(&row[..stride], expected);
                assert_eq!(row[stride], 0xa5);
            }
            decoder.decoder.WMP.wmiI.oOrientation = Orientation::RotateCw;
            let rotated = decoder.decode().unwrap();
            assert_eq!(rotated.dimensions(), (3, 5));
            if bpp == 16 {
                assert_eq!(rotated.stride(), 8);
                for (y, row) in rotated.pixels().chunks_exact(8).enumerate() {
                    let y = y as u8;
                    assert_eq!(
                        row,
                        [100 + y / 2, 20 + y, 152, 10 + y, 100 + y / 2, y, 150, y]
                    );
                }
            } else {
                assert_eq!(rotated.stride(), 12);
                for (i, row) in rotated.pixels().chunks_exact(12).enumerate() {
                    let x = 2 * i as u8;
                    let next = (x + 1).min(4);
                    assert_eq!(
                        row,
                        [
                            10 + x,
                            5 + x,
                            10 + next,
                            5 + next,
                            100 + x / 2,
                            151,
                            x,
                            x,
                            next,
                            next,
                            100 + x / 2,
                            150
                        ]
                    );
                }
            }
        }
    }

    #[test]
    fn packed_black_white_roundtrip() {
        use crate::jxrgluelib::jxrglue::GUID_PKPixelFormatBlackWhite;
        let format = PixelFormat::from_guid(GUID_PKPixelFormatBlackWhite).unwrap();
        let pixels = [0xaa, 0xa8, 0x55, 0x50];
        let mut bytes = Vec::new();
        Encoder::new()
            .encode_pixels_to_writer(13, 2, format, &pixels, 2, &mut bytes)
            .unwrap();
        let mut decoder = Decoder::from_slice(&bytes).unwrap();
        let image = decoder.decode().unwrap();
        assert_eq!(image.stride(), 2);
        assert_eq!(image.pixels(), pixels);
        let mut padded = [0xff; 6];
        decoder.decode_into(&mut padded, 3).unwrap();
        assert_eq!(padded, [0xaa, 0xa8, 0xff, 0x55, 0x50, 0xff]);

        decoder.decoder.WMP.wmiI.oOrientation =
            crate::image::sys::windowsmediaphoto::Orientation::RotateCw;
        let rotated = decoder.decode().unwrap();
        assert_eq!(rotated.dimensions(), (2, 13));
        assert_eq!(rotated.stride(), 1);
        for (row, &byte) in rotated.pixels().iter().enumerate() {
            assert_eq!(byte, if row % 2 == 0 { 0x40 } else { 0x80 });
        }

        // OUTPUT_BITDEPTH occupies the low nibble after the signature
        // and three header bytes. BD1BLACK1 reverses the sample polarity.
        let header = bytes.windows(8).position(|w| w == b"WMPHOTO\0").unwrap();
        assert_eq!(bytes[header + 11] & 15, 0);
        bytes[header + 11] |= 15;
        let inverted = decode_bytes(&bytes).unwrap();
        assert_eq!(inverted.pixels(), [0x55, 0x50, 0xaa, 0xa8]);
    }

    #[test]
    fn packed_rgb_transcode_preserves_red_blue_flag() {
        use crate::jxrgluelib::jxrglue::{
            GUID_PKPixelFormat16bppRGB555, GUID_PKPixelFormat16bppRGB565,
            GUID_PKPixelFormat32bppRGB101010,
        };

        for (guid, shift, mask) in [
            (GUID_PKPixelFormat16bppRGB555, 10, 31u32),
            (GUID_PKPixelFormat16bppRGB565, 11, 31),
            (GUID_PKPixelFormat32bppRGB101010, 20, 1023),
        ] {
            let format = PixelFormat::from_guid(guid).unwrap();
            let size = format.bytes_per_pixel();
            let low = mask.to_le_bytes()[..size].repeat(16 * 16);
            let high = (mask << shift).to_le_bytes()[..size].repeat(16 * 16);
            let mut encoded = Vec::new();
            Encoder::new()
                .encode_pixels_to_writer(16, 16, format, &low, 16 * size, &mut encoded)
                .unwrap();
            let header = encoded.windows(8).position(|w| w == b"WMPHOTO\0").unwrap();
            for (flag, expected) in [(0, low), (4, high)] {
                encoded[header + 10] = (encoded[header + 10] & !4) | flag;
                assert_eq!(decode_bytes(&encoded).unwrap().pixels(), expected);
                let transcoded = transcode_bytes_to_vec(&encoded).unwrap();
                assert_eq!(decode_bytes(&transcoded).unwrap().pixels(), expected);

                let mut thumbnail = Decoder::from_slice(&encoded).unwrap();
                thumbnail.decoder.WMP.wmiI.cThumbnailWidth = 8;
                thumbnail.decoder.WMP.wmiI.cThumbnailHeight = 8;
                let image = thumbnail.decode().unwrap();
                // Downsampling can change the intensity by a rounding step.
                for row in image.pixels().chunks_exact(image.stride()).take(8) {
                    for pixel in row.chunks_exact(size).take(8) {
                        let mut bytes = [0; 4];
                        bytes[..size].copy_from_slice(pixel);
                        let word = u32::from_le_bytes(bytes);
                        let low = word & mask;
                        let high = (word >> shift) & mask;
                        if flag == 0 {
                            assert!(low > high);
                        } else {
                            assert!(high > low);
                        }
                    }
                }
            }
        }
    }
}
