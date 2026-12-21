import unittest

from guard_display import DisplayLog, SETTINGS, decode


class DisplayGuardTests(unittest.TestCase):
    def test_only_known_settings_with_a_dword_are_decoded(self):
        for guid, name in SETTINGS.items():
            raw = guid + (4).to_bytes(4, "little") + (2).to_bytes(4, "little")
            self.assertEqual(decode(raw), (name, 2))
            self.assertIsNone(decode(raw[:23]))
            self.assertIsNone(decode(bytes(16) + raw[16:]))
            self.assertIsNone(decode(guid + bytes(8)))

    def test_requires_session_and_console_on_for_three_seconds(self):
        log = DisplayLog()
        self.assertFalse(log.try_start(0))
        log.record("session", 1)
        self.assertFalse(log.try_start(log.events[-1]["qpc"] + 30))
        log.record("console", 2)
        self.assertFalse(log.try_start(log.events[-1]["qpc"] + 30))
        log.record("console", 1)
        onset = log.events[-1]["qpc"]
        self.assertFalse(log.try_start(onset + 2.9))
        self.assertTrue(log.try_start(onset + 3.1))
        self.assertFalse(log.changed)

    def test_wake_before_launch_restarts_the_stability_interval(self):
        log = DisplayLog()
        log.record("console", 1)
        log.record("session", 1)
        log.record("session", 0)
        self.assertFalse(log.try_start(log.events[-1]["qpc"] + 30))
        log.record("session", 1)
        wake = log.events[-1]["qpc"]
        self.assertFalse(log.try_start(wake + 2))
        self.assertTrue(log.try_start(wake + 3))
        self.assertFalse(log.changed)

    def test_duplicate_notifications_and_wake_during_capture(self):
        log = DisplayLog()
        log.record("console", 1)
        log.record("session", 1)
        self.assertTrue(log.try_start(log.events[-1]["qpc"] + 3.1))
        log.record("session", 1)
        self.assertFalse(log.changed)
        log.record("session", 0)
        log.record("session", 1)
        self.assertTrue(log.changed)
        self.assertEqual([event["state"] for event in log.events], [1, 1, 0, 1])


if __name__ == "__main__":
    unittest.main()
