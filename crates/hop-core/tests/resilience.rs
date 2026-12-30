//! Behaviour that needs several computers, or an engine that was interrupted or
//! could not start. Synthetic data over loopback only.
use hop_core::{
    config,
    platform::{CaptureCallback, Headless, Platform},
    CapturedEvent, ClipboardPart, Display, InputEvent, Permissions, PortUnavailable, Service,
    StartOptions,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{path::Path, sync::Arc, time::Duration};

#[derive(Default)]
struct Counting {
    inner: Headless,
    writes: AtomicUsize,
}
impl Platform for Counting {
    fn name(&self) -> &str {
        self.inner.name()
    }
    fn displays(&self) -> anyhow::Result<Vec<Display>> {
        self.inner.displays()
    }
    fn permissions(&self) -> Permissions {
        self.inner.permissions()
    }
    fn start_capture(&self, cb: CaptureCallback) -> anyhow::Result<()> {
        self.inner.start_capture(cb)
    }
    fn stop_capture(&self) {}
    fn inject(&self, e: &InputEvent) -> anyhow::Result<()> {
        self.inner.inject(e)
    }
    fn read_clipboard(&self) -> anyhow::Result<Vec<ClipboardPart>> {
        self.inner.read_clipboard()
    }
    fn write_clipboard(&self, p: &[ClipboardPart]) -> anyhow::Result<()> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        self.inner.write_clipboard(p)
    }
}
async fn start(dir: &Path, backend: Arc<dyn Platform>) -> Arc<Service> {
    if !dir.join("config.json").exists() {
        let mut c = config::load(dir).unwrap();
        c.settings.edge_delay_ms = 0;
        c.settings.receive_directory = dir.join("received").to_string_lossy().into();
        config::save(dir, &c).unwrap();
    }
    Service::start_with_options(
        dir.into(),
        Some(0),
        backend,
        StartOptions {
            discovery: false,
            protect_identity: false,
            loopback_only: true,
        },
    )
    .await
    .unwrap()
}
async fn wait(mut check: impl FnMut() -> bool) -> bool {
    for _ in 0..400 {
        if check() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    false
}
fn connected(s: &Service, id: &str) -> bool {
    s.snapshot()
        .peers
        .iter()
        .any(|p| p.device.id == id && p.connected)
}
async fn pair(a: &Arc<Service>, b: &Arc<Service>) {
    let address = format!("127.0.0.1:{}", b.listening_port);
    assert!(a.connect(&address).await.is_err());
    let (sa, sb) = (a.snapshot(), b.snapshot());
    assert!(
        wait(|| b
            .snapshot()
            .peers
            .iter()
            .any(|p| p.device.id == sa.local.id && p.public_key.is_some()))
        .await
    );
    a.approve_peer(&sb.local.id, &sb.public_key).unwrap();
    b.approve_peer(&sa.local.id, &sa.public_key).unwrap();
    a.connect(&address).await.unwrap();
    assert!(wait(|| connected(a, &sb.local.id) && connected(b, &sa.local.id)).await);
}

fn device_id(dir: &Path) -> String {
    config::Identity::from_config(&config::load(dir).unwrap())
        .unwrap()
        .id
}

/// Up to 0.1.6 an interrupted save on Windows left only config.previous.
#[test]
fn interrupted_configuration_save_keeps_the_paired_identity() {
    let dir = tempfile::tempdir().unwrap();
    let id = device_id(dir.path());
    let (live, previous) = (
        dir.path().join("config.json"),
        dir.path().join("config.previous"),
    );
    std::fs::rename(&live, &previous).unwrap();
    assert_eq!(device_id(dir.path()), id);
    // A stale copy must not outlive the next successful save.
    std::fs::copy(&live, &previous).unwrap();
    config::save(dir.path(), &config::load(dir.path()).unwrap()).unwrap();
    assert!(!previous.exists());
    assert_eq!(device_id(dir.path()), id);
}

#[test]
fn configuration_file_is_never_missing_while_saving() {
    let dir = tempfile::tempdir().unwrap();
    let current = config::load(dir.path()).unwrap();
    let live = dir.path().join("config.json");
    let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop = done.clone();
    let watcher = std::thread::spawn(move || {
        let mut missing = 0;
        while !stop.load(Ordering::SeqCst) {
            if matches!(std::fs::symlink_metadata(&live), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
            {
                missing += 1;
            }
        }
        missing
    });
    for _ in 0..300 {
        config::save(dir.path(), &current).unwrap();
    }
    done.store(true, Ordering::SeqCst);
    assert_eq!(watcher.join().unwrap(), 0);
}

#[tokio::test]
async fn a_peer_declining_the_clipboard_does_not_cause_resends_to_others() {
    let (da, db, dc) = (
        tempfile::tempdir().unwrap(),
        tempfile::tempdir().unwrap(),
        tempfile::tempdir().unwrap(),
    );
    let source = Arc::new(Headless::default());
    let third = Arc::new(Counting::default());
    let declined = Arc::new(Headless::default());
    let a = start(da.path(), source.clone()).await;
    let b = start(db.path(), declined.clone()).await;
    let c = start(dc.path(), third.clone()).await;
    pair(&a, &b).await;
    pair(&a, &c).await;
    let aid = a.snapshot().local.id;
    b.peer_permissions(&aid, true, false, true).unwrap();
    *source.clipboard.lock().unwrap() = vec![ClipboardPart {
        mime: "text/plain".into(),
        data: b"one copy".to_vec(),
    }];
    assert!(wait(|| third.writes.load(Ordering::SeqCst) > 0).await);
    tokio::time::sleep(Duration::from_secs(3)).await;
    let writes = third.writes.load(Ordering::SeqCst);
    // The declining computer still receives the copy once it allows it again.
    b.peer_permissions(&aid, true, true, true).unwrap();
    let caught_up = wait(|| !declined.clipboard.lock().unwrap().is_empty()).await;
    let final_writes = third.writes.load(Ordering::SeqCst);
    for s in [&a, &b, &c] {
        s.shutdown();
    }
    assert_eq!((writes, final_writes), (1, 1));
    assert!(caught_up);
}

#[tokio::test]
async fn a_peer_declining_input_returns_the_cursor_and_stays_connected() {
    for pause in [false, true] {
        let (da, db) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let pa = Arc::new(Headless::default());
        let a = start(da.path(), pa.clone()).await;
        let b = start(db.path(), Arc::new(Headless::default())).await;
        pair(&a, &b).await;
        let (aid, bid) = (a.snapshot().local.id, b.snapshot().local.id);
        if pause {
            let mut settings = b.snapshot().settings;
            settings.paused = true;
            b.settings(settings).unwrap();
        } else {
            b.peer_permissions(&aid, false, true, true).unwrap();
        }
        let push = || {
            a.capture(CapturedEvent::Move {
                x: 1919.,
                y: 500.,
                dx: 4.,
                dy: 0.,
            })
        };
        assert!(push());
        assert!(wait(|| a.snapshot().active_device == aid).await);
        assert!(!pa.forwarding.load(Ordering::SeqCst));
        assert!(pa
            .events
            .lock()
            .unwrap()
            .iter()
            .any(|e| matches!(e, InputEvent::Move { x, y } if *x == 1919. && *y == 500.)));
        // Pushing on the same edge must not flicker between the computers.
        assert!(!push());
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert!(connected(&a, &bid) && connected(&b, &aid), "pause={pause}");
        // Sharing an arrangement with it must not disconnect either.
        a.share_layout().unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(connected(&a, &bid) && b.snapshot().layout_offers.is_empty());
        a.shutdown();
        b.shutdown();
    }
}

#[tokio::test]
async fn a_key_held_on_an_idle_peer_is_released_there_when_the_cursor_leaves() {
    let (da, db) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let pb = Arc::new(Headless::default());
    let a = start(da.path(), Arc::new(Headless::default())).await;
    let b = start(db.path(), pb.clone()).await;
    pair(&a, &b).await;
    let bl = b.snapshot().local;
    a.jump_to_display(&bl.id, &bl.displays[0].id).unwrap();
    let aid = a.snapshot().local.id;
    assert!(wait(|| b.snapshot().controller_device == aid).await);
    let shift = |down| CapturedEvent::Input(InputEvent::Key { code: 225, down });
    // B's own keyboard: the press is not consumed, so B's OS sees Shift down.
    assert!(!b.capture(shift(true)));
    a.release();
    assert!(wait(|| b.snapshot().active_device == aid).await);
    let release_swallowed = b.capture(shift(false));
    tokio::time::sleep(Duration::from_millis(300)).await;
    let compensated = pb.events.lock().unwrap().contains(&InputEvent::Key {
        code: 225,
        down: false,
    });
    a.shutdown();
    b.shutdown();
    assert!(release_swallowed, "The key-up follows the cursor");
    assert!(compensated, "Shift must not stay held on B");
}

#[tokio::test]
async fn unapproved_strangers_cannot_block_a_new_pairing_or_replace_a_paired_computer() {
    let db = tempfile::tempdir().unwrap();
    let b = start(db.path(), Arc::new(Headless::default())).await;
    let address = format!("127.0.0.1:{}", b.listening_port);
    let dp = tempfile::tempdir().unwrap();
    let paired = start(dp.path(), Arc::new(Headless::default())).await;
    pair(&paired, &b).await;
    let paired_id = paired.snapshot().local.id;
    paired.shutdown();
    assert!(wait(|| !connected(&b, &paired_id)).await);
    for _ in 0..70 {
        let d = tempfile::tempdir().unwrap();
        let s = start(d.path(), Arc::new(Headless::default())).await;
        let _ = s.connect(&address).await;
        s.shutdown();
    }
    let da = tempfile::tempdir().unwrap();
    let a = start(da.path(), Arc::new(Headless::default())).await;
    let _ = a.connect(&address).await;
    let aid = a.snapshot().local.id;
    let listed = |id: &str| b.snapshot().peers.iter().any(|p| p.device.id == id);
    let visible = wait(|| listed(&aid)).await;
    let kept = listed(&paired_id);
    let bounded = b.snapshot().peers.len() < 64;
    a.shutdown();
    b.shutdown();
    assert!(visible && kept && bounded);
}

/// `hopping-cursor send` runs beside the desktop app with the same identity.
#[tokio::test]
async fn sending_from_the_command_line_leaves_the_running_app_untouched() {
    let (da, db) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let a = start(da.path(), Arc::new(Headless::default())).await;
    let b = start(db.path(), Arc::new(Headless::default())).await;
    let mut settings = b.snapshot().settings;
    settings.auto_accept_files = true;
    b.settings(settings).unwrap();
    pair(&a, &b).await;
    let (aid, bid) = (a.snapshot().local.id, b.snapshot().local.id);
    let remembered = || config::load(db.path()).unwrap().peers[&aid].address.clone();
    let app = Some(format!("127.0.0.1:{}", a.listening_port));
    assert_eq!(remembered(), app);
    let before = std::fs::read(da.path().join("config.json")).unwrap();
    let file = da.path().join("note.txt");
    std::fs::write(&file, b"from the command line").unwrap();
    let backend = Arc::new(Headless::default());
    // Capture would fail here; a sender must never ask for it.
    backend.capture_blocked.store(true, Ordering::SeqCst);
    let sender = Service::start_sender(
        da.path().into(),
        backend,
        StartOptions {
            discovery: false,
            protect_identity: false,
            loopback_only: true,
        },
    )
    .await
    .unwrap();
    sender.send_file(&bid, file).await.unwrap();
    assert!(sender.snapshot().diagnostics.is_empty());
    sender.shutdown();
    assert_eq!(
        std::fs::read(db.path().join("received/note.txt")).unwrap(),
        b"from the command line"
    );
    assert_eq!(remembered(), app);
    assert_eq!(
        std::fs::read(da.path().join("config.json")).unwrap(),
        before
    );
    assert!(connected(&a, &bid) && connected(&b, &aid));
    a.shutdown();
    b.shutdown();
}

#[tokio::test]
async fn a_busy_port_is_reported_and_another_port_lets_startup_continue() {
    let dir = tempfile::tempdir().unwrap();
    let id = device_id(dir.path());
    let other_app = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = other_app.local_addr().unwrap().port();
    config::set_port(dir.path(), port).unwrap();
    let begin = || {
        Service::start_with_options(
            dir.path().into(),
            None,
            Arc::new(Headless::default()),
            StartOptions {
                discovery: false,
                protect_identity: false,
                loopback_only: true,
            },
        )
    };
    let error = begin().await.err().expect("The port is busy");
    assert_eq!(
        error.downcast_ref::<PortUnavailable>(),
        Some(&PortUnavailable { port })
    );
    assert!(config::set_port(dir.path(), 80).is_err());
    let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let next = free.local_addr().unwrap().port();
    drop(free);
    config::set_port(dir.path(), next).unwrap();
    let service = begin().await.unwrap();
    assert_eq!(service.listening_port, next);
    assert_eq!(service.snapshot().local.id, id);
    service.shutdown();
}
