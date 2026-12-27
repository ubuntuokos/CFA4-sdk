# Mock eszköz worker

Ez a mintaworker mock kamerát köt egy explicit host granthez, és egy MIDI
Note On üzenetet ellenőriz. Nem nyit kamerát, USB-t, HID-et, MIDI-t, OSC-t
vagy PTP-t, és nem indít libcamera, libgphoto2, V4L2, GenICam, libusb vagy
HIDAPI futtatót.

```sh
python3 examples/workers/device_mock_ref/worker.py
```

A kimenet: `cam-1:144:60`.
