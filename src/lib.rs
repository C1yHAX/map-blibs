//! Map Blips for the single-player trainer. Menu callbacks only change the
//! requested selection. Game calls are budgeted on the host's simulation tick.
mod abi;
mod catalog;
mod game;
mod schedule;

use catalog::{ALL, GROUPS, Layer, Place, layer_mask};
use game::{Game, Marker, View, ViewState};
use menyoo_plugin_sdk::PluginContext;
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const TITLE: &str = "Map Blips";
const BATCH: usize = 12;
const NATIVE_BATCH: usize = 6;
const HINTS: u32 = 1 << 31;
const STRICT: u32 = 1 << 30;
static SESSION: Mutex<Option<Session>> = Mutex::new(None);

const REGULAR: u32 = layer_mask(Layer::Regular);
const FINDS: u32 = layer_mask(Layer::Finds);
const SECRETS: u32 = layer_mask(Layer::Secrets);

struct Selection {
    layers: u32,
    groups: u32,
}

impl Default for Selection {
    fn default() -> Self {
        Self {
            layers: 0,
            groups: ALL,
        }
    }
}

impl Selection {
    fn mask(&self) -> u32 {
        self.layers & self.groups
    }

    fn overlay_mask(&self) -> u32 {
        let optional = if self.layers & HINTS != 0 { REGULAR } else { 0 };
        (self.layers & !REGULAR | optional) & self.groups
    }

    fn allow_fallback(&self) -> bool {
        self.layers & STRICT == 0
    }

    fn set_layer(&mut self, mask: u32, on: bool) {
        if on {
            self.layers |= mask;
        } else {
            self.layers &= !mask;
        }
    }
}

struct Session {
    places: Vec<Place>,
    markers: Vec<Option<Marker>>,
    selection: Selection,
    pending: VecDeque<usize>,
    game: Option<Game>,
    error: Option<&'static str>,
    next_check: Instant,
    cursor: usize,
    views: Vec<View>,
    native_pending: VecDeque<usize>,
    links: Vec<Option<usize>>,
    last_native: u32,
    blocked_since: Option<Instant>,
    next_progress: Instant,
    announce: bool,
    retry_points: Instant,
    next_scan: Instant,
}

impl Session {
    fn new(places: Vec<Place>, views: Vec<View>) -> Self {
        let now = Instant::now();
        let mut links = vec![None; views.len()];
        for (i, p) in places.iter().enumerate() {
            if let Some(id) = p.site {
                links[id] = Some(i);
            }
        }
        Self {
            markers: vec![None; places.len()],
            places,
            views,
            links,
            selection: Selection::default(),
            pending: VecDeque::new(),
            game: None,
            error: None,
            cursor: 0,
            native_pending: VecDeque::new(),
            last_native: 0,
            blocked_since: None,
            announce: false,
            next_scan: now,
            next_check: now,
            next_progress: now,
            retry_points: now,
        }
    }

    fn status(&self, ctx: PluginContext, notify: bool) {
        let mut hints = 0;
        let mut fallback = 0;
        for (m, p) in self.markers.iter().zip(&self.places) {
            if m.is_some() {
                if p.site.is_some() {
                    fallback += 1;
                } else {
                    hints += 1;
                }
            }
        }
        let n = |state| {
            self.views
                .iter()
                .filter(|v| v.state == state && v.site.group & self.selection.mask() != 0)
                .count()
        };
        let known = n(ViewState::Known);
        let visible = n(ViewState::Visible);
        let waiting = self.native_pending.len() + self.pending.len();
        let msg = format!(
            "{known} bekannt, {visible} verknüpft, {fallback} Ersatzmarker, {hints} Hinweise, {waiting} offen."
        );
        ctx.log_info(&format!(
            "Map Blips - ohne Ort/Slot {}, gesperrt {}, ohne bestätigten Blip {}, vertagt {}, Ortsabfragen {}, Punkte {}",
            n(ViewState::Missing), n(ViewState::Blocked), n(ViewState::Empty),
            n(ViewState::Deferred), self.native_pending.len(), self.pending.len()
        ));
        for view in &self.views {
            if view.site.group & self.selection.mask() != 0
                && matches!(view.site.key, 0x69fddb54 | 0x416906e5)
            {
                ctx.log_info(&format!(
                    "Map Blips - Eager Beaver {:08X} {:?}",
                    view.site.key, view.state
                ));
            }
        }
        if notify {
            let subtitle = if fallback > 0 {
                "Ersatzmarker ohne Infokarte"
            } else {
                "Kartenorte"
            };
            ctx.notify(TITLE, self.error.unwrap_or(subtitle), &msg);
        }
        ctx.log_info(&format!("{TITLE} - {msg} {}", self.error.unwrap_or("")));
    }

