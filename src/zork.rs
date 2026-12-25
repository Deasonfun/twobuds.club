use std::{
    collections::HashMap,
    io::{Read, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::{mpsc, Mutex},
    thread,
    time::{Duration, Instant},
};

struct ZorkSession {
    child: Child,
    stdin: ChildStdin,
    rx: mpsc::Receiver<u8>,
    last_used: Instant,
}

impl ZorkSession {
    fn spawn() -> Result<(Self, String), String> {
        let mut child = Command::new("./zork")
            .current_dir("zork")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("FAILED TO LAUNCH ZORK: {e}"))?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "FAILED TO OPEN ZORK STDIN".to_string())?;
        let mut stdout = child
            .stdout
            .take()
            .ok_or_else(|| "FAILED TO OPEN ZORK STDOUT".to_string())?;

        let (tx, rx) = mpsc::channel::<u8>();
        thread::spawn(move || {
            let mut buf = [0u8; 256];
            while let Ok(n) = stdout.read(&mut buf) {
                if n == 0 {
                    break;
                }
                for &b in &buf[..n] {
                    if tx.send(b).is_err() {
                        return;
                    }
                }
            }
        });

        let mut session = Self {
            child,
            stdin,
            rx,
            last_used: Instant::now(),
        };
        let intro = session.read_until_prompt();
        Ok((session, intro))
    }

    fn read_until_prompt(&mut self) -> String {
        let mut out = Vec::new();
        let deadline = Instant::now() + Duration::from_millis(1200);
        let mut quiet_timeout = Duration::from_millis(250);

        loop {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let wait = quiet_timeout.min(deadline - now);
            match self.rx.recv_timeout(wait) {
                Ok(b) => {
                    out.push(b);
                    // Once we start receiving bytes, shorten quiet wait
                    quiet_timeout = Duration::from_millis(80);
                    // Zork prints "\n>" or starts with ">" when ready for next command
                    if b == b'>' && (out.len() == 1 || out[out.len() - 2] == b'\n') {
                        break;
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => break,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }

        let text = String::from_utf8_lossy(&out).to_string();
        // Strip trailing '>' prompt since the terminal UI renders its own prompt
        text.trim_end_matches('>').trim_end().to_string()
    }

    fn send_command(&mut self, cmd: &str) -> (String, bool) {
        self.last_used = Instant::now();
        if writeln!(self.stdin, "{cmd}").is_err() || self.stdin.flush().is_err() {
            return ("THE GAME HAS ENDED.".to_string(), true);
        }
        let text = self.read_until_prompt();
        let exited = matches!(self.child.try_wait(), Ok(Some(_)))
            || text.contains("The game is over.");
        (text, exited)
    }
}

impl Drop for ZorkSession {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub struct ZorkManager {
    sessions: Mutex<HashMap<String, ZorkSession>>,
}

impl ZorkManager {
    pub fn new() -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
        }
    }

    fn cleanup_stale(map: &mut HashMap<String, ZorkSession>) {
        let cutoff = Instant::now() - Duration::from_secs(60 * 30);
        map.retain(|_, s| s.last_used > cutoff);
    }

    pub fn is_active(&self, sid: &str) -> bool {
        if sid.is_empty() {
            return false;
        }
        let map = self.sessions.lock().expect("zork mutex poisoned");
        map.contains_key(sid)
    }

    pub fn start(&self, sid: &str) -> Result<String, String> {
        let mut map = self.sessions.lock().expect("zork mutex poisoned");
        Self::cleanup_stale(&mut map);
        map.remove(sid);
        let (session, intro) = ZorkSession::spawn()?;
        map.insert(sid.to_string(), session);
        Ok(intro)
    }

    pub fn stop(&self, sid: &str) {
        let mut map = self.sessions.lock().expect("zork mutex poisoned");
        map.remove(sid);
    }

    pub fn step(&self, sid: &str, cmd: &str) -> Option<(String, bool)> {
        let mut map = self.sessions.lock().expect("zork mutex poisoned");
        let (output, exited) = {
            let session = map.get_mut(sid)?;
            session.send_command(cmd)
        };
        if exited {
            map.remove(sid);
        }
        Some((output, exited))
    }
}
