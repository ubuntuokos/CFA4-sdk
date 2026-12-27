// SPDX-License-Identifier: MIT OR Apache-2.0
//! Control-event validators. Every length and index from the caller is
//! hostile. Parsers never open a device or a network socket.

use crate::{DeviceError, DeviceResult};

/// Upper bound for a generic control event payload.
pub const MAX_EVENT_BYTES: usize = 65_536;
/// Upper bound for an OSC packet.
pub const MAX_OSC_PACKET: usize = 65_536;
/// Upper bound for a PTP container.
pub const MAX_PTP_CONTAINER: usize = 16 * 1024 * 1024;
/// Upper bound for a HID report.
pub const MAX_HID_REPORT: usize = 4_096;
/// USB device descriptor size from the USB specification.
pub const USB_DEVICE_DESCRIPTOR_LEN: usize = 18;
/// PTP container header size.
pub const PTP_HEADER_LEN: usize = 12;

/// Parsed MIDI 1.0 message. Data bytes are 7-bit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MidiMessage {
    pub status: u8,
    pub data: Vec<u8>,
}

/// Parsed OSC 1.0 message with a bounded argument list.
#[derive(Debug, Clone, PartialEq)]
pub struct OscMessage {
    pub address: String,
    pub type_tags: String,
    pub ints: Vec<i32>,
    pub floats: Vec<f32>,
    pub strings: Vec<String>,
}

/// V4L2 capture format descriptor. The SDK never issues an ioctl.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V4l2Format {
    pub fourcc: [u8; 4],
    pub width: u32,
    pub height: u32,
}

/// USB device descriptor fields used by the mock validator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsbDeviceDescriptor {
    pub vendor_id: u16,
    pub product_id: u16,
    pub device_class: u8,
}

/// PTP / USB Still Image container header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PtpContainer {
    pub length: u32,
    pub container_type: u16,
    pub code: u16,
    pub transaction_id: u32,
}

/// HID input report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HidReport {
    pub report_id: Option<u8>,
    pub payload: Vec<u8>,
}

/// GenICam-style feature name. The SDK does not load GenApi XML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenicamFeature {
    pub name: String,
}

/// Parse one MIDI 1.0 message from a hostile buffer.
pub fn parse_midi(bytes: &[u8]) -> DeviceResult<MidiMessage> {
    if bytes.is_empty() || bytes.len() > MAX_EVENT_BYTES {
        return Err(DeviceError::invalid("MIDI message length is out of range"));
    }
    let status = *bytes
        .first()
        .ok_or_else(|| DeviceError::invalid("MIDI message is empty"))?;
    if status < 0x80 {
        return Err(DeviceError::invalid("MIDI status byte is missing"));
    }
    let expected = midi_len(status)?;
    if bytes.len() != expected {
        return Err(DeviceError::invalid(
            "MIDI message length does not match status",
        ));
    }
    let mut data = Vec::new();
    for byte in bytes.iter().skip(1) {
        if *byte >= 0x80 {
            return Err(DeviceError::invalid(
                "MIDI data byte has the status bit set",
            ));
        }
        data.push(*byte);
    }
    Ok(MidiMessage { status, data })
}

fn midi_len(status: u8) -> DeviceResult<usize> {
    match status {
        0x80..=0xBF | 0xE0..=0xEF => Ok(3),
        0xC0..=0xDF => Ok(2),
        0xF1 | 0xF3 => Ok(2),
        0xF2 => Ok(3),
        0xF6 | 0xF8..=0xFF => Ok(1),
        0xF0 | 0xF7 => Err(DeviceError::invalid(
            "MIDI SysEx is not accepted as a single short message",
        )),
        _ => Err(DeviceError::invalid("unsupported MIDI status")),
    }
}

/// Parse one OSC 1.0 message. Bundles are rejected in F6.
pub fn parse_osc(bytes: &[u8]) -> DeviceResult<OscMessage> {
    if bytes.is_empty() || bytes.len() > MAX_OSC_PACKET {
        return Err(DeviceError::invalid("OSC packet length is out of range"));
    }
    if bytes.len() % 4 != 0 {
        return Err(DeviceError::invalid(
            "OSC packet size must be a multiple of 4",
        ));
    }
    if bytes.starts_with(b"#bundle") {
        return Err(DeviceError::unsupported(
            "OSC bundles are not accepted by the F6 mock validator",
        ));
    }
    let (address, mut offset) = read_osc_string(bytes, 0)?;
    if !address.starts_with('/') {
        return Err(DeviceError::invalid("OSC address must start with '/'"));
    }
    let (tags, next) = read_osc_string(bytes, offset)?;
    offset = next;
    if !tags.starts_with(',') {
        return Err(DeviceError::invalid(
            "OSC type tag string must start with ','",
        ));
    }
    let mut ints = Vec::new();
    let mut floats = Vec::new();
    let mut strings = Vec::new();
    for tag in tags.chars().skip(1) {
        match tag {
            'i' => {
                let value = read_i32(bytes, offset)?;
                ints.push(value);
                offset = offset
                    .checked_add(4)
                    .ok_or_else(|| DeviceError::invalid("OSC offset overflow"))?;
            }
            'f' => {
                let bits = read_u32(bytes, offset)?;
                let value = f32::from_bits(bits);
                if !value.is_finite() {
                    return Err(DeviceError::invalid("OSC float is not finite"));
                }
                floats.push(value);
                offset = offset
                    .checked_add(4)
                    .ok_or_else(|| DeviceError::invalid("OSC offset overflow"))?;
            }
            's' => {
                let (value, next) = read_osc_string(bytes, offset)?;
                strings.push(value);
                offset = next;
            }
            _ => {
                return Err(DeviceError::invalid("unsupported OSC type tag"));
            }
        }
    }
    if offset != bytes.len() {
        return Err(DeviceError::invalid("OSC packet has trailing bytes"));
    }
    Ok(OscMessage {
        address,
        type_tags: tags,
        ints,
        floats,
        strings,
    })
}