    fn pause(&mut self, ctx: PluginContext, msg: &'static str) {
        if self.error != Some(msg) {
            self.error = Some(msg);
            self.status(ctx, true);
        }
        self.next_check = Instant::now() + Duration::from_secs(3);
    }

    fn step(&mut self, ctx: PluginContext) {
        let now = Instant::now();
        if now < self.next_check {
            return;
        }
        if self.pending.is_empty()
            && self.native_pending.is_empty()
            && self.selection.overlay_mask() == 0
            && self.last_native == 0
            && !self.views.iter().any(|v| v.touched)
        {
            return;
        }
        if ctx.game_base() == 0 || ctx.local_ped().is_none() {
            self.pause(ctx, "Warte auf die Spielwelt");
            return;
        }
        let Some(game) = self.game.take().or_else(|| Game::bind(ctx)) else {
            self.pause(ctx, "Spielversion nicht unterstützt");
            return;
        };
        let pool = game.pool();
        let warning = pool.and_then(|pool| self.update(&game, pool, now));
        self.game = Some(game);
        if pool.is_none() {
            self.pause(ctx, "Karte noch nicht bereit");
            return;
        }
        let done = self.native_pending.is_empty() && self.pending.is_empty();
        let new_warning = warning.is_some() && self.error != warning;
        if warning.is_some() || done {
            self.error = warning;
        }
        if self.announce && (done || now >= self.next_progress)
            || new_warning && now >= self.next_progress
        {
            // Rechecking a busy registry is routine. Announce a manual change
            // once and keep background retries in the log only.
            self.status(ctx, self.announce && (done || new_warning));
            self.next_progress =
                now + Duration::from_secs(if done || !self.announce { 60 } else { 5 });
            if done {
                self.announce = false;
            }
        }
    }
}

fn change(ctx: PluginContext, name: &str, on: bool, f: impl FnOnce(&mut Selection)) {
    if let Some(s) = SESSION.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
        let old = (
            s.selection.mask(),
            s.selection.overlay_mask(),
            s.selection.allow_fallback(),
        );
        f(&mut s.selection);
        if (
            s.selection.mask(),
            s.selection.overlay_mask(),
            s.selection.allow_fallback(),
        ) != old
        {
            s.plan();
        }
        ctx.log_info(&format!(
            "Map Blips - {name} {}, Ortsabfragen {}, Punkte {}",
            if on { "AN" } else { "AUS" },
            s.native_pending.len(),
            s.pending.len()
        ));
    }
}

