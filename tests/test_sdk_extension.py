# SPDX-License-Identifier: MIT OR Apache-2.0
"""Extension SDK: Python parity with the Rust sandbox and adapter contracts."""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "python" / "src"))

from cfa4_sdk.extension import (
    ExtensionError,
    GrpcAdapter,
    GuestOp,
    LuaAdapter,
    MockExtensionAdapter,
    OpenTelemetryAdapter,
    OtelHook,
    ProtobufAdapter,
    ReferenceSandbox,
    SandboxPolicy,
    WasmtimeAdapter,
    decode_protobuf,
    parse_grpc_frame,
    scan_lua_source,
)
from cfa4_sdk.registry import SdkRegistry


class SandboxApi(unittest.TestCase):
    def test_default_denies_file_and_network(self):
        sandbox = ReferenceSandbox(SandboxPolicy.locked_down())
        with self.assertRaises(ExtensionError) as denied_fs:
            sandbox.apply(GuestOp.open_file("secret.txt"))
        self.assertEqual(denied_fs.exception.kind, "denied")
        with self.assertRaises(ExtensionError) as denied_net:
            sandbox.apply(GuestOp.connect("example.com"))
        self.assertEqual(denied_net.exception.kind, "denied")

    def test_limits_and_grants(self):
        policy = (
            SandboxPolicy.locked_down()
            .with_memory_bytes(16)
            .with_cpu_steps(4)
            .with_wall_ms(10)
            .allow_fs_prefix("work")
            .allow_net_host("localhost")
        )
        sandbox = ReferenceSandbox(policy)
        sandbox.apply(GuestOp.alloc(8))
        with self.assertRaises(ExtensionError) as memory:
            sandbox.apply(GuestOp.alloc(16))
        self.assertEqual(memory.exception.kind, "limit")
        sandbox.apply(GuestOp.open_file("work/ok.txt"))
        sandbox.apply(GuestOp.connect("localhost"))
        with self.assertRaises(ExtensionError):
            policy.check_fs("../etc/passwd")
        cpu = ReferenceSandbox(
            SandboxPolicy.locked_down().with_cpu_steps(4).with_wall_ms(10)
        )
        cpu.apply(GuestOp.step(4))
        with self.assertRaises(ExtensionError) as cpu_err:
            cpu.apply(GuestOp.step(1))
        self.assertEqual(cpu_err.exception.kind, "limit")
        timed = ReferenceSandbox(SandboxPolicy.locked_down().with_wall_ms(10))
        timed.apply(GuestOp.wait_ms(10))
        with self.assertRaises(ExtensionError) as time_err:
            timed.apply(GuestOp.wait_ms(1))
        self.assertEqual(time_err.exception.kind, "limit")


class CodecApi(unittest.TestCase):
    def test_valid_and_hostile_codecs(self):
        fields = decode_protobuf(bytes([0x08, 0x96, 0x01]))
        self.assertEqual(fields[0]["number"], 1)
        with self.assertRaises(ExtensionError):
            decode_protobuf(bytes([0x08]))
        frame = parse_grpc_frame(bytes([0, 0, 0, 0, 3]) + b"abc")
        self.assertEqual(frame["payload"], b"abc")
        with self.assertRaises(ExtensionError):
            parse_grpc_frame(b"")
        scan = scan_lua_source("local x = 1\nreturn x\n")
        self.assertGreaterEqual(scan["identifiers"], 3)
        with self.assertRaises(ExtensionError):
            scan_lua_source("os.execute('id')")
        self.assertTrue(scan_lua_source('local s = "os.execute"'))


class AdapterApi(unittest.TestCase):
    def test_mock_and_donor_adapters(self):
        adapter = MockExtensionAdapter()
        probe = adapter.probe()
        self.assertTrue(probe["available"])
        self.assertFalse(probe["started_runtime"])
        adapter.start()
        for donor in (
            WasmtimeAdapter(),
            GrpcAdapter(),
            ProtobufAdapter(),
            LuaAdapter(),
            OpenTelemetryAdapter(),
        ):
            probe = donor.probe()
            self.assertFalse(probe["available"], donor.donor_id)
            self.assertFalse(probe["started_runtime"], donor.donor_id)
            with self.assertRaises(ExtensionError) as err:
                donor.start()
            self.assertEqual(err.exception.kind, "unsupported")
        self.assertEqual(OpenTelemetryAdapter().connection, "optional_runtime")

    def test_telemetry_can_be_disabled(self):
        hook = OtelHook(SandboxPolicy.locked_down())
        self.assertFalse(hook.local_enabled)
        hook.record("span")
        self.assertEqual(hook.records, [])
        with self.assertRaises(ExtensionError):
            hook.export_local()
        with self.assertRaises(ExtensionError):
            hook.upload()
        local = OtelHook(SandboxPolicy.locked_down().with_telemetry_local(True))
        local.record("span")
        self.assertEqual(local.records, ["span"])
        with self.assertRaises(ExtensionError):
            local.export_local()
        opted = OtelHook(
            SandboxPolicy.locked_down()
            .with_telemetry_local(True)
            .with_telemetry_export(True)
        )
        opted.record("span")
        self.assertEqual(opted.export_local(), ["span"])
        with self.assertRaises(ExtensionError):
            opted.upload()


class RegistryF7(unittest.TestCase):
    def test_verified_f7_donors(self):
        registry = SdkRegistry.load_toml(ROOT / "docs" / "donors" / "registry.toml")
        expected = {
            "wasmtime": ("52.0.1", "f2806c6e85233af950703a0b7df4a804458563ed"),
            "grpc": ("1.86.1", "a06dd0e97b42bebc077fb49c369bffe8308c578e"),
            "protobuf": ("37.1", "cd9ea386b0feb3983d4e9ea59bd5c07bd36f8183"),
            "lua": (
                "5.5.1",
                "1c4b4068d67061f2a2231ad2b5422e77acea1487ea9890f6320af614f4373dce",
            ),
            "opentelemetry": ("1.64.0", "652afd3c1d6da789bd2df9ba1b72820283701bb4"),
        }
        for donor_id, (version, commit) in expected.items():
            donor = registry.donor(donor_id)
            self.assertIsNotNone(donor, donor_id)
            self.assertEqual(donor.status, "verified")
            self.assertEqual(donor.version, version)
            self.assertEqual(donor.commit, commit)
            self.assertTrue(donor.spdx)


class MockWorker(unittest.TestCase):
    def test_example_worker_module_loads(self):
        path = ROOT / "examples" / "workers" / "extension_sandbox_ref" / "worker.py"
        self.assertTrue(path.is_file())
        text = path.read_text(encoding="utf-8")
        self.assertIn("SPDX-License-Identifier: MIT OR Apache-2.0", text)
        self.assertIn("MockExtensionAdapter", text)


if __name__ == "__main__":
    unittest.main()
