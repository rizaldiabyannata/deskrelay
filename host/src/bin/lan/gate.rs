use tokio::sync::watch;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Waiting,
    Approved,
    Denied,
    Revoked,
}

#[derive(Default)]
pub struct Gate {
    path: Option<std::path::PathBuf>,
    saved: Option<Vec<u8>>,
    candidate: Option<Vec<u8>>,
    storage_error: bool,
    invite: Option<(String, u64)>,
    pub peer: Option<std::net::SocketAddr>,
    live: bool,
    sample: Option<(u64, f64, Option<u64>, u64, u64)>,
    window: u64,
    attempts: u8,
    pub serial: u64,
    key: Option<Vec<u8>>,
    deadline: Option<u64>,
    session: Option<watch::Sender<Phase>>,
}
impl Gate {
    pub fn desktop() -> Self {
        let path = std::env::var_os("XDG_DATA_HOME")
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| {
                std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share"))
            })
            .map(|d| d.join("deskrelay/approved-device"));
        let saved = path
            .as_ref()
            .and_then(|p| std::fs::read(p).ok())
            .filter(|k| k.len() == 65);
        Self {
            path,
            saved,
            ..Self::default()
        }
    }
    fn persist(&self, key: &[u8]) -> std::io::Result<()> {
        use std::{fs, io::Write, os::unix::fs::OpenOptionsExt};
        let path = self.path.as_ref().ok_or(std::io::ErrorKind::NotFound)?;
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)?;
        let result = file.write_all(key).and_then(|_| fs::rename(&tmp, path));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
    pub fn forget(&mut self) {
        if let Some(path) = &self.path {
            self.storage_error =
                std::fs::remove_file(path).is_err_and(|e| e.kind() != std::io::ErrorKind::NotFound);
        }
        self.saved = None;
        self.candidate = None;
    }
    pub fn known(&self) -> bool {
        self.saved.is_some() && self.saved == self.candidate
    }
    pub fn request(
        &mut self,
        code: &str,
        now: u64,
        device: Option<Vec<u8>>,
    ) -> Option<watch::Receiver<Phase>> {
        let rx = if code == "saved" {
            self.invite.as_ref()?;
            if device.is_none() || self.saved != device {
                return None;
            }
            self.begin()
        } else {
            self.claim(code, now)?
        };
        self.candidate = device;
        Some(rx)
    }
    pub fn remember(&mut self, serial: u64) {
        if serial != self.serial
            || !self
                .session
                .as_ref()
                .is_some_and(|tx| *tx.borrow() == Phase::Waiting)
        {
            return;
        }
        if let Some(key) = &self.candidate {
            self.storage_error = self.persist(key).is_err();
            if !self.storage_error {
                self.saved = Some(key.clone());
                self.decide(Phase::Approved);
            }
        }
    }
    pub fn review(&mut self, serial: u64, phase: Phase) -> bool {
        if serial != self.serial
            || !self
                .session
                .as_ref()
                .is_some_and(|tx| *tx.borrow() == Phase::Waiting)
        {
            return false;
        }
        self.decide(phase);
        true
    }
    pub fn sample(
        &mut self,
        serial: u64,
        ms: u64,
        fps: f64,
        dropped: Option<u64>,
        depth: u64,
        rss: u64,
    ) {
        if self.serial == serial && self.live && self.approved() {
            self.sample = Some((ms, fps, dropped, depth, rss));
        }
    }
    pub fn snapshot(&self, ms: u64) -> serde_json::Value {
        let invite = self.invite.as_ref().filter(|(_, until)| ms / 1000 < *until);
        let phase = match self.session.as_ref().map(|tx| *tx.borrow()) {
            Some(Phase::Waiting) => "waiting",
            Some(Phase::Approved) if self.live => "live",
            Some(Phase::Approved) => "connecting",
            Some(_) => "closing",
            None if self.deadline.is_some() => "parked",
            None if invite.is_some() => "invited",
            None => "idle",
        };
        let remaining = self
            .deadline
            .map(|end| end.saturating_sub(ms).div_ceil(1000))
            .or_else(|| invite.map(|(_, end)| end - ms / 1000));
        let sample = self
            .sample
            .filter(|(time, ..)| phase == "live" && ms.saturating_sub(*time) < 3000);
        serde_json::json!({"saved":self.saved.is_some(),"known":self.known(),"canRemember":self.candidate.is_some() && !self.known(),"storageError":self.storage_error,"depth":sample.map(|v|v.3),"rssKiB":sample.map(|v|v.4).filter(|v|*v>0),"fps":sample.map(|v|v.1),"dropped":sample.and_then(|v|v.2),"phase":phase,"serial":self.serial,"code":invite.map(|(code,_)|code),
            "remaining":remaining,"peer":self.peer.filter(|_|self.busy() || self.deadline.is_some())})
    }

    pub fn invite(&mut self, now: u64) -> Option<String> {
        if self.session.is_some() || self.deadline.is_some() {
            return None;
        }
        let code = loop {
            let mut bytes = [0u8; 4];
            getrandom::fill(&mut bytes).ok()?;
            let n = u32::from_le_bytes(bytes);
            if n < 4_294_000_000 {
                break format!("{:06}", n % 1_000_000);
            }
        };
        self.invite = Some((code.clone(), now + 90));
        Some(code)
    }
    pub fn claim(&mut self, code: &str, now: u64) -> Option<watch::Receiver<Phase>> {
        if now >= self.window {
            self.window = now + 60;
            self.attempts = 0;
        }
        if self.attempts >= 5 {
            return None;
        }
        self.attempts += 1;
        let (expected, deadline) = self.invite.as_ref()?;
        if now >= *deadline || expected != code {
            return None;
        }
        Some(self.begin())
    }
    fn begin(&mut self) -> watch::Receiver<Phase> {
        self.invite = None;
        self.serial += 1;
        let (tx, rx) = watch::channel(Phase::Waiting);
        self.session = Some(tx);
        rx
    }
    pub fn decide(&mut self, phase: Phase) {
        if phase == Phase::Revoked {
            self.invite = None;
            self.key = None;
            self.deadline = None;
            self.candidate = None;
        }
        if let Some(tx) = &self.session {
            let old = *tx.borrow();
            if old == Phase::Waiting || (old == Phase::Approved && phase == Phase::Revoked) {
                tx.send_replace(phase);
            }
        }
    }
    pub fn busy(&self) -> bool {
        self.session.is_some()
    }
    pub fn bind(&mut self, key: Vec<u8>) {
        if self.approved() {
            self.key = Some(key);
        }
    }
    fn approved(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|s| *s.borrow() == Phase::Approved)
    }
    pub fn expire(&mut self, ms: u64) -> bool {
        if self.deadline.is_some_and(|limit| ms >= limit) {
            self.decide(Phase::Revoked);
            println!(
                "Waktu habis · output dipertahankan · undang untuk pakai ulang atau deskrelay recover"
            );
            true
        } else {
            false
        }
    }
    pub fn resume(&mut self, key: &[u8], ms: u64) -> Option<watch::Receiver<Phase>> {
        self.expire(ms);
        self.deadline?;
        if self.busy() || self.key.as_deref() != Some(key) {
            return None;
        }
        self.serial += 1;
        let (tx, rx) = watch::channel(Phase::Approved);
        self.session = Some(tx);
        Some(rx)
    }
    pub fn live(&mut self, serial: u64, ms: u64) -> bool {
        if self.serial != serial || self.expire(ms) || !self.approved() {
            return false;
        }
        self.live = true;
        self.deadline = None;
        true
    }
    pub fn finish(&mut self, serial: u64, interrupted: bool, ms: u64) -> bool {
        if self.serial != serial || !self.busy() {
            return false;
        }
        let park = interrupted && !self.expire(ms) && self.approved() && self.key.is_some();
        if park {
            self.deadline.get_or_insert(ms.saturating_add(120_000));
        } else {
            self.deadline = None;
            self.key = None;
        }
        self.release();
        park
    }
    fn release(&mut self) {
        if self.deadline.is_none() {
            self.candidate = None;
        }
        self.sample = None;
        self.live = false;
        self.session = None;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn remembered_browser_still_needs_approval() {
        let mut g = Gate::default();
        let code = g.invite(0).unwrap();
        assert!(code.len() == 6 && code.bytes().all(|b| b.is_ascii_digit()));
        let key = Some(vec![3; 65]);
        assert!(g.request("saved", 1, None).is_none());
        assert!(g.request("saved", 1, key.clone()).is_none());
        let rx = g.request(&code, 1, key.clone()).unwrap();
        g.remember(0);
        assert!(!g.storage_error);
        g.remember(1);
        assert!(g.storage_error);
        assert_eq!(*rx.borrow(), Phase::Waiting);
        g.review(1, Phase::Denied);
        g.finish(1, false, 1000);
        assert!(g.saved.is_none());
        g.saved = key.clone();
        g.invite(2).unwrap();
        assert!(g.request("saved", 3, Some(vec![4; 65])).is_none());
        let rx = g.request("saved", 93, key.clone()).unwrap();
        assert_eq!(*rx.borrow(), Phase::Waiting);
        assert!(g.request("saved", 94, key.clone()).is_none());
        g.decide(Phase::Revoked);
        g.finish(2, false, 95000);
        g.forget();
        g.invite(96).unwrap();
        assert!(g.request("saved", 97, key).is_none());
    }
    #[test]
    fn revoke_unused_invite() {
        let mut g = Gate::default();
        let code = g.invite(0).unwrap();
        g.decide(Phase::Revoked);
        assert!(g.claim(&code, 1).is_none());
    }
    #[test]
    fn boundary_and_quota() {
        let mut gate = Gate::default();
        let code = gate.invite(0).unwrap();
        assert!(gate.claim(&code, 90).is_none());
        let mut gate = Gate::default();
        let code = gate.invite(0).unwrap();
        for _ in 0..5 {
            assert!(gate.claim("x", 0).is_none());
        }
        assert!(gate.claim(&code, 59).is_none());
        assert!(gate.claim(&code, 60).is_some());
    }
    #[test]
    fn one_winner_and_no_replay() {
        use std::sync::{Arc, Mutex};
        let mut g = Gate::default();
        let code = g.invite(0).unwrap();
        let shared = Arc::new(Mutex::new(g));
        let attempts: Vec<_> = (0..2)
            .map(|_| {
                let g = shared.clone();
                let c = code.clone();
                std::thread::spawn(move || g.lock().unwrap().claim(&c, 1))
            })
            .collect();
        let winners: Vec<_> = attempts
            .into_iter()
            .filter_map(|t| t.join().unwrap())
            .collect();
        assert_eq!(winners.len(), 1);
        let mut g = shared.lock().unwrap();
        assert_eq!(*winners[0].borrow(), Phase::Waiting);
        g.decide(Phase::Denied);
        assert_eq!(*winners[0].borrow(), Phase::Denied);
        g.release();
        assert!(g.claim(&code, 2).is_none());
    }
}