fn init(ctx: PluginContext) -> Result<(), String> {
    let caps: serde_json::Value = serde_json::from_str(&ctx.list_trainer_capabilities())
        .map_err(|_| "Cannot read trainer mode")?;
    if !matches!(caps["mode"].as_str(), Some("trainer" | "both")) {
        return Err("Map Blips requires the single-player trainer".into());
    }
    let folder = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.join("menyooStuff")));
    let places = catalog::load(folder.as_deref())?;
    let views: Vec<_> = catalog::sites()?.into_iter().map(View::new).collect();
    let site_count = views.len();
    let mut session = Session::new(places, views);
    restore(&mut session);
    session.plan();
    let menu = ctx
        .register_submenu(TITLE, "Feste Orte auf der Karte im Story-Modus")
        .ok_or("Cannot create Map Blips submenu")?;
    for (layer, title, desc) in [
        (
            REGULAR,
            "Kartenblips anzeigen",
            "Spielorte zuerst. Fehlt die Verknüpfung, erscheinen Ersatzmarker ohne Infokarte. Unter Status getrennt gezählt.",
        ),
        (
            HINTS,
            "Weitere Ortshinweise",
            "Zusätzliche Koordinaten ohne eindeutige Orts-ID. Keine Original-Infokarten. Kategorien wie bei Kartenblips.",
        ),
        (
            FINDS,
            "Fundorte",
            "Sammelobjekte anzeigen, auch bereits eingesammelte. Unabhängig von Kartenblips.",
        ),
        (
            SECRETS,
            "Geheimnisse",
            "Versteckte Orte, Tresore und Weltatlas anzeigen. Enthält Spoiler.",
        ),
        (
            STRICT,
            "Nur Originalorte",
            "Ersatzmarker der Hauptkarte ausschalten. Zusatzebenen bleiben unabhängig.",
        ),
    ] {
        let help = if matches!(layer, REGULAR | STRICT) {
            desc.to_owned()
        } else {
            let groups = if layer == HINTS { REGULAR } else { layer };
            let n = session
                .places
                .iter()
                .filter(|p| p.site.is_none() && p.group & groups != 0)
                .count();
            format!("{n} Hinweise. {desc}")
        };
        if menu.on_toggle(
            title,
            &help,
            session.selection.layers & layer != 0,
            move |on| {
                change(ctx, title, on, |s| s.set_layer(layer, on));
                if layer == REGULAR && on {
                    ctx.notify(
                        TITLE,
                        "Kartenblips aktiviert",
                        "Kurz unpausiert weiterspielen. Fortschritt unter Status.",
                    );
                }
            },
        ) == 0
        {
            return Err(format!("Cannot register {title}"));
        }
    }
    if menu.on_action(
        "Status",
        "Verknüpfte Spielorte, Ersatzmarker und Hinweise getrennt zählen. Details im Plugin-Log.",
        move || {
            if let Some(s) = SESSION.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                s.status(ctx, true);
            }
        },
    ) == 0
    {
        return Err("Cannot register Map Blips status".into());
    }
    for (layer, label) in [
        (Layer::Regular, "Kategorien"),
        (Layer::Finds, "Fundorte filtern"),
        (Layer::Secrets, "Geheimnisse filtern"),
    ] {
        let groups = menu
            .register_child_submenu(label, "Auswahl für den jeweiligen Schalter ändern.")
            .ok_or("Cannot create category submenu")?;
        for (i, g) in GROUPS.iter().enumerate().filter(|(_, g)| g.layer == layer) {
            let bit = 1u32 << i;
            let count = session
                .places
                .iter()
                .filter(|p| p.site.is_none() && p.group == bit)
                .count();
            let ids = session.views.iter().filter(|v| v.site.group == bit).count();
            if count + ids == 0 {
                continue;
            }
            if groups.on_toggle(
                g.title,
                &format!("{ids} Orts-IDs, {count} separate Hinweise."),
                session.selection.groups & bit != 0,
                move |on| {
                    change(ctx, g.title, on, |s| {
                        if on {
                            s.groups |= bit;
                        } else {
                            s.groups &= !bit;
                        }
                    });
                },
            ) == 0
            {
                return Err(format!("Cannot register {}", g.title));
            }
        }
    }
    *SESSION.lock().unwrap_or_else(|e| e.into_inner()) = Some(session);
    SESSION.clear_poison();
    ctx.log_info(&format!(
        "{TITLE} {} - {site_count} Orts-IDs, SDK v{}",
        env!("CARGO_PKG_VERSION"),
        ctx.api_version()
    ));
    Ok(())
}

fn tick(ctx: PluginContext) {
    match SESSION.try_lock() {
        Ok(mut guard) => {
            if let Some(s) = guard.as_mut() {
                s.step(ctx);
            }
        }
        Err(std::sync::TryLockError::WouldBlock) => {}
        Err(std::sync::TryLockError::Poisoned(err)) => {
            let mut guard = err.into_inner();
            // The SDK catches panics at the callback boundary. A partial tick
            // must not be resumed, nor should it fail silently every frame.
            if let Some(s) = guard.as_mut()
                && s.error != Some("Plugin angehalten")
            {
                s.error = Some("Plugin angehalten");
                ctx.log_error("Map Blips - Plugin angehalten. Spiel neu starten.");
                ctx.notify(TITLE, "Plugin angehalten", "Spiel neu starten.");
            }
        }
    }
}

// Unload may run on the overlay thread. Pass outstanding handles to the next
// simulation tick across a hot reload instead of calling the game from there.
// The journal never contains game code or callable pointers.
#[cfg(not(windows))]
fn journal() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("menyoo-map-blips-{}.tmp", std::process::id()))
}

#[cfg(windows)]
fn journal() -> std::path::PathBuf {
    // Process IDs can be reused. Include the process creation time so another
    // session never imports an old list of handles.
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> isize;
        fn GetProcessTimes(
            process: isize,
            created: *mut u64,
            exit: *mut u64,
            kernel: *mut u64,
            user: *mut u64,
        ) -> i32;
    }
    let (mut created, mut exit, mut kernel, mut user) = (0, 0, 0, 0);
    // SAFETY: pseudo-handle for this process and four writable FILETIMEs.
    unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut created,
            &mut exit,
            &mut kernel,
            &mut user,
        );
    }
    std::env::temp_dir().join(format!(
        "menyoo-map-blips-{}-{created}.tmp",
        std::process::id()
    ))
}

