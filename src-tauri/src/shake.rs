use std::collections::VecDeque;

pub const SHAKE_WINDOW_MS: u64 = 480;
pub const SHAKE_COOLDOWN_MS: u64 = 1200;

#[derive(Debug, Clone, Default)]
struct AxisTracker {
    initialized: bool,
    anchor_pos: i32,
    extreme_pos: i32,
    dir: i8, // -1, 0, or 1
    last_sample_ms: u64,
    reversal_times: VecDeque<u64>,
}

impl AxisTracker {
    fn reset(&mut self) {
        self.initialized = false;
        self.anchor_pos = 0;
        self.extreme_pos = 0;
        self.dir = 0;
        self.reversal_times.clear();
    }

    fn feed(&mut self, pos: i32, now_ms: u64, threshold_px: i32) -> usize {
        if !self.initialized || now_ms.saturating_sub(self.last_sample_ms) > SHAKE_WINDOW_MS {
            self.initialized = true;
            self.anchor_pos = pos;
            self.extreme_pos = pos;
            self.dir = 0;
            self.last_sample_ms = now_ms;
            self.reversal_times.clear();
            return 0;
        }

        self.last_sample_ms = now_ms;
        while let Some(&front) = self.reversal_times.front() {
            if now_ms.saturating_sub(front) > SHAKE_WINDOW_MS {
                self.reversal_times.pop_front();
            } else {
                break;
            }
        }

        match self.dir {
            0 => {
                let delta = pos - self.anchor_pos;
                if delta.abs() >= threshold_px {
                    self.dir = if delta > 0 { 1 } else { -1 };
                    self.extreme_pos = pos;
                }
            }
            1 => {
                if pos > self.extreme_pos {
                    self.extreme_pos = pos;
                } else if self.extreme_pos - pos >= threshold_px {
                    self.reversal_times.push_back(now_ms);
                    self.anchor_pos = self.extreme_pos;
                    self.extreme_pos = pos;
                    self.dir = -1;
                }
            }
            _ => {
                if pos < self.extreme_pos {
                    self.extreme_pos = pos;
                } else if pos - self.extreme_pos >= threshold_px {
                    self.reversal_times.push_back(now_ms);
                    self.anchor_pos = self.extreme_pos;
                    self.extreme_pos = pos;
                    self.dir = 1;
                }
            }
        }

        self.reversal_times.len()
    }
}

/// Pure, hook-free mouse shake state machine.
/// Detects rapid horizontal or vertical back-and-forth cursor reversals within `480ms`
/// with a `1200ms` post-trigger cooldown.
#[derive(Debug, Clone)]
pub struct ShakeDetector {
    pub shake_enabled: bool,
    pub require_mouse_down: bool,
    pub sensitivity: f32,
    pub min_reversals: u32,
    x_axis: AxisTracker,
    y_axis: AxisTracker,
    last_trigger_ms: Option<u64>,
}

impl Default for ShakeDetector {
    fn default() -> Self {
        Self::new(true, true, 0.65, 3)
    }
}

impl ShakeDetector {
    pub fn new(
        shake_enabled: bool,
        require_mouse_down: bool,
        sensitivity: f32,
        min_reversals: u32,
    ) -> Self {
        Self {
            shake_enabled,
            require_mouse_down,
            sensitivity,
            min_reversals: min_reversals.clamp(2, 8),
            x_axis: AxisTracker::default(),
            y_axis: AxisTracker::default(),
            last_trigger_ms: None,
        }
    }

    pub fn sync_config(
        &mut self,
        shake_enabled: bool,
        require_mouse_down: bool,
        sensitivity: f32,
        min_reversals: u32,
    ) {
        self.shake_enabled = shake_enabled;
        self.require_mouse_down = require_mouse_down;
        self.sensitivity = sensitivity;
        self.min_reversals = min_reversals.clamp(2, 8);
    }