#[cfg(test)]
mod continuity {
    use super::*;
    fn streaming() -> Gate {
        let mut g = Gate::default();
        let code = g.invite(0).unwrap();
        let _rx = g.claim(&code, 0).unwrap();
        g.decide(Phase::Approved);
        g.bind(vec![1]);
        assert!(g.live(1, 0));
        g
    }
    #[test]
    fn same_tab_only_and_late_event() {
        let mut g = streaming();
        assert!(g.finish(1, true, 100));
        assert!(g.resume(&[2], 101).is_none());
        assert!(g.invite(1).is_none());
        let _rx = g.resume(&[1], 120099).unwrap();
        assert!(!g.finish(1, true, 120100));
        assert!(g.live(2, 120099));
        assert!(!g.expire(120100));
        assert!(g.busy());
    }
    #[test]
    fn retry_cannot_extend_timeout() {
        let mut g = streaming();
        g.finish(1, true, 0);
        let _rx = g.resume(&[1], 119999).unwrap();
        assert!(g.finish(2, true, 119999));
        assert!(g.expire(120000));
        assert!(g.resume(&[1], 120000).is_none());
        assert!(g.invite(121).is_some());
    }
    #[test]
    fn stop_wins_in_either_order() {
        for parked in [true, false] {
            for timer_first in [true, false] {
                let mut g = streaming();
                if parked {
                    g.finish(1, true, 0);
                }
                if timer_first {
                    g.expire(120000);
                }
                g.decide(Phase::Revoked);
                g.decide(Phase::Revoked);
                assert!(!g.finish(1, true, 120000));
                assert!(!g.expire(120000));
                assert!(g.resume(&[1], 120001).is_none());
            }
        }
    }
    #[test]
    fn suspend_past_deadline_revokes_pending_resume() {
        let mut g = streaming();
        g.finish(1, true, 0);
        let rx = g.resume(&[1], 500).unwrap();
        assert!(!g.live(2, 130000));
        assert_eq!(*rx.borrow(), Phase::Revoked);
    }
}

