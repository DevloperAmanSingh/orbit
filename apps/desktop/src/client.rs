use super::{Bot, State, TextEdit};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
    sync::mpsc::{self, Receiver},
    time::Duration,
};

#[derive(Deserialize)]
pub struct Profile {
    id: String,
    name: String,
    draft: String,
}
#[derive(Deserialize)]
struct Workspace {
    bots: Vec<Profile>,
}

fn request(payload: Value) -> io::Result<Vec<Profile>> {
    let home = std::env::var_os("ORBIT_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".orbit")))
        .ok_or(io::ErrorKind::NotFound)?;
    let mut stream = UnixStream::connect(home.join("daemon.sock"))?;
    let timeout = Some(Duration::from_secs(4));
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)?;
    writeln!(stream, "{payload}")?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    let response: Workspace = serde_json::from_str(&line)?;
    if response.bots.is_empty() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(response.bots)
}

pub enum Action {
    Load,
    Create,
    Save,
}
pub struct Pending {
    action: Action,
    rx: Receiver<io::Result<Vec<Profile>>>,
}

impl State {
    pub fn send(&mut self, action: Action) {
        if self.pending.is_some() {
            return;
        }
        let Some(wake) = self.wake.clone() else {
            return;
        };
        let payload = match action {
            Action::Load => json!({"op":"list"}),
            Action::Create => json!({"op":"create","name":self.name.text.trim()}),
            Action::Save => {
                let bot = &self.bots[self.selected];
                json!({"op":"draft","id":bot.id,"text":bot.draft.text})
            }
        };
        let (tx, rx) = mpsc::channel();
        self.pending = Some(Pending { action, rx });
        self.failed = false;
        std::thread::spawn(move || {
            let _ = tx.send(request(payload));
            wake();
        });
    }

    pub fn receive(&mut self) -> bool {
        let Some(pending) = &self.pending else {
            return false;
        };
        let Ok(result) = pending.rx.try_recv() else {
            return false;
        };
        let action = self.pending.take().unwrap().action;
        let Ok(profiles) = result else {
            self.failed = true;
            return true;
        };
        if matches!(action, Action::Create) {
            self.selected = 0;
            self.creating = false;
            self.name = TextEdit::new("");
            self.search = TextEdit::new("");
        }
        // Preserve local edits and caret positions while the socket was busy.
        let selected = self.bots.get(self.selected).map(|b| b.id.clone());
        let mut existing: std::collections::HashMap<_, _> =
            self.bots.drain(..).map(|b| (b.id.clone(), b)).collect();
        self.bots = profiles
            .into_iter()
            .map(|p| {
                let draft = existing
                    .remove(&p.id)
                    .map_or_else(|| TextEdit::new(&p.draft), |b| b.draft);
                Bot {
                    id: p.id,
                    name: p.name,
                    draft,
                    saved: p.draft,
                }
            })
            .collect();
        if !matches!(action, Action::Create) {
            self.selected = self
                .bots
                .iter()
                .position(|b| Some(&b.id) == selected.as_ref())
                .unwrap_or(0);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires a running daemon in an isolated ORBIT_HOME"]
    fn reconnect() {
        let profiles = request(json!({"op":"create","name":"Test"})).unwrap();
        let id = &profiles[0].id;
        request(json!({"op":"draft","id":id,"text":"test draft"})).unwrap();
        let restored = request(json!({"op":"list"})).unwrap();
        assert_eq!(restored[0].id, *id);
        assert_eq!(restored[0].draft, "test draft");
    }
}
