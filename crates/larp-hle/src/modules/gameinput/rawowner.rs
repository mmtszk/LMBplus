//! Who gets the process's raw mouse input, and when the layer's own raw-input
//! thread (`super::mouse`) takes it back.
//!
//! Windows keeps one raw mouse target per process. An overlay can redirect it
//! onto the game window or a helper window of its own and never give it back,
//! which left the mouse look on the title's once-a-frame message pump. Ported
//! from VODKA `ff08ad6` and `e9debac` (skuza-oss/vodka#4069 by @Gaetarra,
//! GPL-3.0-or-later).

/// The raw-input thread's timer (on its own window) and period for checking it
/// still owns the mouse's raw input.
pub(super) const RAW_OWNER_TIMER: usize = 1;
pub(super) const RAW_OWNER_CHECK_MS: u32 = 1000;
/// Consecutive 1 s checks allowed to reclaim raw mouse input before treating
/// contention as persistent and handing over permanently to the game window.
const RAW_OWNER_RECLAIM_MAX_STREAK: u8 = 3;
/// Consecutive healthy ticks owning raw mouse input before clearing the reclaim
/// streak so repeated transient overlay takeovers keep recovering.
const RAW_OWNER_HEALTHY_RESET_TICKS: u8 = 2;

/// Where the process's mouse raw input (generic desktop page 1, usage 2) goes,
/// relative to the raw-input thread's window.
#[derive(Debug, PartialEq, Eq)]
enum MouseOwner {
    Ours,
    /// Another window (its handle; 0: no target, the input follows the focus).
    Other(usize),
    /// No registration for the mouse at all.
    Unregistered,
}

fn mouse_owner(devices: &[windows_sys::Win32::UI::Input::RAWINPUTDEVICE], ours: *mut std::ffi::c_void) -> MouseOwner {
    match devices.iter().find(|d| d.usUsagePage == 0x01 && d.usUsage == 0x02) {
        Some(d) if d.hwndTarget == ours => MouseOwner::Ours,
        Some(d) => MouseOwner::Other(d.hwndTarget as usize),
        None => MouseOwner::Unregistered,
    }
}

/// The process's raw-input registrations (`None`: could not be read).
fn registered_raw_devices() -> Option<Vec<windows_sys::Win32::UI::Input::RAWINPUTDEVICE>> {
    use windows_sys::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER;
    use windows_sys::Win32::UI::Input::{GetRegisteredRawInputDevices, RAWINPUTDEVICE};
    let mut list = vec![RAWINPUTDEVICE::default(); 8];
    for _ in 0..3 {
        let mut count = list.len() as u32;
        // SAFETY: `list` has room for `count` entries of the size given.
        let got = unsafe { GetRegisteredRawInputDevices(list.as_mut_ptr(), &mut count, size_of::<RAWINPUTDEVICE>() as u32) };
        if got != u32::MAX {
            list.truncate(got as usize);
            return Some(list);
        }
        let short = std::io::Error::last_os_error().raw_os_error() == Some(ERROR_INSUFFICIENT_BUFFER as i32);
        if !short || count as usize <= list.len() {
            return None;
        }
        list.resize(count as usize, RAWINPUTDEVICE::default());
    }
    None
}

