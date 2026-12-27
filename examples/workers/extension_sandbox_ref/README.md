# Mock bővítmény worker

Ez a mintaworker a zárolt referencia-sandboxot futtatja, és egy rövid Lua
forrást ellenőriz. Nem indít Wasmtime, gRPC, Lua vagy OpenTelemetry
futtatót, nem nyit fájlt vagy socketet, és nem tölt fel telemetriát.

```sh
python3 examples/workers/extension_sandbox_ref/worker.py
```

A kimenet: `sandbox:32:4`.