#[cfg(test)]
mod desktop_tests {
    use super::*;
    #[test]
    fn private_status_and_stale_decisions() {
        let mut g = Gate::default();
        let code = g.invite(1).unwrap();
        assert_eq!(g.snapshot(1000)["code"], code);
        assert!(g.snapshot(91000)["code"].is_null());
        let code = g.invite(92).unwrap();
        let rx = g.claim(&code, 93).unwrap();
        assert!(g.snapshot(93000)["code"].is_null());
        assert!(!g.review(0, Phase::Approved));
        assert!(!g.review(0, Phase::Denied));
        assert_eq!(*rx.borrow(), Phase::Waiting);
        assert!(g.review(1, Phase::Approved));
        assert!(!g.review(1, Phase::Denied));
        g.bind(vec![1]);
        assert!(g.live(1, 93000));
        g.sample(1, 93000, 12.5, Some(3), 2, 4096);
        g.sample(0, 93001, 1., Some(99), 1, 0);
        assert_eq!(g.snapshot(93001)["depth"], 2);
        assert_eq!(g.snapshot(93001)["rssKiB"], 4096);
        assert_eq!(g.snapshot(93001)["fps"], 12.5);
        assert_eq!(g.snapshot(93001)["dropped"], 3);
        assert!(g.snapshot(96001)["fps"].is_null());
        g.sample(1, 93002, 12.5, None, 2, 4096);
        assert!(g.snapshot(93002)["dropped"].is_null());
        assert_eq!(g.snapshot(93002)["fps"], 12.5);
        assert!(g.finish(1, true, 94000));
        assert!(g.snapshot(94000)["fps"].is_null());
        assert_eq!(g.snapshot(95000)["remaining"], 119);
        g.decide(Phase::Revoked);
        assert_eq!(g.snapshot(95000)["phase"], "idle");
    }
}
