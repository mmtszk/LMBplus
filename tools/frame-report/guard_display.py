"""Start a benchmark once the Windows session and console report a stable display."""

import argparse
import ctypes
from datetime import datetime, timezone
import json
from pathlib import Path
import subprocess
import sys
import threading
import time
import uuid

# Windows SDK GUID_SESSION_DISPLAY_STATUS and GUID_CONSOLE_DISPLAY_STATE.
SETTINGS = {
    uuid.UUID("2b84c20e-ad23-4ddf-93db-05ffbd7efca5").bytes_le: "session",
    uuid.UUID("6fe69556-704a-47a0-8f24-c28d936fda47").bytes_le: "console",
}
DISPLAY_ON = 1
PBT_POWERSETTINGCHANGE = 0x8013
DEVICE_NOTIFY_CALLBACK = 2


def decode(data):
    """A POWERBROADCAST_SETTING with a single DWORD payload."""
    if len(data) != 24 or data[:16] not in SETTINGS or int.from_bytes(data[16:20], "little") != 4:
        return None
    return SETTINGS[data[:16]], int.from_bytes(data[20:], "little")


class DisplayLog:
    def __init__(self):
        self.lock = threading.Lock()
        self.status = {}
        self.events = []
        self.started = False
        self.changed = False

    def record(self, name, state):
        with self.lock:
            if self.status.get(name) == state:
                return
            self.status[name] = state
            self.changed |= self.started
            self.events.append({
                "utc": datetime.now(timezone.utc).isoformat(),
                "qpc": time.perf_counter(),
                "source": name,
                "state": state,
            })

    def try_start(self, now):
        with self.lock:
            if not all(self.status.get(name) == DISPLAY_ON for name in SETTINGS.values()):
                return False
            if now - self.events[-1]["qpc"] < 3:
                return False
            self.started = True
            return True


def run_guarded(command, log):
    from ctypes import wintypes

    power = ctypes.WinDLL("powrprof.dll")
    callback = ctypes.WINFUNCTYPE(wintypes.DWORD, ctypes.c_void_p, wintypes.DWORD, ctypes.c_void_p)

    class Subscription(ctypes.Structure):
        _fields_ = [("callback", callback), ("context", ctypes.c_void_p)]

    @callback
    def notify(context, kind, data):
        if kind == PBT_POWERSETTINGCHANGE and data:
            header = ctypes.string_at(data, 20)
            if int.from_bytes(header[16:], "little") == 4:
                event = decode(header + ctypes.string_at(data + 20, 4))
                if event is not None:
                    log.record(*event)
        return 0

    register = power.PowerSettingRegisterNotification
    register.argtypes = [ctypes.c_void_p, wintypes.DWORD, ctypes.POINTER(Subscription),
                         ctypes.POINTER(wintypes.HANDLE)]
    register.restype = wintypes.DWORD
    unregister = power.PowerSettingUnregisterNotification
    unregister.argtypes = [wintypes.HANDLE]
    unregister.restype = wintypes.DWORD
    subscription = Subscription(notify, None)
    handles = []
    try:
        for guid in SETTINGS:
            handle = wintypes.HANDLE()
            status = register(guid, DEVICE_NOTIFY_CALLBACK, ctypes.byref(subscription),
                              ctypes.byref(handle))
            if status:
                raise ctypes.WinError(status)
            handles.append(handle)
        deadline = time.perf_counter() + 15
        while not log.try_start(time.perf_counter()):
            if time.perf_counter() >= deadline:
                raise TimeoutError("Display readiness unconfirmed. Benchmark was not started.")
            time.sleep(0.1)
        return subprocess.run(command, check=False).returncode
    finally:
        for handle in handles:
            status = unregister(handle)
            if status:
                print(f"Display notification cleanup failed ({status})", file=sys.stderr)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("report", type=Path)
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    if sys.platform != "win32" or not args.command:
        parser.error("Provide a benchmark command on Windows.")
    log = DisplayLog()
    result = None
    with args.report.open("x", encoding="utf-8") as output:
        try:
            result = run_guarded(args.command, log)
        finally:
            json.dump({"started": log.started, "exit_code": result, "display_changed": log.changed,
                       "events": log.events}, output, indent=2)
    if log.changed:
        print("Display state changed. Keep this run separate from stable runs.", file=sys.stderr)
    return result


if __name__ == "__main__":
    sys.exit(main())