/// Validate a V4L2 format descriptor without opening a video node.
pub fn parse_v4l2_format(fourcc: &str, width: u32, height: u32) -> DeviceResult<V4l2Format> {
    if fourcc.len() != 4 || !fourcc.bytes().all(|b| (0x20..=0x7E).contains(&b)) {
        return Err(DeviceError::invalid(
            "V4L2 fourcc must be four printable bytes",
        ));
    }
    if width == 0 || height == 0 || width > 7_680 || height > 4_320 {
        return Err(DeviceError::invalid("V4L2 frame size is out of range"));
    }
    let bytes = fourcc.as_bytes();
    let fourcc = [
        *bytes
            .first()
            .ok_or_else(|| DeviceError::invalid("V4L2 fourcc is truncated"))?,
        *bytes
            .get(1)
            .ok_or_else(|| DeviceError::invalid("V4L2 fourcc is truncated"))?,
        *bytes
            .get(2)
            .ok_or_else(|| DeviceError::invalid("V4L2 fourcc is truncated"))?,
        *bytes
            .get(3)
            .ok_or_else(|| DeviceError::invalid("V4L2 fourcc is truncated"))?,
    ];
    Ok(V4l2Format {
        fourcc,
        width,
        height,
    })
}

/// Validate an 18-byte USB device descriptor.
pub fn parse_usb_device_descriptor(bytes: &[u8]) -> DeviceResult<UsbDeviceDescriptor> {
    if bytes.len() != USB_DEVICE_DESCRIPTOR_LEN {
        return Err(DeviceError::invalid(
            "USB device descriptor must be 18 bytes",
        ));
    }
    let length = *bytes
        .first()
        .ok_or_else(|| DeviceError::invalid("USB descriptor is empty"))?;
    let dtype = *bytes
        .get(1)
        .ok_or_else(|| DeviceError::invalid("USB descriptor is truncated"))?;
    if length != 18 || dtype != 1 {
        return Err(DeviceError::invalid(
            "USB descriptor length or type is invalid",
        ));
    }
    let vendor_id = u16::from_le_bytes([
        *bytes
            .get(8)
            .ok_or_else(|| DeviceError::invalid("USB descriptor is truncated"))?,
        *bytes
            .get(9)
            .ok_or_else(|| DeviceError::invalid("USB descriptor is truncated"))?,
    ]);
    let product_id = u16::from_le_bytes([
        *bytes
            .get(10)
            .ok_or_else(|| DeviceError::invalid("USB descriptor is truncated"))?,
        *bytes
            .get(11)
            .ok_or_else(|| DeviceError::invalid("USB descriptor is truncated"))?,
    ]);
    let device_class = *bytes
        .get(4)
        .ok_or_else(|| DeviceError::invalid("USB descriptor is truncated"))?;
    Ok(UsbDeviceDescriptor {
        vendor_id,
        product_id,
        device_class,
    })
}