    /// Minimum pixel swing per reversal stroke, scaled inversely by `sensitivity`.
    pub fn amplitude_threshold_px(&self) -> i32 {
        let norm = if self.sensitivity > 1.0 {
            (self.sensitivity / 100.0).clamp(0.1, 1.0)
        } else {
            self.sensitivity.clamp(0.1, 1.0)
        };
        // At norm=0.65 -> ~41 px; at norm=1.0 -> 20 px; at norm=0.2 -> 72 px
        (85.0 - 65.0 * norm).round().clamp(16.0, 120.0) as i32
    }

    pub fn reset(&mut self) {
        self.x_axis.reset();
        self.y_axis.reset();
    }

    /// Feeds one 60Hz cursor sample. Returns `Some((x, y))` when a valid shake gesture triggers.
    pub fn sample(
        &mut self,
        x: i32,
        y: i32,
        now_ms: u64,
        button_active: bool,
    ) -> Option<(i32, i32)> {
        if !self.shake_enabled {
            self.reset();
            return None;
        }

        if self.require_mouse_down && !button_active {
            self.reset();
            return None;
        }

        if let Some(prev_trigger) = self.last_trigger_ms {
            if now_ms.saturating_sub(prev_trigger) < SHAKE_COOLDOWN_MS {
                return None;
            }
        }

        let threshold = self.amplitude_threshold_px();
        let rev_x = self.x_axis.feed(x, now_ms, threshold);
        let rev_y = self.y_axis.feed(y, now_ms, threshold);
        let needed = self.min_reversals.max(2) as usize;

        if rev_x >= needed || rev_y >= needed {
            self.last_trigger_ms = Some(now_ms);
            self.reset();
            return Some((x, y));
        }

        None
    }
}

/// Spawns the lightweight 60Hz Win32 `GetCursorPos` + `GetAsyncKeyState` polling loop on Windows.
/// Uses zero `SetWindowsHookEx` / `WH_MOUSE_LL` hooks so antivirus/EDR suites never flag the binary.
#[cfg(target_os = "windows")]
pub fn spawn_windows_shake_poller(app: tauri::AppHandle, state: crate::SharedShelfState) {
    use std::thread;
    use std::time::{Duration, Instant};
    use tauri::{Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Position, Size};
    use windows::Win32::{
        Foundation::POINT,
        UI::{
            Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_SHIFT},
            WindowsAndMessaging::{
                GetCursorPos, GetSystemMetrics, SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN,
                SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
            },
        },
    };

    thread::spawn(move || {
        let boot = Instant::now();
        let mut detector = ShakeDetector::default();

        loop {
            thread::sleep(Duration::from_millis(16));

            if let Ok(cfg) = state.current_config() {
                detector.sync_config(
                    cfg.shake_enabled,
                    cfg.require_mouse_down,
                    cfg.sensitivity,
                    cfg.min_reversals,
                );
            }

            if !detector.shake_enabled {
                continue;
            }

            let mut pt = POINT { x: 0, y: 0 };
            let cursor_ok = unsafe { GetCursorPos(&mut pt).is_ok() };
            if !cursor_ok {
                continue;
            }

            let lbutton_down =
                unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 };
            let shift_down = unsafe { (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0 };
            let button_active = lbutton_down || shift_down;

            let now_ms = boot.elapsed().as_millis() as u64;
            if let Some((cx, cy)) = detector.sample(pt.x, pt.y, now_ms, button_active) {
                let Ok((snapshot, payload)) = state.record_shake_summon(cx, cy) else {
                    continue;
                };

                if let Some(win) = app.get_webview_window("main") {
                    let vx = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
                    let vy = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
                    let mut vw = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
                    let mut vh = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) };
                    if vw <= 0 || vh <= 0 {
                        vw = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(800);
                        vh = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(600);
                    }

                    let win_w = 440i32;
                    let win_h = 640i32;
                    let target_x = (cx - win_w / 2).clamp(vx + 8, (vx + vw - win_w - 8).max(vx + 8));
                    let target_y = (cy - 72).clamp(vy + 8, (vy + vh - win_h - 8).max(vy + 8));

                    let _ = win.set_min_size(Some(Size::Logical(LogicalSize::new(360.0, 480.0))));
                    let _ = win.set_size(Size::Physical(PhysicalSize::new(
                        win_w as u32,
                        win_h as u32,
                    )));
                    let _ = win.set_position(Position::Physical(PhysicalPosition::new(
                        target_x, target_y,
                    )));
                    let _ = win.show();
                    let _ = win.set_always_on_top(true);
                    let _ = win.set_focus();
                }

                let _ = app.emit("shake-summoned", &payload);
                let _ = app.emit("shelf-updated", &snapshot);
            }
        }
    });
}

