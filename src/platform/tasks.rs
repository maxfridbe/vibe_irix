//! Native workers and browser event-loop jobs share an asynchronous boundary.
#[cfg(not(target_arch = "wasm32"))]
pub fn spawn(
    name: impl Into<String>,
    job: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name(name.into())
        .stack_size(8 * 1024 * 1024)
        .spawn(move || bevy::tasks::block_on(job))
        .map(|_| ())
}
#[cfg(target_arch = "wasm32")]
pub fn spawn(
    _name: impl Into<String>,
    job: impl Future<Output = ()> + 'static,
) -> std::io::Result<()> {
    wasm_bindgen_futures::spawn_local(job);
    Ok(())
}
