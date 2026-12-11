//! The browser relay drives race-start barriers across animation frames.

use crate::*;
use crate::netplay::{BarrierJob, NetStart};

#[cfg(target_arch = "wasm32")]
impl App {
    /// Start a network race without blocking the JavaScript event loop. The host's `0xB3`/`0xBD`
    /// rounds are exchanged by [`Self::net_start_step`] and [`Self::net_barrier_pump`] on later
    /// frames; the native `net_playgame`/`net_launch_sync` loops cannot run in a browser.
    pub(crate) fn net_start_begin(&mut self) {
        if self.net.start.is_some() {
            return;
        }
        let Some((me, host)) = self.net.session.as_ref().filter(|n| n.established()).and_then(|n| Some((n.my_slot()?, n.is_host()))) else {
            return;
        };
        if host {
            // The browser build has no UDP listener, so this path cannot be reached; a native host
            // keeps the blocking sequence.
            tracing::warn!(target: "netplay", "a browser cannot host the race start");
            return;
        }
        let me = me as u32;
        // PLAYGAME step 2 saves the own `.READY` before clearing and sending it (0x50CF0C
        // `setne bl`); the send after the first barrier is this saved value, not a bare yes
        let ready = self.net.session.as_ref().is_some_and(|n| n.slots.slot[me as usize].ready);
        if let Some(n) = self.net.session.as_mut() {
            n.send_slot_records(&[nfs_net::slots::ready_record(me, false)]);
            n.request_start();
        }
        self.net.start = Some(NetStart::Release { me, ready });
        tracing::info!(target: "netplay", "browser network start: waiting for the host's 0xB3");
    }

    fn net_start_abort(&mut self) {
        self.net.start = None;
        self.net.start_ready = false;
        self.net.barriers.clear();
        if let Some(n) = self.net.session.as_mut() {
            n.abort_race();
        }
        self.bind_lists();
    }

    /// One frame of the browser's PLAYGAME/launch sequence. Never sleeps: a barrier's `0xBD` round
    /// has to reach the WebSocket's `onmessage` handler, which only runs when this returns.
    pub(crate) fn net_start_step(&mut self) {
        if self.net.start.is_none() {
            return;
        }
        if self.net.session.as_ref().is_none_or(|n| !n.established()) {
            self.net.start = None;
            self.net.barriers.clear();
            return;
        }
        let mut next: Option<NetStart> = None;
        let mut launch_send = false;
        let mut done = false;
        let mut abort = false;
        // The first barrier passed: the saved `.READY` (0x50CFF1's `bl`) goes out in step 7, after
        // the session borrow is dropped — step 5's missing-car notice raises a dialog of its own.
        let mut ready_send: Option<(u32, bool)> = None;
        {
            let Some(state) = self.net.start.as_mut() else { return };
            let Some(n) = self.net.session.as_mut().filter(|n| n.established()) else { return };
            let _ = n.poll_lobby();
            match state {
                NetStart::Release { me, ready } => {
                    if n.start_released() {
                        match n.barrier_begin() {
                            Some(run) => next = Some(NetStart::Play1 { run, me: *me, ready: *ready }),
                            None => abort = true,
                        }
                    }
                }
                NetStart::Play1 { run, me, ready } => match n.barrier_poll(run) {
                    Some(true) => ready_send = Some((*me, *ready)),
                    Some(false) => abort = true,
                    None => {}
                },
                NetStart::Play2 { run } => match n.barrier_poll(run) {
                    // 0x50D230…0x50D251: any room player whose `.READY` is 0 clears the latch —
                    // the abort arm. The host runs the same check behind its own copy of this
                    // barrier; a player it has retired has already left `net+0xE5` (the
                    // barrier's mask reads `in_race` afresh), so a still-listed one can only
                    // have cleared its flag after the host's press gate read it as set.
                    Some(true) => {
                        if n.room.players.iter().any(|p| !usize::try_from(p.id).ok().and_then(|i| n.slots.slot.get(i)).is_some_and(|s| s.ready)) {
                            tracing::info!(target: "netplay", "browser network start: a room player is not ready (0x50D28E) — back to the lobby");
                            abort = true;
                        } else {
                            next = Some(NetStart::LaunchBegin);
                        }
                    }
                    Some(false) => abort = true,
                    None => {}
                },
                NetStart::LaunchBegin => match n.barrier_begin() {
                    // 0x48D3D0's own barrier; the reset and the launch records wait for it.
                    Some(run) => next = Some(NetStart::LaunchFirst { run }),
                    None => abort = true,
                },
                NetStart::LaunchFirst { run } => match n.barrier_poll(run) {
                    Some(true) => launch_send = true,
                    Some(false) => abort = true,
                    None => {}
                },
                NetStart::Launch { run } => match n.barrier_poll(run) {
                    Some(true) => done = true,
                    Some(false) => abort = true,
                    None => {}
                },
            }
        }
        if abort {
            tracing::info!(target: "netplay", "browser network start: a barrier failed — back to the lobby");
            self.net_start_abort();
            return;
        }
        if let Some((me, mut ready)) = ready_send {
            // 0x50D0C5…0x50D0E9: a machine that was ready checks every room player's car; the
            // first one this install lacks raises 814 (0x50D107) and clears the flag, which is
            // what a host that is not ready does at 0x50D169…0x50D17B
            if ready && self.net_missing_car_notice() {
                ready = false;
            }
            let Some(n) = self.net.session.as_mut().filter(|n| n.established()) else {
                self.net_start_abort();
                return;
            };
            n.send_slot_records(&[nfs_net::slots::ready_record(me, ready)]);
            match n.barrier_begin() {
                Some(run) => self.net.start = Some(NetStart::Play2 { run }),
                None => self.net_start_abort(),
            }
            return;
        }
        if launch_send {
            match self.net_launch_send_records() {
                Some(run) => self.net.start = Some(NetStart::Launch { run }),
                None => self.net_start_abort(),
            }
            return;
        }
        if done {
            self.net.start = None;
            self.net_launch_finish();
            self.net.start_ready = true;
            return;
        }
        if let Some(next) = next {
            self.net.start = Some(next);
        }
    }