#[cfg(not(target_os = "windows"))]
pub fn spawn_windows_shake_poller(_app: tauri::AppHandle, _state: crate::SharedShelfState) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triggers_on_three_rapid_horizontal_reversals_when_mouse_held() {
        let mut det = ShakeDetector::new(true, true, 0.65, 3);
        assert_eq!(det.sample(200, 300, 0, true), None);
        // Move right +100px
        assert_eq!(det.sample(300, 302, 60, true), None);
        // Reversal #1: move left -110px
        assert_eq!(det.sample(190, 298, 140, true), None);
        // Reversal #2: move right +120px
        assert_eq!(det.sample(310, 305, 220, true), None);
        // Reversal #3: move left -120px -> fires!
        assert_eq!(det.sample(190, 300, 310, true), Some((190, 300)));
    }

    #[test]
    fn ignores_shake_when_mouse_not_down_if_require_mouse_down_enabled() {
        let mut det = ShakeDetector::new(true, true, 0.65, 3);
        assert_eq!(det.sample(200, 300, 0, false), None);
        assert_eq!(det.sample(320, 300, 70, false), None);
        assert_eq!(det.sample(180, 300, 140, false), None);
        assert_eq!(det.sample(320, 300, 210, false), None);
        assert_eq!(det.sample(180, 300, 280, false), None);
    }

    #[test]
    fn ignores_long_unidirectional_drag_and_micro_jitter() {
        let mut det = ShakeDetector::new(true, false, 0.65, 3);
        // Smooth drag across 1000px in one direction
        for step in 0..20 {
            assert_eq!(
                det.sample(100 + step * 50, 250 + step * 10, step as u64 * 20, false),
                None
            );
        }
        // Micro-jitter +- 6px (below amplitude threshold)
        for step in 0..12 {
            let x = if step % 2 == 0 { 500 } else { 506 };
            assert_eq!(det.sample(x, 400, 1000 + step * 25, false), None);
        }
    }

    #[test]
    fn enforces_1200ms_post_trigger_cooldown_and_vertical_shake() {
        let mut det = ShakeDetector::new(true, false, 0.7, 3);
        // Vertical shake #1 triggers at t=260ms
        det.sample(400, 200, 0, false);
        det.sample(400, 310, 60, false);
        det.sample(400, 190, 130, false);
        det.sample(400, 315, 200, false);
        assert_eq!(det.sample(400, 185, 260, false), Some((400, 185)));

        // Immediate second shake at t=500..750ms (< 260 + 1200 = 1460ms) is suppressed
        det.sample(400, 200, 500, false);
        det.sample(400, 320, 560, false);
        det.sample(400, 180, 620, false);
        det.sample(400, 320, 680, false);
        assert_eq!(det.sample(400, 180, 740, false), None);

        // After cooldown (t >= 1500ms), triggers cleanly again
        det.sample(400, 200, 1500, false);
        det.sample(400, 320, 1570, false);
        det.sample(400, 180, 1640, false);
        det.sample(400, 320, 1710, false);
        assert_eq!(det.sample(400, 180, 1780, false), Some((400, 180)));
    }
}
