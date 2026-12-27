# CPU referencia vision worker

Ez a mintaworker rgb8 képet invertál a `cfa4_sdk.vision3d.CpuRefAdapter`
segítségével. Nem indít OpenCV, COLMAP, OpenUSD, Embree vagy más F4
donor futtatót.

```sh
python3 examples/workers/vision_cpu_ref/worker.py
```

A kimenet a `[10, 20, 30]` bemenet invertje: `f5ebe1`.