fn window_class(hwnd: usize) -> String {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetClassNameW;
    let mut buf = [0u16; 128];
    // SAFETY: a plain query into a local buffer; a stale handle just fails (0).
    let n = unsafe { GetClassNameW(hwnd as *mut std::ffi::c_void, buf.as_mut_ptr(), buf.len() as i32) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

fn window_alive(hwnd: usize) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::IsWindow;
    // SAFETY: a plain handle validity query; invalid/stale handles return 0.
    hwnd != 0 && unsafe { IsWindow(hwnd as *mut std::ffi::c_void) } != 0
}

#[derive(Debug, PartialEq, Eq)]
enum OwnerAction {
    /// We still own raw mouse input; keep the dedicated thread active.
    Keep,
    /// Pause the dedicated thread without re-registering while unfocused or
    /// parked for another live window that currently owns raw mouse input.
    Wait,
    /// Re-register our dedicated `HWND_MESSAGE` window and resume.
    Reclaim,
    /// Hand over permanently and exit the dedicated thread.
    Yield,
}

#[derive(Default)]
pub(super) struct ReclaimState {
    streak: u8,
    healthy_ticks: u8,
    /// Foreign window we parked for after it took raw mouse input. While it
    /// stays alive (`IsWindow`), we never fight it; if it is destroyed (such
    /// as an ephemeral overlay helper window), we can reclaim once focused.
    parked_foreign: Option<usize>,
}

impl ReclaimState {
    fn step(
        &mut self,
        owner: &MouseOwner,
        game_window: usize,
        game_focused: bool,
        is_window: impl Fn(usize) -> bool,
    ) -> OwnerAction {
        match *owner {
            MouseOwner::Ours => {
                self.parked_foreign = None;
                if self.streak > 0 {
                    self.healthy_ticks = self.healthy_ticks.saturating_add(1);
                    if self.healthy_ticks >= RAW_OWNER_HEALTHY_RESET_TICKS {
                        self.streak = 0;
                        self.healthy_ticks = 0;
                    }
                }
                return OwnerAction::Keep;
            }
            MouseOwner::Other(0) => {
                self.parked_foreign = None;
                return OwnerAction::Yield;
            }
            _ => {}
        }

        // Without a known game window we cannot safely check focus or tell the
        // title's window from another component: hand over immediately.
        if game_window == 0 {
            self.parked_foreign = None;
            return OwnerAction::Yield;
        }

        // Stay parked while a foreign window that took raw input is still alive,
        // even if the title registered `game_window` once in the meantime.
        // An overlay that unregistered the mouse is done with it, window or not:
        // nobody else would register it again.
        if let Some(foreign) = self.parked_foreign
            && *owner != MouseOwner::Unregistered
            && is_window(foreign)
        {
            self.healthy_ticks = 0;
            return OwnerAction::Wait;
        }

        match *owner {
            MouseOwner::Other(hwnd) if hwnd != game_window => {
                self.healthy_ticks = 0;
                self.parked_foreign = Some(hwnd);
                if is_window(hwnd) {
                    OwnerAction::Wait
                } else {
                    self.reclaim_when_focused(game_focused)
                }
            }
            MouseOwner::Other(_) => {
                self.healthy_ticks = 0;
                self.reclaim_when_focused(game_focused)
            }
            MouseOwner::Unregistered => {
                self.healthy_ticks = 0;
                if self.parked_foreign.is_some() {
                    self.reclaim_when_focused(game_focused)
                } else {
                    OwnerAction::Yield
                }
            }
            MouseOwner::Ours => unreachable!(),
        }
    }

    fn reclaim_when_focused(&mut self, game_focused: bool) -> OwnerAction {
        if !game_focused {
            return OwnerAction::Wait;
        }
        if self.streak >= RAW_OWNER_RECLAIM_MAX_STREAK {
            self.parked_foreign = None;
            return OwnerAction::Yield;
        }
        self.parked_foreign = None;
        self.streak += 1;
        OwnerAction::Reclaim
    }
}

/// What the raw-input thread does after a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hold {
    /// The mouse's raw input comes to its window.
    Ours,
    /// It does not now: the game window stands in, and the thread checks again.
    Paused,
    /// Windows did not say: as before.
    Unknown,
    /// It is given up for good: the game window takes over and the thread ends.
    Lost,
}

/// Checks who owns the mouse's raw input and takes it back for the window
/// `ours` where [`ReclaimState`] says so: never from a live foreign window or
/// without focus, and at most [`RAW_OWNER_RECLAIM_MAX_STREAK`] times in a row.
pub(super) fn check(ours: *mut std::ffi::c_void, game_window: usize, state: &mut ReclaimState) -> Hold {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    // SAFETY: a plain query.
    let game_focused = game_window != 0 && unsafe { GetForegroundWindow() } as usize == game_window;
    check_for(ours, game_window, game_focused, state)
}

