# SPDX-License-Identifier: MIT OR Apache-2.0
"""Control-event validators. Parsers never open a device or a socket."""

import math
import struct

from .descriptor import DeviceError

MAX_EVENT_BYTES = 65_536
MAX_OSC_PACKET = 65_536
MAX_PTP_CONTAINER = 16 * 1024 * 1024
MAX_HID_REPORT = 4_096


def parse_midi(data):
    raw = bytes(data)
    if not raw or len(raw) > MAX_EVENT_BYTES:
        raise DeviceError("MIDI message length is out of range")
    status = raw[0]
    if status < 0x80:
        raise DeviceError("MIDI status byte is missing")
    expected = _midi_len(status)
    if len(raw) != expected:
        raise DeviceError("MIDI message length does not match status")
    payload = list(raw[1:])
    if any(byte >= 0x80 for byte in payload):
        raise DeviceError("MIDI data byte has the status bit set")
    return {"status": status, "data": payload}


def _midi_len(status):
    if 0x80 <= status <= 0xBF or 0xE0 <= status <= 0xEF:
        return 3
    if 0xC0 <= status <= 0xDF:
        return 2
    if status in (0xF1, 0xF3):
        return 2
    if status == 0xF2:
        return 3
    if status == 0xF6 or 0xF8 <= status <= 0xFF:
        return 1
    if status in (0xF0, 0xF7):
        raise DeviceError("MIDI SysEx is not accepted as a single short message")
    raise DeviceError("unsupported MIDI status")


def parse_osc(data):
    raw = bytes(data)
    if not raw or len(raw) > MAX_OSC_PACKET:
        raise DeviceError("OSC packet length is out of range")
    if len(raw) % 4 != 0:
        raise DeviceError("OSC packet size must be a multiple of 4")
    if raw.startswith(b"#bundle"):
        raise DeviceError(
            "OSC bundles are not accepted by the F6 mock validator",
            kind="unsupported",
        )
    address, offset = _read_osc_string(raw, 0)
    if not address.startswith("/"):
        raise DeviceError("OSC address must start with '/'")
    tags, offset = _read_osc_string(raw, offset)
    if not tags.startswith(","):
        raise DeviceError("OSC type tag string must start with ','")
    ints = []
    floats = []
    strings = []
    for tag in tags[1:]:
        if tag == "i":
            if offset + 4 > len(raw):
                raise DeviceError("OSC argument is truncated")
            ints.append(struct.unpack(">i", raw[offset : offset + 4])[0])
            offset += 4
        elif tag == "f":
            if offset + 4 > len(raw):
                raise DeviceError("OSC argument is truncated")
            value = struct.unpack(">f", raw[offset : offset + 4])[0]
            if not math.isfinite(value):
                raise DeviceError("OSC float is not finite")
            floats.append(value)
            offset += 4
        elif tag == "s":
            value, offset = _read_osc_string(raw, offset)
            strings.append(value)
        else:
            raise DeviceError("unsupported OSC type tag")
        if offset > len(raw):
            raise DeviceError("OSC argument is truncated")
    if offset != len(raw):
        raise DeviceError("OSC packet has trailing bytes")
    return {
        "address": address,
        "type_tags": tags,
        "ints": ints,
        "floats": floats,
        "strings": strings,
    }


def parse_v4l2_format(fourcc, width, height):
    if not isinstance(fourcc, str) or len(fourcc) != 4:
        raise DeviceError("V4L2 fourcc must be four printable bytes")
    if any(ord(ch) < 0x20 or ord(ch) > 0x7E for ch in fourcc):
        raise DeviceError("V4L2 fourcc must be four printable bytes")
    if width <= 0 or height <= 0 or width > 7680 or height > 4320:
        raise DeviceError("V4L2 frame size is out of range")
    return {"fourcc": fourcc, "width": width, "height": height}


def parse_usb_device_descriptor(data):
    raw = bytes(data)
    if len(raw) != 18:
        raise DeviceError("USB device descriptor must be 18 bytes")
    if raw[0] != 18 or raw[1] != 1:
        raise DeviceError("USB descriptor length or type is invalid")
    vendor_id = raw[8] | (raw[9] << 8)
    product_id = raw[10] | (raw[11] << 8)
    return {
        "vendor_id": vendor_id,
        "product_id": product_id,
        "device_class": raw[4],
    }


def parse_ptp_container(data):
    raw = bytes(data)
    if len(raw) < 12 or len(raw) > MAX_PTP_CONTAINER:
        raise DeviceError("PTP container length is out of range")
    length, container_type, code, transaction_id = struct.unpack("<IHHI", raw[:12])
    if length != len(raw):
        raise DeviceError("PTP container length does not match the buffer")
    if container_type < 1 or container_type > 4:
        raise DeviceError("PTP container type is invalid")
    return {
        "length": length,
        "container_type": container_type,
        "code": code,
        "transaction_id": transaction_id,
    }


def parse_hid_report(data, has_report_id):
    raw = bytes(data)
    if not raw or len(raw) > MAX_HID_REPORT:
        raise DeviceError("HID report length is out of range")
    if has_report_id:
        if len(raw) < 2:
            raise DeviceError("HID report with id is truncated")
        return {"report_id": raw[0], "payload": list(raw[1:])}
    return {"report_id": None, "payload": list(raw)}


def parse_genicam_feature(name):
    if not isinstance(name, str) or not name or len(name) > 64:
        raise DeviceError("GenICam feature name length is out of range")
    first = name[0]
    if not (("A" <= first <= "Z") or ("a" <= first <= "z")):
        raise DeviceError("GenICam feature name must start with a letter")
    if not all(
        ("0" <= ch <= "9") or ("A" <= ch <= "Z") or ("a" <= ch <= "z") or ch == "_"
        for ch in name
    ):
        raise DeviceError("GenICam feature name contains a forbidden character")
    return {"name": name}


def _read_osc_string(raw, start):
    if start >= len(raw):
        raise DeviceError("OSC string is truncated")
    nul = raw.find(b"\x00", start)
    if nul < 0:
        raise DeviceError("OSC string is not terminated")
    payload = raw[start:nul]
    if len(payload) > 256:
        raise DeviceError("OSC string is too long")
    try:
        text = payload.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise DeviceError("OSC string is not UTF-8") from exc
    padded = (nul - start + 1 + 3) & ~3
    end = start + padded
    if end > len(raw):
        raise DeviceError("OSC string padding is truncated")
    return text, end
