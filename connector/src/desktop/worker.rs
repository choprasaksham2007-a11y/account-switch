//! Serialize account operations away from the UI thread. If the window closes
//! during a switch, finish the current operation before the process exits.
use super::*;
use crate::{
    Host, companion, public_error,
    store::{Request, Store},
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Message {
    pub(super) seq: u64,
    request: Request,
}
pub(super) enum Job {
    Message(Box<Message>),
    Tray(&'static str),
}
pub(super) struct Engine {
    pub(super) sender: mpsc::SyncSender<Job>,
    pub(super) output: mpsc::Receiver<String>,
    closing: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Drop for Engine {
    fn drop(&mut self) {
        self.closing.store(true, Ordering::Release);
        let _ = self.sender.try_send(Job::Tray("quit"));
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
#[derive(Default)]
struct Companion {
    paused: bool,
    running: bool,
    retry: Option<Instant>,
}
impl Companion {
    fn reconcile(&mut self, db: &Store, state: &Value) {
        if state["settings"].is_null() {
            return;
        }
        let settings = &state["settings"];
        let wallpaper = settings["privacy"] != true
            && state["accounts"].as_array().is_some_and(|rows| {
                rows.iter().any(|a| {
                    a["provider"] == "codex"
                        && a["active"] == true
                        && a["style"]["overlay"] == true
                        && a["style"]["intensity"] != 0
                })
            });
        let wanted = !self.paused
            && (settings["tray"] == true
                || (state["locked"] != true && (wallpaper || settings["widget"] == true)));
        if !wanted {
            if self.running {
                companion::stop();
            }
            self.running = false;
            self.retry = None;
        } else if self.retry.is_none_or(|at| at.elapsed().as_secs() >= 4) {
            self.running = companion::request(db, "start").is_ok();
            self.retry = Some(Instant::now());
        }
    }
}
fn rpc(host: &mut Host, req: Request, layer: &mut Companion, check: bool) -> Result<Value> {
    if check
        && !matches!(
            req,
            Request::Status {} | Request::History {} | Request::Diagnostics {}
        )
    {
        anyhow::bail!("Only read-only checks are available here.");
    }
    match &req {
        Request::Repair { .. } => {
            anyhow::bail!("Chrome registration is not part of the desktop edition.")
        }
        Request::Companion { action } => {
            ensure!(
                matches!(action.as_str(), "start" | "stop"),
                "Invalid action."
            );
            let state = host.request(Request::Status {})?;
            ensure!(state["locked"] != true, "Unlock the manager first.");
            layer.paused = action == "stop";
            layer.retry = None;
            layer.reconcile(&host.db, &state);
            return Ok(state);
        }
        Request::Settings { .. } | Request::Style { .. } => {
            layer.paused = false;
            layer.retry = None;
        }
        _ => {}
    }
    let state = host.request(req)?;
    if !check {
        layer.reconcile(&host.db, &state);
    }
    Ok(state)
}

impl Engine {
    pub(super) fn start(hwnd: usize, store: Option<Store>, check: bool) -> Result<Self> {
        let (sender, rx) = mpsc::sync_channel(128);
        let (tx, output) = mpsc::channel();
        let closing = Arc::new(AtomicBool::new(false));
        let stop = closing.clone();
        let thread=std::thread::Builder::new().name("account-switch-worker".into()).spawn(move||{
            let Some(db)=store else{return};
            let mut host=Host{db,login:None,refresh:None,warm:Default::default()};
            let mut layer=Companion::default();
            let publish=|data:Value|{
                let _=tx.send(data.to_string());
                unsafe{PostMessageW(hwnd as HWND,REPLY,0,0);}
            };
            let mut locked=false;
            let mut last_check=Instant::now();
            while !stop.load(Ordering::Acquire){
                let next=rx.recv_timeout(std::time::Duration::from_secs(2));
                if stop.load(Ordering::Acquire){break}
                match next{
                    Ok(Job::Message(m))=>{
                        let requested=m.seq;
                        let reply=match rpc(&mut host,m.request,&mut layer,check){
                            Ok(state)=>{
                                if let Some(flag)=state["locked"].as_bool(){locked=flag;}
                                json!({"ok":true,"state":state})
                            }
                            Err(e)=>json!({"ok":false,"error":public_error(&e)}),
                        };
                        let mut envelope=json!({"seq":requested,"result":reply});
                        if envelope.to_string().len()>1_000_128 {
                            envelope=json!({"seq":requested,"result":{"ok":false,"error":"Too many results."}});
                        }
                        publish(envelope);
                    }
                    Ok(Job::Tray("lock"))=>{
                        if rpc(&mut host,Request::Security{action:"lock".into(),pin:None,old_pin:None,enabled:None,minutes:None,confirmed:true},&mut layer,check).is_ok(){
                            locked=true;publish(json!({"event":"locked"}));
                        }
                    }
                    Ok(Job::Tray("refresh"))=>{
                        let _=rpc(&mut host,Request::Refresh{id:None,automatic:false},&mut layer,check);
                        publish(json!({"event":"refreshed"}));
                    }
                    Ok(Job::Tray("stop"))=>{layer.paused=true;layer.running=false;companion::stop();}
                    Ok(Job::Tray(_))=>{}
                    Err(mpsc::RecvTimeoutError::Disconnected)=>break,
                    Err(mpsc::RecvTimeoutError::Timeout)=>{}
                }
                if !check && last_check.elapsed().as_secs()>=2 {
                    last_check=Instant::now();
                    if let Ok(state)=host.db.state(){
                        let now=state["locked"]==true;
                        if now!=locked{
                            publish(json!({"event":if now{"locked"}else{"refreshed"}}));
                            locked=now;
                        }
                        layer.reconcile(&host.db,&state);
                    }
                }
            }
        })?;
        Ok(Self {
            sender,
            output,
            closing,
            thread: Some(thread),
        })
    }
}
