# CPU referencia audio worker

Ez a mintaworker mono PCM puffert skáláz a `cfa4_sdk.audio.CpuRefAdapter`
segítségével. Nem indít PipeWire, JUCE, RNNoise, Rubber Band, libsndfile,
FluidSynth, PortAudio, libsamplerate vagy más F5 donor futtatót.

```sh
python3 examples/workers/audio_cpu_ref/worker.py
```

A kimenet a `[0.5, -0.25]` bemenet 0.5-ös erősítése: `0.250,-0.125`.
