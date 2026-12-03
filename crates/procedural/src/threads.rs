//! Threads, where there are any: in a browser (wasm) there are none, and
//! what would be done on one is done there and then, where it's asked for.
//! [`scope`] and [`spawn`] are `std::thread`'s, or stand in for them.

#[cfg(not(target_arch = "wasm32"))]
pub use std::thread::scope;

/// `work` done on a thread of its own, left to itself.
#[cfg(not(target_arch = "wasm32"))]
pub fn spawn(work: impl FnOnce() + Send + 'static) {
    std::thread::spawn(work);
}

/// `work` done at once (there's no thread for it).
#[cfg(target_arch = "wasm32")]
pub fn spawn(work: impl FnOnce() + Send + 'static) {
    work()
}

/// As `std::thread::scope`, each thing spawned done as it's spawned.
#[cfg(target_arch = "wasm32")]
pub fn scope<T>(f: impl FnOnce(&Scope) -> T) -> T {
    f(&Scope)
}

#[cfg(target_arch = "wasm32")]
pub struct Scope;

/// What something spawned in a [`Scope`] made.
#[cfg(target_arch = "wasm32")]
pub struct Done<T>(T);

#[cfg(target_arch = "wasm32")]
impl Scope {
    pub fn spawn<T>(&self, work: impl FnOnce() -> T) -> Done<T> {
        Done(work())
    }
}

#[cfg(target_arch = "wasm32")]
impl<T> Done<T> {
    pub fn join(self) -> std::thread::Result<T> {
        Ok(self.0)
    }
}
