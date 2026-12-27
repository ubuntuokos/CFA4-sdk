# CPU referencia AI worker

Ez a mintaworker f32 tenzort skáláz a `cfa4_sdk.ai.CpuRefInference`
segítségével. Nem indít ONNX Runtime, llama.cpp vagy GPU futtatót, és nem
tölt le modellt.

```sh
python3 examples/workers/ai_cpu_ref/worker.py
```

A kimenet a `[1.0, 2.0]` bemenet kétszerese: `2.0,4.0`.