fn check_for(ours: *mut std::ffi::c_void, game_window: usize, game_focused: bool, state: &mut ReclaimState) -> Hold {
    use windows_sys::Win32::UI::Input::{RAWINPUTDEVICE, RIDEV_INPUTSINK, RegisterRawInputDevices};
    let Some(devices) = registered_raw_devices() else { return Hold::Unknown };
    let owner = mouse_owner(&devices, ours);
    let parked = state.parked_foreign;
    match state.step(&owner, game_window, game_focused, window_alive) {
        OwnerAction::Keep => Hold::Ours,
        OwnerAction::Wait => {
            if state.parked_foreign != parked
                && let Some(hwnd) = state.parked_foreign
            {
                tracing::info!(
                    target_window = format_args!("{hwnd:#x}"),
                    class = %window_class(hwnd),
                    "mouse: another component took the raw mouse input; the Raw Input thread pauses until it lets go"
                );
            }
            Hold::Paused
        }
        OwnerAction::Reclaim => {
            let rid = RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x02, dwFlags: RIDEV_INPUTSINK, hwndTarget: ours };
            // SAFETY: one mouse registration, for this thread's own window.
            if unsafe { RegisterRawInputDevices(&rid, 1, size_of::<RAWINPUTDEVICE>() as u32) } == 0 {
                tracing::warn!(
                    error = %std::io::Error::last_os_error(),
                    "mouse: could not take the raw mouse input back; falling back to title HWND"
                );
                return Hold::Lost;
            }
            tracing::info!(?owner, attempt = state.streak, "mouse: the Raw Input thread took the raw mouse input back");
            Hold::Ours
        }
        OwnerAction::Yield => {
            let class = match owner {
                MouseOwner::Other(hwnd) => window_class(hwnd),
                _ => String::new(),
            };
            tracing::warn!(
                ?owner,
                class,
                reclaims = state.streak,
                "mouse: another component keeps the raw mouse input; the Raw Input thread stops, falling back to title HWND"
            );
            Hold::Lost
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message_window() -> *mut std::ffi::c_void {
        use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, HWND_MESSAGE};
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // SAFETY: a NUL-terminated system class name; no parent but the message root.
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert!(!hwnd.is_null());
        hwnd
    }

    /// Registers (or with `RIDEV_REMOVE` and no window, removes) the mouse.
    fn register_mouse(hwnd: *mut std::ffi::c_void, flags: u32) -> bool {
        use windows_sys::Win32::UI::Input::{RAWINPUTDEVICE, RegisterRawInputDevices};
        let rid = RAWINPUTDEVICE { usUsagePage: 0x01, usUsage: 0x02, dwFlags: flags, hwndTarget: hwnd };
        // SAFETY: one entry, for a window of this process (or none to remove).
        unsafe { RegisterRawInputDevices(&rid, 1, size_of::<RAWINPUTDEVICE>() as u32) != 0 }
    }

    #[test]
    fn reclaim_state_recovers_game_window_and_ephemeral_foreign_takeover() {
        let game = 0x2000usize;
        let ephemeral = 0x9000usize;
        let other_foreign = 0xA000usize;
        let mut state = ReclaimState::default();

        // While the game window is unfocused (e.g. overlay holds focus), wait without burning streak.
        assert_eq!(state.step(&MouseOwner::Other(game), game, false, |_| true), OwnerAction::Wait);
        assert_eq!(state.step(&MouseOwner::Other(game), game, false, |_| true), OwnerAction::Wait);
        assert_eq!(state.streak, 0);

        // Once focused again, reclaim succeeds and resets after sustained ownership.
        assert_eq!(state.step(&MouseOwner::Other(game), game, true, |_| true), OwnerAction::Reclaim);
        assert_eq!(state.streak, 1);
        assert_eq!(state.step(&MouseOwner::Ours, game, true, |_| true), OwnerAction::Keep);
        assert_eq!(state.streak, 1);
        assert_eq!(state.step(&MouseOwner::Ours, game, true, |_| true), OwnerAction::Keep);
        assert_eq!(state.streak, 0);

        // A live foreign window parks politely, even if `window_message` temporarily re-registers
        // `game` while the foreign window stays open.
        assert_eq!(
            state.step(&MouseOwner::Other(ephemeral), game, true, |h| h == ephemeral),
            OwnerAction::Wait
        );
        assert_eq!(state.parked_foreign, Some(ephemeral));
        assert_eq!(
            state.step(&MouseOwner::Other(game), game, true, |h| h == ephemeral),
            OwnerAction::Wait
        );

        // Once the ephemeral foreign window is destroyed, wait if unfocused, then reclaim on focus.
        assert_eq!(state.step(&MouseOwner::Unregistered, game, false, |_| false), OwnerAction::Wait);
        assert_eq!(state.parked_foreign, Some(ephemeral));
        assert_eq!(state.step(&MouseOwner::Unregistered, game, true, |_| false), OwnerAction::Reclaim);
        assert_eq!(state.parked_foreign, None);
        assert_eq!(state.streak, 1);
        assert_eq!(state.step(&MouseOwner::Ours, game, true, |_| false), OwnerAction::Keep);
        assert_eq!(state.step(&MouseOwner::Ours, game, true, |_| false), OwnerAction::Keep);
        assert_eq!(state.streak, 0);

        // If a destroyed foreign window is replaced by another live foreign window, stay parked.
        assert_eq!(
            state.step(&MouseOwner::Other(ephemeral), game, true, |h| h == ephemeral),
            OwnerAction::Wait
        );
        assert_eq!(
            state.step(&MouseOwner::Other(other_foreign), game, true, |h| h == other_foreign),
            OwnerAction::Wait
        );
        assert_eq!(state.parked_foreign, Some(other_foreign));
        assert_eq!(state.streak, 0);

        // An overlay that lets the mouse go but keeps its window open: reclaim once focused.
        let mut kept_open = ReclaimState::default();
        assert_eq!(kept_open.step(&MouseOwner::Other(ephemeral), game, true, |_| true), OwnerAction::Wait);
        assert_eq!(kept_open.step(&MouseOwner::Unregistered, game, false, |_| true), OwnerAction::Wait);
        assert_eq!(kept_open.step(&MouseOwner::Unregistered, game, true, |_| true), OwnerAction::Reclaim);
        assert_eq!(kept_open.streak, 1);

        // Persistent contention on the game window yields once the streak cap is reached.
        let mut contend = ReclaimState::default();
        for expected in 1..=RAW_OWNER_RECLAIM_MAX_STREAK {
            assert_eq!(
                contend.step(&MouseOwner::Other(game), game, true, |_| false),
                OwnerAction::Reclaim
            );
            assert_eq!(contend.streak, expected);
        }
        assert_eq!(contend.step(&MouseOwner::Other(game), game, true, |_| false), OwnerAction::Yield);

        // Null target, unknown game window, and unparked unregistration still yield immediately.
        let mut fresh = ReclaimState::default();
        assert_eq!(fresh.step(&MouseOwner::Other(0), game, true, |_| true), OwnerAction::Yield);
        assert_eq!(fresh.step(&MouseOwner::Other(ephemeral), 0, true, |_| true), OwnerAction::Yield);
        assert_eq!(fresh.step(&MouseOwner::Other(game), 0, false, |_| true), OwnerAction::Yield);
        assert_eq!(fresh.step(&MouseOwner::Unregistered, game, true, |_| true), OwnerAction::Yield);
    }

    /// Live Win32 check: waits while unfocused, reclaims a redirect to the game window on focus,
    /// parks without stealing while a foreign window is alive and owns the mouse, and reclaims once
    /// it is destroyed.
    #[test]
    fn live_raw_mouse_reclaim_recovers_game_window_and_ephemeral_foreign_window() {
        use windows_sys::Win32::UI::Input::{RIDEV_INPUTSINK, RIDEV_REMOVE};
        use windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow;
        let (ours, game, ephemeral) = (message_window(), message_window(), message_window());
        let owner = || mouse_owner(&registered_raw_devices().unwrap(), ours);
        let mut state = ReclaimState::default();
        let mut check = |focused| check_for(ours, game as usize, focused, &mut state);

        assert!(register_mouse(ours, RIDEV_INPUTSINK));
        assert_eq!(check(true), Hold::Ours);

        // 1. Redirected onto the game window.
        assert!(register_mouse(game, 0));
        assert_eq!(check(false), Hold::Paused);
        assert_eq!(owner(), MouseOwner::Other(game as usize));
        assert_eq!(check(true), Hold::Ours);
        assert_eq!(owner(), MouseOwner::Ours);

        // 2. A live foreign window keeps it, also after the game window registered once.
        assert!(register_mouse(ephemeral, RIDEV_INPUTSINK));
        assert_eq!(check(true), Hold::Paused);
        assert_eq!(owner(), MouseOwner::Other(ephemeral as usize));
        assert!(register_mouse(game, 0));
        assert_eq!(check(true), Hold::Paused);
        assert_eq!(owner(), MouseOwner::Other(game as usize));

        // 3. The foreign window closes.
        // SAFETY: made above, on this thread.
        unsafe { DestroyWindow(ephemeral) };
        assert_eq!(check(true), Hold::Ours);
        assert_eq!(owner(), MouseOwner::Ours);

        // 4. Taken by nobody in particular: handed over for good.
        assert!(register_mouse(std::ptr::null_mut(), RIDEV_REMOVE));
        assert_eq!(owner(), MouseOwner::Unregistered);
        assert_eq!(check(true), Hold::Lost);
        // SAFETY: made above, on this thread.
        unsafe {
            DestroyWindow(ours);
            DestroyWindow(game);
        }
    }
}
