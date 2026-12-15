//! A busy content registry must not prevent point markers or their removal.
use super::*;
use game::{Memory, Pool};

const GRACE: Duration = Duration::from_secs(1);
const RESCAN: Duration = Duration::from_secs(2);
const FULL: &str = "Karte voll – weniger Gruppen wählen";

impl Session {
    fn wanted(&self, i: usize) -> bool {
        let p = &self.places[i];
        match p.site {
            None => self.selection.overlay_mask() & p.group != 0,
            Some(id) => {
                let view = &self.views[id];
                self.selection.allow_fallback()
                    && self.selection.mask() & p.group != 0
                    && !view.touched
                    && matches!(
                        view.state,
                        ViewState::Deferred | ViewState::Missing | ViewState::Empty
                    )
            }
        }
    }

    fn plan_points(&mut self) {
        self.pending.clear();
        for i in 0..self.places.len() {
            let present = self.markers[i].is_some();
            if present != self.wanted(i) {
                if present {
                    self.pending.push_front(i);
                } else {
                    self.pending.push_back(i);
                }
            }
        }
        self.retry_points = Instant::now();
    }

    fn scan(&mut self) {
        self.native_pending.clear();
        for (i, view) in self.views.iter_mut().enumerate() {
            if self.last_native & view.site.group != 0 {
                self.native_pending.push_back(i);
            } else if view.touched {
                self.native_pending.push_front(i);
            } else {
                view.state = ViewState::Off;
            }
        }
    }

    pub(super) fn plan(&mut self) {
        let native = self.selection.mask() & REGULAR;
        // Changing a hint filter must not restart a scan of all 1,746 keys.
        if self.last_native != native || (native == 0 && self.views.iter().any(|v| v.touched)) {
            self.last_native = native;
            self.blocked_since = None;
            self.scan();
        }
        self.plan_points();
        self.error = None;
        self.next_check = Instant::now();
        self.next_progress = self.next_check;
        self.announce = true;
    }

    fn sites<M: Memory>(
        &mut self,
        game: &Game<M>,
        pool: Pool,
        spare: &mut usize,
        now: Instant,
    ) -> Option<&'static str> {
        if self.native_pending.is_empty() && now >= self.next_scan {
            self.scan();
            self.next_scan = now + RESCAN;
        }
        if self.native_pending.is_empty() {
            return None;
        }
        if let Some(reason) = game.location_wait() {
            // Only the unexamined sites are eligible. Never cover a known,
            // linked, blocked or still-owned game location.
            if now.duration_since(*self.blocked_since.get_or_insert(now)) >= GRACE {
                let mut changed = false;
                for &i in &self.native_pending {
                    let v = &mut self.views[i];
                    if v.state == ViewState::Off
                        && !v.touched
                        && v.site.group & self.last_native != 0
                    {
                        v.state = ViewState::Deferred;
                        changed = true;
                    }
                }
                if changed {
                    self.plan_points();
                }
                // Retry a blocked registry periodically. Do not spend a full
                // pass over the catalog on every frame, or leave 1,746
                // phantom tasks in Status. Keep real cleanup tickets visible.
                self.native_pending.retain(|&i| {
                    self.views[i].touched && self.views[i].site.group & self.last_native == 0
                });
                self.next_scan = now + RESCAN;
                return Some(reason);
            }
            return None;
        }
        self.blocked_since = None;
        let mut warning = None;
        for _ in 0..NATIVE_BATCH {
            let Some(i) = self.native_pending.pop_front() else {
                break;
            };
            let point = self.links[i];
            let before = point.is_some_and(|p| self.wanted(p));
            let v = &mut self.views[i];
            let on = self.last_native & v.site.group != 0;
            if !game.update_site(pool, v, on, spare) {
                // Retry a failed lookup on the next sweep. Touched entries
                // stay on the cleanup list even if all switches are off.
                if on && !v.touched && v.state == ViewState::Off {
                    v.state = ViewState::Deferred;
                }
                warning = Some(if on && *spare < 32 {
                    FULL
                } else {
                    "Ortsabfrage zurückgestellt"
                });
            }
            if let Some(p) = point
                && before != self.wanted(p)
            {
                self.pending.retain(|&j| j != p);
                if self.markers[p].is_some() != self.wanted(p) {
                    // A real slot supersedes a plugin marker on the same tick.
                    self.pending.push_front(p);
                    self.retry_points = now;
                }
            }
        }
        if self.native_pending.is_empty() {
            self.next_scan = now + RESCAN;
        }
        warning
    }

    fn points<M: Memory>(
        &mut self,
        game: &Game<M>,
        pool: Pool,
        spare: &mut usize,
        now: Instant,
    ) -> Option<&'static str> {
        if now < self.retry_points {
            return None;
        }
        let mut warning = None;
        let mut progress = false;
        let count = self.pending.len().min(BATCH);
        for _ in 0..count {
            let i = self.pending.pop_front().unwrap();
            let p = &self.places[i];
            let wanted = self.wanted(i);
            match (self.markers[i], wanted) {
                (Some(marker), false) => {
                    if game.remove(pool, marker, p).is_none() {
                        warning = Some("Warte auf lesbare Kartendaten");
                        self.pending.push_back(i);
                        continue;
                    }
                    self.markers[i] = None;
                }
                (None, true) => {
                    if *spare == 0 {
                        warning = Some(FULL);
                        self.pending.push_back(i);
                        continue;
                    }
                    let Some(marker) = game.add(pool, p) else {
                        // One unavailable style must not strand every later point.
                        self.pending.push_back(i);
                        warning = Some("Einzelner Kartenstil noch nicht verfügbar");
                        continue;
                    };
                    self.markers[i] = Some(marker);
                    *spare -= 1;
                }
                _ => {}
            }
            progress = true;
        }
        if !progress && count > 0 && (self.pending.len() <= BATCH || *spare == 0) {
            self.retry_points = now + GRACE;
        }
        // Check a bounded slice even when some other markers are still pending.
        for _ in 0..BATCH.min(self.places.len()) {
            let i = self.cursor;
            self.cursor = (self.cursor + 1) % self.places.len();
            if let Some(marker) = self.markers[i]
                && game.owns(pool, marker, &self.places[i]) == Some(false)
            {
                self.markers[i] = None;
                if self.wanted(i) {
                    self.pending.push_back(i);
                }
            }
        }
        warning
    }

    pub(super) fn update<M: Memory>(
        &mut self,
        game: &Game<M>,
        pool: Pool,
        now: Instant,
    ) -> Option<&'static str> {
        let mut spare = pool.spare();
        let sites = self.sites(game, pool, &mut spare, now);
        let points = self.points(game, pool, &mut spare, now);
        points.or(sites)
    }
}
