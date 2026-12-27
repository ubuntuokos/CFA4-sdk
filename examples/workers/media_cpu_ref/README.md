# CPU referencia médiaworker

Ez a mintaworker rgb8 képkockát invertál a `cfa4_sdk.media.CpuRefAdapter`
segítségével. Nem indít FFmpeg, GStreamer, MLT vagy OpenTimelineIO
folyamatot, és nem tölt le donor SDK-t.

```sh
python3 examples/workers/media_cpu_ref/worker.py
```

A kimenet a `0a141e` bemenet invertált hexája: `f5ebe1`.
