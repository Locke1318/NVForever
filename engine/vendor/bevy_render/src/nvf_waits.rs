//! NVForever (#9254): where the main and the render thread are, and which of the calls that
//! can hold a frame up are under way, for the stall watch (nvforever `stall_watch.rs`), which
//! reads them from a thread of its own when no frame has been drawn for a while. Tested there:
//! this crate's own tests are not run.
//!
//! A [`Stage`] is one store, a set of [`Sets`] one atomic or, a [`Spot`] two atomic additions; nothing is read, timed or
//! kept while frames come. The names are fixed texts, so nothing of the player's is in them.

use core::sync::atomic::{AtomicU16, AtomicU32, AtomicU8, Ordering::Relaxed};

/// A call that can take long, and how many threads are in it now.
pub struct Spot {
    name: &'static str,
    inside: AtomicU32,
}

impl Spot {
    pub const fn new(name: &'static str) -> Self {
        Self { name, inside: AtomicU32::new(0) }
    }

    /// In it until the guard is dropped, by a panic too.
    #[must_use]
    pub fn enter(&'static self) -> Inside {
        self.inside.fetch_add(1, Relaxed);
        Inside(self)
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn inside(&self) -> u32 {
        self.inside.load(Relaxed)
    }
}

/// See [`Spot::enter`].
pub struct Inside(&'static Spot);

impl Drop for Inside {
    fn drop(&mut self) {
        self.0.inside.fetch_sub(1, Relaxed);
    }
}

/// The part of its frame a thread entered last, one of `names`.
pub struct Stage {
    names: &'static [&'static str],
    at: AtomicU8,
}

impl Stage {
    pub const fn new(names: &'static [&'static str]) -> Self {
        Self { names, at: AtomicU8::new(0) }
    }

    pub fn set(&self, at: u8) {
        self.at.store(at, Relaxed);
    }

    pub fn names(&self) -> &'static [&'static str] {
        self.names
    }

    pub fn name(&self) -> &'static str {
        self.names.get(usize::from(self.at.load(Relaxed))).copied().unwrap_or("?")
    }
}

/// The main thread's stages, in a frame's order ([`MAIN`]).
pub mod main_stage {
    pub const START: u8 = 0;
    pub const FIRST: u8 = 1;
    pub const PRE_UPDATE: u8 = 2;
    pub const FIXED: u8 = 3;
    pub const UPDATE: u8 = 4;
    pub const SPAWN_SCENE: u8 = 5;
    pub const POST_UPDATE: u8 = 6;
    pub const LAST: u8 = 7;
    pub const RENDER_WAIT: u8 = 8;
    pub const EXTRACT: u8 = 9;
    pub const EVENTS: u8 = 10;
}

/// How far the render thread is with its frame: which sets of its schedule are finished. The
/// sets are ordered only where two systems touch the same data (`chain_weak`), so there is no
/// one set being run, and a mark between two would order them. A mark after a set, which
/// nothing waits for, leaves the schedule as it is; the first set not finished is named.
pub struct Sets {
    names: &'static [&'static str],
    done: AtomicU16,
}

/// The bit that says no frame is being rendered.
const IDLE: u16 = 1 << 15;

impl Sets {
    /// At most 15 names, in the schedule's order.
    pub const fn new(names: &'static [&'static str]) -> Self {
        Self { names, done: AtomicU16::new(IDLE) }
    }

    pub fn begin(&self) {
        self.done.store(0, Relaxed);
    }

    pub fn finish(&self, set: u8) {
        self.done.fetch_or(1 << set, Relaxed);
    }

    pub fn end(&self) {
        self.done.store(IDLE, Relaxed);
    }

    pub fn names(&self) -> &'static [&'static str] {
        self.names
    }

    pub fn name(&self) -> &'static str {
        let done = self.done.load(Relaxed);
        if done & IDLE != 0 {
            return "waiting for the main thread";
        }
        self.names.iter().enumerate().find(|(i, _)| done & (1 << i) == 0).map_or("its frame's end", |(_, name)| *name)
    }
}

pub static MAIN: Stage = Stage::new(&[
    "the start",
    "First",
    "PreUpdate",
    "the fixed steps",
    "Update",
    "SpawnScene",
    "PostUpdate",
    "Last",
    "waiting for the render thread",
    "extract",
    "the window's events",
]);

/// The sets of `RenderSystems` that are marked, in order (nvforever `stall_watch.rs` adds the
/// marks): the names say what they do.
pub static RENDER: Sets = Sets::new(&["ExtractCommands", "PrepareAssets", "CreateViews", "Specialize", "PrepareViews", "Queue", "PhaseSort", "Prepare", "Render", "Cleanup"]);

/// The render thread waits for a pipeline (`PipelineCache::block_on_render_pipeline`).
pub static PIPELINE_WAIT: Spot = Spot::new("a frame held for a pipeline");
/// Pipelines asked for and not ready, those being compiled among them.
pub static PIPELINES_ASKED: Spot = Spot::new("pipelines not ready");
pub static PIPELINES_COMPILING: Spot = Spot::new("pipelines compiling");
pub static ACQUIRE: Spot = Spot::new("taking the window's next image");
pub static PRESENT: Spot = Spot::new("presenting");
pub static SUBMIT: Spot = Spot::new("submitting to the GPU");
/// A screenshot's pixels on their way back from the GPU.
pub static SCREENSHOT: Spot = Spot::new("screenshot readback");

/// The spots of this crate.
pub static SPOTS: [&Spot; 7] = [&PIPELINE_WAIT, &PIPELINES_ASKED, &PIPELINES_COMPILING, &ACQUIRE, &PRESENT, &SUBMIT, &SCREENSHOT];
