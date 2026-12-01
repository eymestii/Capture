use std::os::fd::OwnedFd;
use std::sync::{mpsc, Mutex};

use ashpd::desktop::screencast::{CursorMode, Screencast, SourceType};
use ashpd::desktop::{PersistMode, Session};
use ashpd::WindowIdentifier;

type Cast = (Vec<u32>, OwnedFd, Screencast<'static>, Session<'static, Screencast<'static>>);

static CLOSE: Mutex<Option<mpsc::Sender<()>>> = Mutex::new(None);

fn s<E: ToString>(e: E) -> String { e.to_string() }

async fn cast() -> Result<Cast, String> {
    let proxy = Screencast::new().await.map_err(s)?;
    let session = proxy.create_session().await.map_err(s)?;
    proxy
        .select_sources(&session, CursorMode::Embedded, SourceType::Monitor.into(), false, None, PersistMode::DoNot)
        .await
        .map_err(s)?;
    let resp = proxy
        .start(&session, &WindowIdentifier::default())
        .await
        .map_err(s)?
        .response()
        .map_err(s)?;
    let nodes: Vec<u32> = resp.streams().iter().map(|x| x.pipe_wire_node_id()).collect();
    if nodes.is_empty() {
        return Err("portal: sin streams".into());
    }
    let fd = proxy.open_pipe_wire_remote(&session).await.map_err(s)?;
    Ok((nodes, fd, proxy, session))
}

pub(crate) fn open_screens() -> Result<(Vec<u32>, OwnedFd), String> {
    close_portal_session();
    let (res_tx, res_rx) = mpsc::channel();
    let (close_tx, close_rx) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        pollster::block_on(async {
            match cast().await {
                Ok((nodes, fd, _proxy, session)) => {
                    let _ = res_tx.send(Ok((nodes, fd)));
                    let _ = close_rx.recv(); // bloquea hasta cerrar
                    let _ = session.close().await;
                }
                Err(e) => { let _ = res_tx.send(Err(e)); }
            }
        })
    });
    *CLOSE.lock().map_err(s)? = Some(close_tx);
    res_rx.recv().map_err(s)?
}

pub(crate) fn close_portal_session() {
    if let Ok(mut g) = CLOSE.lock() {
        if let Some(tx) = g.take() { let _ = tx.send(()); }
    }
}




