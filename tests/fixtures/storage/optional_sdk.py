"""Exercise real SDK libraries while the loader refuses the system SQLite library."""
import ctypes
import json
from pathlib import Path
import sys
import tempfile


class Buffer(ctypes.Structure):
    _fields_ = [("ptr", ctypes.c_void_p), ("len", ctypes.c_size_t)]


class Receiver:
    def __init__(self, library):
        self.library = library
        self.handle = ctypes.c_void_p()
        self.create = library.actrail_kv_receiver_create
        self.create.argtypes = [Buffer, ctypes.POINTER(ctypes.c_void_p), ctypes.POINTER(Buffer)]
        self.create.restype = ctypes.c_int
        self.submit = library.actrail_kv_receiver_submit
        self.submit.argtypes = [ctypes.c_void_p, Buffer, ctypes.POINTER(Buffer)]
        self.submit.restype = ctypes.c_int
        self.destroy = library.actrail_kv_receiver_destroy
        self.destroy.argtypes = [ctypes.c_void_p, ctypes.POINTER(Buffer)]
        self.destroy.restype = ctypes.c_int
        self.free = library.actrail_kv_receiver_buffer_free
        self.free.argtypes = [Buffer]
        self.free.restype = None

    def invoke(self, operation, request=None):
        output = Buffer()
        if request is not None:
            payload = ctypes.create_string_buffer(json.dumps(request).encode())
            data = Buffer(ctypes.cast(payload, ctypes.c_void_p), len(payload.raw) - 1)
            if operation == "create":
                status = self.create(data, ctypes.byref(self.handle), ctypes.byref(output))
            else:
                status = self.submit(self.handle, data, ctypes.byref(output))
        else:
            status = self.destroy(self.handle, ctypes.byref(output))
        try:
            response = json.loads(ctypes.string_at(output.ptr, output.len))
        finally:
            self.free(output)
        return status, response


def main():
    library_dir = Path(sys.argv[1]).resolve()
    # dladdr must find the plugin next to SDK libraries, not next to the Python host.
    libraries = {name: ctypes.CDLL(str(library_dir / f"libactrail_{name}.so"))
                 for name in ("receiver", "analyzer", "reporter")}
    assert "libsqlite3" not in Path("/proc/self/maps").read_text()
    try:
        ctypes.CDLL("libsqlite3.so.0")
    except OSError:
        pass
    else:
        raise AssertionError("test loader did not block SQLite")
    with tempfile.TemporaryDirectory() as directory:
        receiver = Receiver(libraries["receiver"])
        status, response = receiver.invoke("create", {
            "schema_version": 1, "base_dir": directory,
            "config_toml": '[storage]\nbackend = "ndjson"\n',
        })
        assert status == 0, response
        status, response = receiver.invoke("submit", {
            "schema_version": 1,
            "payload": {"model": "test", "messages": [{"role": "user", "content": "hello"}]},
            "comparison": {"endpoint_key": "optional-sqlite"},
        })
        assert status == 0, response
        status, response = receiver.invoke("destroy")
        assert status == 0, response
        assert list(Path(directory).rglob("*.ndjson")), "NDJSON record was not persisted"
        assert "libsqlite3" not in Path("/proc/self/maps").read_text()
        status, response = receiver.invoke("create", {
            "schema_version": 1, "base_dir": directory,
            "config_toml": '[storage]\nbackend = "sqlite"\n',
        })
        assert status != 0, response
        assert "SQLite plugin" in json.dumps(response), response
    print("PASS: SDK loads, NDJSON persists, unavailable SQLite returns an initialization error")


if __name__ == "__main__":
    main()