/// Validate a PTP container header and payload length.
pub fn parse_ptp_container(bytes: &[u8]) -> DeviceResult<PtpContainer> {
    if bytes.len() < PTP_HEADER_LEN || bytes.len() > MAX_PTP_CONTAINER {
        return Err(DeviceError::invalid("PTP container length is out of range"));
    }
    let length = u32::from_le_bytes([
        *bytes
            .first()
            .ok_or_else(|| DeviceError::invalid("PTP container is empty"))?,
        *bytes
            .get(1)
            .ok_or_else(|| DeviceError::invalid("PTP container is truncated"))?,
        *bytes
            .get(2)
            .ok_or_else(|| DeviceError::invalid("PTP container is truncated"))?,
        *bytes
            .get(3)
            .ok_or_else(|| DeviceError::invalid("PTP container is truncated"))?,
    ]);
    let length_usize = usize::try_from(length)
        .map_err(|_| DeviceError::invalid("PTP container length does not fit"))?;
    if length_usize != bytes.len() {
        return Err(DeviceError::invalid(
            "PTP container length does not match the buffer",
        ));
    }
    let container_type = u16::from_le_bytes([
        *bytes
            .get(4)
            .ok_or_else(|| DeviceError::invalid("PTP container is truncated"))?,
        *bytes
            .get(5)
            .ok_or_else(|| DeviceError::invalid("PTP container is truncated"))?,
    ]);
    if !(1..=4).contains(&container_type) {
        return Err(DeviceError::invalid("PTP container type is invalid"));
    }
    let code = u16::from_le_bytes([
        *bytes
            .get(6)
            .ok_or_else(|| DeviceError::invalid("PTP container is truncated"))?,
        *bytes
            .get(7)
            .ok_or_else(|| DeviceError::invalid("PTP container is truncated"))?,
    ]);
    let transaction_id = u32::from_le_bytes([
        *bytes
            .get(8)
            .ok_or_else(|| DeviceError::invalid("PTP container is truncated"))?,
        *bytes
            .get(9)
            .ok_or_else(|| DeviceError::invalid("PTP container is truncated"))?,
        *bytes
            .get(10)
            .ok_or_else(|| DeviceError::invalid("PTP container is truncated"))?,
        *bytes
            .get(11)
            .ok_or_else(|| DeviceError::invalid("PTP container is truncated"))?,
    ]);
    Ok(PtpContainer {
        length,
        container_type,
        code,
        transaction_id,
    })
}

/// Validate a HID report without opening a hidraw node.
pub fn parse_hid_report(bytes: &[u8], has_report_id: bool) -> DeviceResult<HidReport> {
    if bytes.is_empty() || bytes.len() > MAX_HID_REPORT {
        return Err(DeviceError::invalid("HID report length is out of range"));
    }
    if has_report_id {
        let report_id = *bytes
            .first()
            .ok_or_else(|| DeviceError::invalid("HID report is empty"))?;
        if bytes.len() < 2 {
            return Err(DeviceError::invalid("HID report with id is truncated"));
        }
        Ok(HidReport {
            report_id: Some(report_id),
            payload: bytes.get(1..).unwrap_or(&[]).to_vec(),
        })
    } else {
        Ok(HidReport {
            report_id: None,
            payload: bytes.to_vec(),
        })
    }
}

/// Validate a GenICam feature name. XML is not loaded.
pub fn parse_genicam_feature(name: &str) -> DeviceResult<GenicamFeature> {
    if name.is_empty() || name.len() > 64 {
        return Err(DeviceError::invalid(
            "GenICam feature name length is out of range",
        ));
    }
    let mut chars = name.chars();
    let first = chars
        .next()
        .ok_or_else(|| DeviceError::invalid("GenICam feature name is empty"))?;
    if !first.is_ascii_alphabetic() {
        return Err(DeviceError::invalid(
            "GenICam feature name must start with a letter",
        ));
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(DeviceError::invalid(
            "GenICam feature name contains a forbidden character",
        ));
    }
    Ok(GenicamFeature {
        name: name.to_string(),
    })
}

fn read_osc_string(bytes: &[u8], start: usize) -> DeviceResult<(String, usize)> {
    if start >= bytes.len() {
        return Err(DeviceError::invalid("OSC string is truncated"));
    }
    let slice = bytes
        .get(start..)
        .ok_or_else(|| DeviceError::invalid("OSC string is truncated"))?;
    let nul = slice
        .iter()
        .position(|b| *b == 0)
        .ok_or_else(|| DeviceError::invalid("OSC string is not terminated"))?;
    let raw = slice
        .get(..nul)
        .ok_or_else(|| DeviceError::invalid("OSC string is truncated"))?;
    if raw.len() > 256 {
        return Err(DeviceError::invalid("OSC string is too long"));
    }
    let text = std::str::from_utf8(raw)
        .map_err(|_| DeviceError::invalid("OSC string is not UTF-8"))?
        .to_string();
    let padded = nul
        .checked_add(1)
        .and_then(|n| n.checked_add(3))
        .map(|n| n & !3)
        .ok_or_else(|| DeviceError::invalid("OSC padding overflow"))?;
    let end = start
        .checked_add(padded)
        .ok_or_else(|| DeviceError::invalid("OSC offset overflow"))?;
    if end > bytes.len() {
        return Err(DeviceError::invalid("OSC string padding is truncated"));
    }
    Ok((text, end))
}

fn read_i32(bytes: &[u8], offset: usize) -> DeviceResult<i32> {
    Ok(i32::from_be_bytes(read_4(bytes, offset)?))
}

fn read_u32(bytes: &[u8], offset: usize) -> DeviceResult<u32> {
    Ok(u32::from_be_bytes(read_4(bytes, offset)?))
}

fn read_4(bytes: &[u8], offset: usize) -> DeviceResult<[u8; 4]> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| DeviceError::invalid("OSC offset overflow"))?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| DeviceError::invalid("OSC argument is truncated"))?;
    let mut out = [0_u8; 4];
    for (dst, src) in out.iter_mut().zip(slice.iter()) {
        *dst = *src;
    }
    if slice.len() != 4 {
        return Err(DeviceError::invalid("OSC argument is truncated"));
    }
    Ok(out)
}