    /// Advance the load and race-go barrier jobs the browser did not wait for. The host's phases
    /// depend on this machine's `0xBD`s, so it keeps answering them after `start_race` returns.
    pub(crate) fn net_barrier_pump(&mut self) {
        let Some(mut n) = self.net.session.take() else { return };
        loop {
            let done = {
                let Some(job) = self.net.barriers.front_mut() else { break };
                match job {
                    BarrierJob::Load(run) => n.barrier_poll(run).is_some(),
                    BarrierJob::Go { runs, index } => match n.barrier_poll(&mut runs[*index]) {
                        Some(true) => {
                            *index += 1;
                            if *index >= runs.len() {
                                // 0x4153AE: the `0xC5` request after the three barriers, then
                                // `wait_go` is the race frame's own wait (the `go_hold` check).
                                n.request_go();
                                true
                            } else {
                                false
                            }
                        }
                        Some(false) => true,
                        None => false,
                    },
                }
            };
            let _ = n.poll_lobby();
            if done {
                self.net.barriers.pop_front();
            } else {
                break;
            }
        }
        self.net.session = Some(n);
    }

    /// The frame hook: let the WebSocket deliver, answer any barrier, then either start the race
    /// (the launch barrier passed) or advance the start sequence. Called from `events.rs` before
    /// the window event's own handling.
    pub(crate) fn net_wasm_step(&mut self, event_loop: &LoopCtl) {
        if self.net.session.is_none() {
            self.net.barriers.clear();
            self.net.start = None;
            self.net.start_ready = false;
            return;
        }
        let go_hold = self.net.session.as_mut().is_some_and(|n| n.go_hold());
        // In a running race the frame's own `net_step` polls with the real tick; polling here with
        // tick 0 would feed car states into the wrong exchange slot. Before the race (and while a
        // load/go barrier is still outstanding) this is the only pump the WebSocket has.
        let needs_poll = self.vehicle.is_none()
            || self.net.start.is_some()
            || self.net.start_ready
            || go_hold
            || !self.net.barriers.is_empty();
        let dirty = if needs_poll {
            self.net.session.as_mut().is_some_and(|n| n.poll_lobby())
        } else {
            false
        };
        // `poll_lobby` consumes the session's `dirty` flag, so the front end's own `fe_frame_net`
        // would never see it. Bind here instead, or the room's player list and the chat box only
        // refresh when some other action (READY, a click) rebinds them.
        if dirty && self.vehicle.is_none() && self.race.is_none() {
            self.bind_lists();
        }
        self.net_barrier_pump();
        if std::mem::take(&mut self.net.start_ready) {
            self.start_from_layout(event_loop);
            return;
        }
        self.net_start_step();
    }
}