fn shutdown(ctx: PluginContext) {
    let Some(s) = SESSION.lock().unwrap_or_else(|e| e.into_inner()).take() else {
        return;
    };
    let rows: Vec<_> = s
        .markers
        .into_iter()
        .enumerate()
        .filter_map(|(i, m)| m.map(|m| (i, m.handle, m.provider)))
        .collect();
    let touched: Vec<_> = s
        .views
        .iter()
        .filter(|v| v.touched)
        .map(|v| v.site.key)
        .collect();
    let selection = (s.selection.layers, s.selection.groups);
    if (!rows.is_empty() || !touched.is_empty() || selection != (0, ALL))
        && let Ok(data) = serde_json::to_vec(&(rows, touched, selection))
        && std::fs::write(journal(), data).is_err()
    {
        ctx.log_warn("Map Blips - could not save pending cleanup for hot reload");
    }
}

fn restore(s: &mut Session) {
    let path = journal();
    if path.metadata().is_ok_and(|m| m.len() <= 256 * 1024)
        && let Ok(bytes) = std::fs::read(&path)
    {
        type Rows = Vec<(usize, u32, u64)>;
        let Ok((rows, touched, (layers, groups))) =
            serde_json::from_slice::<(Rows, Vec<u32>, (u32, u32))>(&bytes)
                .or_else(|_| {
                    serde_json::from_slice::<(Rows, Vec<u32>)>(&bytes)
                        .map(|(r, t)| (r, t, (0, ALL)))
                })
                .or_else(|_| {
                    serde_json::from_slice::<Rows>(&bytes).map(|rows| (rows, Vec::new(), (0, ALL)))
                })
        else {
            return;
        };
        s.selection = Selection {
            layers: layers & (ALL | HINTS | STRICT),
            groups: groups & ALL,
        };
        for key in touched {
            if let Ok(i) = s.views.binary_search_by_key(&key, |v| v.site.key) {
                s.views[i].touched = true;
            }
        }
        for (i, handle, provider) in rows {
            if let Some(slot) = s.markers.get_mut(i) {
                *slot = Some(Marker { handle, provider });
            }
        }
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extras_are_independent_and_off_by_default() {
        let mut s = Selection::default();
        assert_eq!(s.mask(), 0);
        assert_eq!(REGULAR & FINDS | REGULAR & SECRETS | FINDS & SECRETS, 0);
        assert_eq!(REGULAR | FINDS | SECRETS, ALL);
        s.set_layer(SECRETS, true);
        assert_eq!(s.mask(), SECRETS);
        s.set_layer(FINDS, true);
        s.set_layer(SECRETS, false);
        assert_eq!(s.mask(), FINDS);
        s.set_layer(REGULAR, true);
        s.groups &= !1;
        s.set_layer(FINDS, false);
        assert_eq!(s.mask(), REGULAR & !1);
        assert_eq!(s.overlay_mask(), 0);
        s.set_layer(HINTS, true);
        s.set_layer(REGULAR, false);
        assert_eq!(s.mask(), 0);
        assert_eq!(s.overlay_mask(), REGULAR & !1);
    }
    #[test]
    fn changes_during_build_release_first_and_keep_existing() {
        let places = catalog::load(None).unwrap();
        let views = catalog::sites()
            .unwrap()
            .into_iter()
            .map(View::new)
            .collect();
        let mut s = Session::new(places, views);
        s.plan();
        assert!(s.pending.is_empty());
        s.selection.set_layer(REGULAR, true);
        s.plan();
        assert_eq!(s.native_pending.len(), s.views.len());
        assert!(s.pending.is_empty());
        s.views[0].touched = true;
        s.selection.set_layer(FINDS | SECRETS | HINTS, true);
        s.plan();
        assert_eq!(s.pending.len(), 4585 - 1670);
        assert!(s.pending.iter().all(|i| s.places[*i].site.is_none()));
        let last = s.places.len() - 1;
        s.markers[last] = Some(Marker {
            handle: 257,
            provider: 123,
        });
        s.selection.set_layer(SECRETS | REGULAR, false);
        s.plan();
        assert_eq!(s.pending[0], last);
        assert_eq!(s.native_pending, [0]);
        s.selection.set_layer(ALL | HINTS, false);
        s.plan();
        assert_eq!(s.pending, [last]);
    }
}
