use std::io::{Read, Write};
use vibe_irix::scripting::{engine::Engine, protocol::Snapshot};
fn finish(engine: &mut Engine) -> Snapshot {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let snapshot = engine.tick().unwrap();
        if snapshot.pending == 0 {
            return snapshot;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "Resource did not settle"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
#[test]
fn fetch_await_json_can_create_a_window_after_async_completion() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/api", listener.local_addr().unwrap());
    let worker = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut buffer = [0; 4096];
        assert!(socket.read(&mut buffer).unwrap() > 0);
        socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 12\r\nConnection: close\r\n\r\n{\"value\":42}").unwrap();
    });
    let mut engine = Engine::new().unwrap();
    let initial=engine.run(&format!("(async()=>{{const response=await fetch({});if(!response.ok || response.headers.get('content-type')!=='application/json')throw Error('response');const data=await response.json();app.startWindow('loaded').addLabel('answer',String(data.value)).endWindow();try{{await response.text();}}catch(e){{console.log('body consumed');}}}})().catch(e=>console.log(e));",serde_json::to_string(&url).unwrap())).unwrap();
    assert!(initial.windows.is_empty());
    assert!(initial.pending > 0);
    let loaded = finish(&mut engine);
    worker.join().unwrap();
    assert_eq!(loaded.windows[0].content.children[0].text, "42");
    assert!(loaded.logs.iter().any(|line| line == "body consumed"));
}
#[test]
fn vfs_images_bytes_and_wasm_load_asynchronously_without_network() {
    let mut engine = Engine::with_files(
        vibe_irix::system::VirtualSystem::default(),
        "/usr/people/guest/demos".into(),
    )
    .unwrap();
    engine.run("(async()=>{const math=await require.async('./math.ts');if(!math)throw Error('module');const text=await resources.readText('./Hello.ts');if(!text.includes('Hello'))throw Error('text');const bytes=await resources.readBytes('./math.wasm');if(bytes[0]!==0 || bytes[1]!==97)throw Error('bytes');const image=await resources.loadImage('../Vibe-IRIX.svg');app.startWindow('image').image(image.source,{id:'logo',height:160}).endWindow();const wasm=await irix.wasm.loadAsync('./math.wasm');console.log('wasm loaded');wasm.close();})().catch(e=>console.log('ERROR '+e));").unwrap();
    let loaded = finish(&mut engine);
    assert!(
        loaded.windows[0].content.children[0]
            .source
            .starts_with("data:image/")
    );
    assert!(loaded.logs.iter().any(|l| l == "wasm loaded"));
}
#[test]
fn abort_and_promise_turns_do_not_block_the_worker() {
    let mut engine = Engine::new().unwrap();
    engine.run("const controller=new AbortController();controller.abort();fetch('https://example.com',{signal:controller.signal}).catch(e=>console.log(e.message));").unwrap();
    assert_eq!(engine.pending(), 0);
    let result = engine
        .run("function again(){Promise.resolve().then(again)}again();")
        .unwrap();
    assert!(result.pending > 0);
    assert!(engine.tick().unwrap().pending > 0);
}

#[test]
fn cancelling_inflight_fetch_settles_without_creating_a_window() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/slow", listener.local_addr().unwrap());
    let (sent, received) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut buffer = [0; 4096];
        assert!(socket.read(&mut buffer).unwrap() > 0);
        sent.send(()).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(100));
        let _ = socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
    });
    let mut e = Engine::new().unwrap();
    e.run(&format!("const c=new AbortController();fetch({},{{signal:c.signal}}).then(()=>app.startWindow('stale').endWindow()).catch(e=>console.log(e.message));",serde_json::to_string(&url).unwrap())).unwrap();
    received
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    let cancelled = e.run("c.abort()").unwrap();
    assert!(cancelled.windows.is_empty());
    assert!(
        cancelled
            .logs
            .iter()
            .any(|line| line.contains("AbortError"))
    );
    assert!(finish(&mut e).windows.is_empty());
    worker.join().unwrap();
}
