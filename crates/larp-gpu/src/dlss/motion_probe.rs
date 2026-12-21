//! Diagnostics only. The existing camera pass cannot model independent motion
//! of reflected objects. Inspect its coverage while continuing to send the
//! original hit-distance guide to NGX on every evaluation.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use crate::host::HostList;
use crate::rrraw::guides::specular_motion::{self, HitBinding, Inputs, Params};
use crate::rrraw::hit::Camera;
use crate::rrraw::state::BootFrame;

#[derive(Clone, Copy)]
struct Key {
    generation: u64,
    sequence: u64,
    dispatch: u64,
    render: [u32; 2],
}

impl Key {
    fn follows(self, prior: Self, reset: bool) -> bool {
        !reset
            && self.generation == prior.generation
            && self.render == prior.render
            && prior.sequence.checked_add(1) == Some(self.sequence)
            && prior.dispatch.checked_add(1) == Some(self.dispatch)
    }

    fn uv(self, scale: [f32; 2]) -> Option<[f32; 2]> {
        let uv = [
            scale[0] / self.render[0] as f32,
            scale[1] / self.render[1] as f32,
        ];
        uv.iter().all(|v| v.is_finite() && *v != 0.0).then_some(uv)
    }
}

#[derive(Default)]
pub(super) struct Probe {
    last: Mutex<Option<(Key, Camera)>>,
    recorded: AtomicU64,
    skipped: AtomicU64,
}

pub(super) struct Frame<'a> {
    pub frame: BootFrame,
    pub dispatch: u64,
    pub reset: bool,
    pub render: [u32; 2],
    pub camera: Option<Camera>,
    pub scale: [f32; 2],
    pub inputs: Option<Inputs<'a>>,
}

impl Probe {
    pub(super) fn record(&self, list: &HostList, input: Frame<'_>) {
        let result = self.try_record(list, input);
        let count = if result.is_ok() {
            &self.recorded
        } else {
            &self.skipped
        }
        .fetch_add(1, Relaxed)
            + 1;
        if count.is_power_of_two() {
            tracing::info!(
                recorded = self.recorded.load(Relaxed),
                skipped = self.skipped.load(Relaxed),
                result = result.err().unwrap_or("ok"),
                "RR camera motion probe; NGX guide unchanged"
            );
        }
    }

    fn try_record(&self, list: &HostList, input: Frame<'_>) -> Result<(), &'static str> {
        let Frame {
            frame,
            dispatch,
            reset,
            render,
            camera,
            scale,
            inputs,
        } = input;
        let current = camera.ok_or("no synchronized trace camera")?;
        let key = Key {
            generation: frame.generation,
            sequence: frame.sequence,
            dispatch,
            render,
        };
        let motion_scale_uv = key.uv(scale).ok_or("invalid motion scale")?;
        let inputs = inputs.ok_or("no primary motion")?;
        let prior = self
            .last
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .replace((key, current));
        let (_, previous) = prior
            .filter(|(p, _)| key.follows(*p, reset))
            .ok_or("no continuous history")?;
        let params = Params {
            current: &current,
            previous: &previous,
            motion_scale_uv,
            hit_binding: HitBinding::Keep,
        };
        // This records after the regular guides. A failed preflight cannot
        // discard that work, change the feature's history, or switch inputs.
        specular_motion::record(list, inputs, render, params).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_requires_two_adjacent_evaluations_and_pixel_motion_in_the_same_view() {
        let p = Key {
            generation: 1,
            sequence: 10,
            dispatch: 41,
            render: [2000, 832],
        };
        let k = Key {
            sequence: 11,
            dispatch: 42,
            ..p
        };
        assert!(k.follows(p, false));
        assert!(!k.follows(p, true));
        for other in [
            Key { generation: 2, ..k },
            Key { sequence: 12, ..k },
            Key { dispatch: 43, ..k },
            Key {
                render: [2304, 960],
                ..k
            },
        ] {
            assert!(!other.follows(p, false));
        }
        assert_eq!(k.uv([1.0, -1.0]), Some([1.0 / 2000.0, -1.0 / 832.0]));
        for scale in [0.0, f32::NAN, f32::INFINITY] {
            assert_eq!(k.uv([scale, 1.0]), None);
        }
        assert_eq!(
            Key {
                render: [0, 0],
                ..k
            }
            .uv([1.0; 2]),
            None
        );
    }
}
